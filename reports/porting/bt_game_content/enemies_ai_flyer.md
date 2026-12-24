## Findings: bt_game_content::actors::enemies::ai::flyer (wave 5, unit 5b-1 U3)

The flyer library of the flying enemies: all 32 functions of the two overlays `sucoasterfly` and `sucoasterflydata`; 28 are ported here, 4 were ported with the walker. It is a library, not a kind: no descriptor and no registration. Its members follow in their own unit. Plan: `docs/plans/5b/g1/flyer.md`.

| TU | Rust | Functions | Specs |
|---|---|---|---|
| `overlays/su/coaster/fly.c` | `ai::flyer`, `ai::walker::common` (4) | 26 | `flyer.toml` (25), `flyer_states.toml` (1: `update`, 8000 cases) |
| `overlays/su/coaster/flydata.c` | `ai::flyer::params` | 6 | `flyer_data.toml` (6) |

### The port

- **New files:** `crates/bt-game-content/src/actors/enemies/ai/flyer.rs`, `flyer/params.rs`, and the unit tests `flyer/tests.rs` (those of `params` are in the file).
- **Host pattern** as the walker's. `Flyer` is the first 0x1C bytes of data block 0; a member's state holds it (`FlyerHost: Embeds<Flyer>`), and a member calls `flyer::update::<W, Member>`.
- **Hunks outside the module:**
  - `bt-game-content`: `actors/enemies/ai.rs` (module and doc), `state.rs` (`Enemies::flyer`), `handlers.rs` (`FLYER_HIT = HandlersRef(12)`).
  - `ai/walker.rs`: `state_of`, `motion_of`, `motion_mut`, `suspended` and `set_alert` are `pub(crate)` now; the flyer uses them.
  - `bt-game-core`: `framework/flags.rs` (`lifecycle_bit_25` with its setter and test rows), and docs only in `player/api.rs` (`PlayerWorld::add_aim_offset`) and `framework/player_sense.rs` (`nearest_player_in_cone`).
- **From the walker unit (D-W5-106):** `walker/hit.rs` `update_cue_loop` now draws the pitch without a sound source too, as the original does; the walker's oracle test has the directed case, and two `use` lines of `walker.rs` moved to the others.
- **Shared file edited directly:** `docs/DEVIATIONS.md` lost the row of D-W5-106. Rows normally come as fragments; a fragment cannot remove one.
- **Public for the oracle:** the aliased functions of `flyer.rs` are `pub`; the helpers without an original are private.

### Differences to the plan

- **The end of PULL_UP and of HOME_IN** depends on lifecycle bit 24: a slowed-down flyer patrols when the bit is set and returns when it is clear; a flyer that reached its return point sets it. The plan does not name the bit there.
- **RETURN** ends when the flyer faces the point within 6 degrees, near it or not; the plan names the distance only.
- **SWOOP of a driven flyer:** the stick's heading is limited to 30 degrees off the yaw, and only for a moved stick; without one the target yaw stays.
- **`FlyerServices` declares the methods it shares with the walker itself**, with the names and signatures of `WalkerServices` (D-W5-107).
- **`add_aim_offset` (Q-5b1-15):** the callee overwrites the point before it adds the player's position, so the swoop's unset local is not read and the anchor does not accumulate. The two docs that said otherwise are corrected.

### Services (rule 19a)

`FlyerServices: AiServices` and the blanket bundle `FlyerWorld`. Each line names the original callee, the port item and its bound; every item needs more than `ActorWorld`, therefore a service. Callees within `ActorWorld` are called directly (the sense of the main player, the floor records, the respawn records, the yaw to a point, the fade, the markers, the egg test).

- `frame_delta`: The frame's time (`func_800D8FF8`; `FrameTime::delta`, `EngineWorld`).
- `step_timer`: Counts a timer down by the frame's time; whether it ran out (`func_800D9078`; `FrameTime::step_timer`, `EngineWorld`).
- `chance`: A draw that holds with a probability (`func_800DC298`; `Rng::chance`, `EngineWorld`).
- `next_float_in`: A random float between two bounds (`func_800DC178`; `Rng::next_float_in`, `EngineWorld`).
- `play_animation`: Starts the animation of a state and makes it the actor's state (`func_80102424`; `playback::play_animation`, `AnimationWorld + EngineWorld`).
- `has_passed`: Whether the actor's animation has passed a time (`func_80101E14`; `playback::has_passed`, `AnimationWorld`).
- `is_stopped`: Whether the actor's animation has stopped (`func_80101DDC`; `playback::is_stopped`, `AnimationWorld`).
- `has_animation_entry`: Whether the actor's kind has an animation entry (`func_801021BC`; `playback::has_animation_entry`, `AnimationWorld`).
- `set_respawn_state`: Moves the actor's respawn to a state; whether it did (`func_80107070`; `respawn::set_respawn_state`, `PhysicsWorld + AnimationWorld + …`).
- `is_turn_frame`: Whether the actor steers in this frame (`subaddierouteDll_entrypoint_4`; `kit::route::is_turn_frame`, `ActorWorld + EngineWorld`).
- `steer`: A steering step (`subaddierouteDll_entrypoint_7`; `kit::route::steer`, `SteerWorld`).
- `turn_after_step`: Turns the actor after a step (`subaddierouteDll_entrypoint_5`; `kit::route::turn_after_step`, `ActorWorld + EngineWorld`).
- `acquire_route`: Gives the actor its route (`subaddierouteDll_entrypoint_1`; `kit::route::acquire_route`, `ActorWorld + SpatialWorld`).
- `turn_yaw`: Turns the actor's yaw towards its target yaw, damped (`func_80102BF8`; `rotation::turn_yaw`, `ActorWorld + EngineWorld`).
- `move_actor`: Moves the actor by the move steps (`func_8010B990`; `steps::move_actor`, `StepsEnv`).
- `may_chase`: Whether the actor may chase (`suchase_entrypoint_1`; `kit::chase::may_chase`, `ActorWorld + EngineWorld + SpatialWorld`).
- `territory_volume_at`: The volume of a territory group that holds a point, trying one first; -1 for none (`func_800CC338`; `SpatialWorld::territory_volume_at`).
- `refresh_territory_volume`: Finds the actor's territory volume again; whether it has one (`subaddieDll_entrypoint_3`; `kit::util::refresh_territory_volume`, `ActorWorld + SpatialWorld`).
- `reset_activity_radius`: Resets the radius the actor is active in (`subaddieDll_entrypoint_4`; `kit::util::reset_activity_radius`; a services method by D-W5-52).
- `player_or_camera_position_in_play`: The player's or the camera's position, whichever is in play (`func_8010D640`; `PlayersInRange::player_or_camera_position_in_play`, `PlayerWorld + CutsceneWorld + ViewWorld`).
- `player_position_of`: A player's position (`func_800F5A00`; `Player::position`, `PlayerWorld`).
- `velocity_of`: A player's velocity (`func_800F5D70`; `PartyWorld::velocity_of`).
- `last_move`: An egg's last move (`suegg_entrypoint_19`; `eggs::common::last_move`, `EggActorBounds`).
- `stick_strength_or_yaw`: The stick's strength, and its heading into `yaw` (`subaddiejoy_entrypoint_9`; `kit::joy::stick_strength_or_yaw`, `JoyWorld`).
- `next_int_in`: A random whole number from `low` up to `high` (`func_800DC128`; `Rng::next_int_in`, `EngineWorld`).
- `turn_randomly`: Now and then turns the actor's target yaw by a random offset (`func_80102D98`; `rotation::turn_randomly`, `ActorWorld + EngineWorld`).
- `set_playback_type`: Sets how the actor's animation plays on (`func_80101D7C` for a loop; `playback::set_playback_type`, `AnimationWorld`).
- `player_in_territory`: Whether the main player is in the actor's territory (`func_8010C500`; `player_sense::player_in_territory`, `ActorWorld + SpatialWorld`).
- `map_segment_hit`: The first triangle of the map between two points; `to` becomes the hit point (`func_800BEF00`; `SpatialWorld::map_segment_hit`).
- `add_aim_offset`: Stores the point enemies aim at on a player in `point`; the result is the reach around it (`func_800F5BF0`; `api::queries::add_aim_offset`, `PlayersState`).
- `main_player_anchor`: One of the main player's anchors (`func_8008FE94`; `api::main_player::main_player_anchor`, `PartyWorld + PlayerWorld`).
- `steer_by_stick`: Turns the actor's target yaw to the heading of a moved stick; the result is the stick's strength (`subaddiejoy_entrypoint_3`; `kit::joy::steer_by_stick`, `JoyWorld`).
- `button_frames`: The frames a button of the actor's pad has been held (`subaddiejoy_entrypoint_6`; `kit::joy::button_frames`, `JoyWorld`).
- `push_players_out_of_actor_sphere`: Pushes the players out of the actor's own sphere (`func_8010D690`; `push_out::push_players_out_of_actor_sphere`, `PhysicsEnv`).
- `set_default_pitch`: Sets the pitch the next script plays at (`func_800C4B64`; `SoundWorld::set_default_pitch`).
- `set_default_sound`: Sets the sound the next script plays (`func_800C4B7C`; `SoundWorld::set_default_sound`).
- `set_default_volume`: Sets the volume the next script plays at (`func_800C4B70`; `SoundWorld::set_default_volume`).
- `play_one_shot`: Plays a one-shot sound of the actor at a point (`subaddieaudioquick_entrypoint_2`; `kit::audio::play_one_shot`, `ActorWorld + SoundWorld`).

### Rule 18: world forwarding

- `gen_world_forwarding.py` was run after the last body edit, and `--check` is clean. No override rows, no config edit.
- Changed: `crates/bt-game/src/world/forward/content_actors_enemies.rs` (`FlyerServices` with 38 `not_ported!` methods) and `forward/mod.rs`.

### For W2b (data with decomp symbols)

`FlyerData`:

- `kinds`: `D_80800290_sucoasterflydata`.
- `ice_chunks`: `D_80800358_sucoasterflydata`, `D_808003AC_sucoasterflydata`, `D_808003F4_sucoasterflydata`, `D_8080043C_sucoasterflydata`.
- `hit_sound`: `D_80802294_sucoasterfly`; `crash_sound`: `D_808022AC_sucoasterfly`; `cue_sound`: `D_808022BC_sucoasterfly`.

### Integration notes

- `integration/lib_rs.txt`: `pub mod content_enemies_ai_flyer;`.
- **MODULES entries** (in my `port_tests/src/lib.rs`), all with the same `candidate`: `content_enemies_ai_flyer` with the suffixes none, `_states`, `_data`.
- `integration/mapping.toml`: two `[[tu]]` blocks, both `ported`. `integration/types.toml`: 6 types.
- `integration/deviations_sec5.md`: one B-10 row.

### Deviations and equivalence decisions

- **No difference in behaviour is known**, and `integration/deviations.md` is not needed.
- **The hit handlers read the attacker without a check** (Q-5b1-14). The original faults without one, the port panics. The cases always have one.
- **A damage of 0 on the second or third counter** stops both sides at the division (the console's `break 7`, the port's panic). The harness does not count that as the same end, so the cases have a damage of 0 on the first counter only. Seen in w4-o0002.
- **Tiny numbers (B-10).** The cases of the oracle test keep places, angles, speeds and velocities at 0 or 1e-6 and more, and a frame's turn at 0 or 0.001 and more. What these limits leave out was measured with a copy of the test without them (all 32 entries, 49100 cases; the copy is deleted):
  - 292 cases in 7 entries differ: `update` 231, `cruise` 39, `attack_on_button` 14, `enter_state` 3, `on_shot` 2, `adjust_speed` 2, `adjust_speed_by_stick` 1.
  - Each agrees when one or two tiny operands are set to 0.
  - 284 agree as they are when the host flushes subnormal results to zero, as the console does.
  - In the other 8 the console stops with a float trap. By the operands (a player's place or the velocity, about 1e-20 or smaller) and the port's panic (the conversion of an infinite value), it is the yaw of a vector whose squared length is zero. The port returns in 1 and panics in 7; with the flush it panics in all 8, so both sides stop.
  - No case has another cause. The row in `integration/deviations_sec5.md` has the functions, operands and sizes.
- **The contact hooks return 0.** The original leaves the result of `on_struck` and `on_shot` unset.
- **The start with a block that is there already.** `func_800FFECC` keeps its words, and so does the port. The cases have both starts. Whether the game ever does this is not checked.

### Verification

- Unit tests: 4 (1 in `flyer/tests.rs`, 3 in `flyer/params.rs`).
- Oracle for D-W5-106 (walker): w4-o0001, 129100 cases, 0 mismatches; its mutants: w4-0008, 23 of 23 caught, among them the setters dropped for `NONE` and the pitch drawn only with a source. The first 21 were caught in w4-0001 before.
- Mutation, scouting round: 576 generated mutants in w4-0002, w4-0003 and w4-0004: 558 caught (one of them by the unit tests), 13 survived, 5 build errors.
  - The survivors led to sharper cases:
    - the start with a block that is there already (m0028, m0029). The original keeps such a block's words, so the two stores of the start count;
    - the ice chunks of a kind outside the rows (m0065);
    - the stick's limits in the swoop at a heading a whole turn further (m0269, m0271);
    - the bank (m0377, m0378, m0546, m0547): the turn's stub left the yaw alone, so the bank was 0 in every case. It stores a yaw now;
    - a speed equal to a target speed below 10, driven (m0403).
  - Claimed equivalent:
    - m0086: at a length of exactly 400 the factor is 1.
    - m0350: at exactly the top speed the branch stores the same value again.
    - m0398: without an option the callee neither reads nor writes the yaw.
  - Compiling copies of the build errors: x001 to x007.
- Oracle for the flyer: 4 runs, w4-o0002 to w4-o0005. The last one, w4-o0005, passed: 3 tests, 32 entries, 49100 cases (`update` with 8000), 0 mismatches. After it only the unit tests of `params` moved into `params.rs`; every target ran again on the final tree as the baseline of the mutation rounds.
- B-10 measurement, 4 runs of the diagnosis copy: w4-o0006 (stopped in the copy's own case generator), w4-o0007 (the operands), w4-o0008 (with the flush) and w4-o0009 (how both sides end in the 8 cases). Port, adapter, specs and the real test are unchanged.
- Mutation, final round: all 583 mutants (576 generated, 7 copies) on one tree in w4-0007, submitted as the whole job: 575 caught, 3 expected-equivalent, 5 build errors, no other survivor.
  - 363 of the caught verdicts were carried over from w4-0005 and w4-0006; 20 more ran again as a check and ended as before.
  - The 7 compiling copies of the 5 build errors are all caught.
  - The tool's line: source hash of the result = source hash of the final tree: yes.
- `rest_fns.py` for the plan: 0 open.
