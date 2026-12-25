## Findings: the hillbilly and the 2D baddy (wave 5, unit 5b-1 hillbilly)

`bt_game_content::actors::enemies::{hillbilly, hillbilly::burrowing, baddy_2d}`: all 28 functions of two overlays, two actor kinds. Plan: `docs/plans/5b/g1/hillbilly.md`.

| TU | Rust | Functions | Kinds |
|---|---|---|---|
| `overlays/ch/hillbilly.c` | `enemies::hillbilly` | 15 | 1 |
| `overlays/ch/2dbaddy.c` | `enemies::baddy_2d` | 13 | 1 |

### The port

- **Shape:** both are members of the walker: the descriptor is `walker::member_info::<W, Hillbilly>()` or `::<W, Baddy2d>()` with the hooks of their own; block 0 holds the walker's part and the member's words (`Embeds<Walker>`).
- **Shared by both** (`hillbilly::burrowing`): `driver_presses_action` and `retreat_or_leave`, which are the same in the two files, each with two aliases; the state `RETREAT` (21), its speed and the test of the hideout's reach (`is_near`).
- **Kept apart, because the originals differ:** `ACTIVATED` starts the 2D baddy with animation 0 and the hillbilly with its marker's; the kinds' states have the same numbers for different things (19, 20 and 22); the 2D baddy hides and shows itself and picks one of three models, the hillbilly changes between two.
- **Hunks outside the modules:** `actors/enemies.rs` (modules, bounds, kinds), `state.rs` (`Enemies::{hillbilly, baddy_2d}`), `handlers.rs` (`HILLBILLY_HIT` 10, `BADDY_2D_HIT` 11; the doc of `WALKER_HIT`), `ai/walker.rs` (`set_notice_delay` and `CHASE_OPTIONS` are `pub(in crate::actors)`, both agreed with the coordinator).
- **Handlers:** the tables behind 10 and 11 are the walker's (`walker::hit::hit_handlers`) over `Hillbilly` and `Baddy2d`; wave 6 registers them.
- **The descriptors' standard slots** (the path follower, the spawn) are left `None` and named in the module docs (D-W5-111).

### The plan against the C

- No contradiction found. The [D] points were settled with the built object: C4 (the selector's call has a third argument that the callee does not read), C6 (the burst's scale goes through an integer parameter as its bits), C10 (the speed's setter gets a third argument that it does not read), C22 (no parameter is declared; the actor is still in the argument register).
- C22: `next_int_in(0, 3)` answers 0 to 2, so the table of three models is not left.
- Q-5b1-18 (who asks for RESPAWNED with state FROZEN): no sender found in this unit; ported as written.

### Services (rule 19a)

Each line names the original callee, the port item and its bound: none can be called with `ActorWorld` alone. 12 methods.

- `BurrowerServices::button_frames`: `_subaddiejoy_entrypoint_6`: the frames a button of the actor's controller has been held (`kit::joy::button_frames`; bound `JoyWorld`).
- `BurrowerServices::set_model_keeping_animation`: `func_801032B0`: gives the actor a model and an animation asset and keeps the running animation (`model::set_model_keeping_animation`; bound `ResourceWorld`).
- `BurrowerServices::play_one_shot_at`: `_subaddieaudioquick_entrypoint_3`: plays a sound once when the actor's animation has passed a time (`kit::audio::play_one_shot_at`; bound `AnimationWorld + SoundWorld`).
- `BurrowerServices::set_smooth_transition`: `func_801020DC`: whether the actor's next animation blends in (`animation::playback::set_smooth_transition`; bound `AnimationWorld`).
- `BurrowerServices::set_target_yaw_randomly`: `func_8010297C`: sets the actor's target yaw off a yaw, by a random angle between two offsets to either side (`Actor::set_target_yaw_randomly`; needs the engine's random numbers).
- `HillbillyServices::set_model`: `func_80103140`: gives the actor a model and an animation asset (`model::set_model`; bound `ResourceWorld`).
- `HillbillyServices::drawn_point_or_position`: `_subaddieskeleton_entrypoint_3`: where a point of the model was drawn, or the actor's position; whether it was drawn (`kit::skeleton::drawn_point_or_position`; bound `ActorWorld + EngineWorld`).
- `HillbillyServices::create_from_script`: `func_800BBCB8`: bursts the particles of a script at a position (`particles::script::create_from_script`; needs the emitter manager).
- `HillbillyServices::set_part_selector`: `func_800DF744`: selects the shown state of a part of the model being drawn (`ModelSettings::set_part_selector`; needs the model renderer).
- `Baddy2dServices::play_one_shot`: `_subaddieaudioquick_entrypoint_2`: plays a sound of the actor once at a position (`kit::audio::play_one_shot`; bound `ActorWorld + SoundWorld`).
- `Baddy2dServices::animation_timer`: `func_80101F24`: the time of the actor's animation (`animation::playback::timer`; bound `AnimationWorld`).
- `Baddy2dServices::next_int_in`: `func_800DC128`: a random number from `low` up to below `high` (`Rng::next_int_in`; needs the engine's random numbers).

### Rule 18: world forwarding

- `gen_world_forwarding.py --check` is clean. No override rows, no config edit. It changed two files of `crates/bt-game/src/world/forward/`: `content_actors_enemies.rs` and `mod.rs`.

### For W2b (data with decomp symbols)

- `HillbillyData`: `ice_chunks` is `D_80800B54`, `rise_sound` `D_80800CA8`, `burst_particle` `D_80800CB4`, `dust_particle` `D_80800CF0_chhillbilly`.
- `Baddy2dData`: `ice_chunks` is `D_80800A3C`, `emerge_sound` `D_80800AE4`, `emerge_voice` `D_80800AF4`, `models` `D_80800B00_ch2dbaddy`.
- The counts of the ice chunks (7 and 8) are literals of the C and stay in the code.

### Integration notes

- `integration/lib_rs.txt`: one adapter, `content_actors_enemies_hillbilly`. **MODULES entries** (in my `port_tests/src/lib.rs`): `content_actors_enemies_hillbilly_hillbilly`, `content_actors_enemies_hillbilly_baddy_2d`.
- **The walker's adapter changed** (`src/content_enemies_ai_walker.rs`): `log`, `marker_arg` and `particle_symbol` are `pub(crate)`; the rule for the place a player's position is written to is narrower. The walker's `update` has the original write it into the actor's anchor in one situation only: right behind its timer, and when it has a target. The adapter waited for the next position whatever came between. No specification on main had shown this; `hillbilly` and `baddy_2d` ask for a position into their own stack frame after an update without a target (found in o0003), so the expectation is now dropped when there is no target. **Its cases** (`src/content_enemies_ai_walker_cases.rs`): only the nine rows of the kinds' table are read as rows, since a member's own ROM words stand behind them. Both other users were run again: `content_enemies_ai_walker` 76 entries and `content_actors_enemies_walkers` 23 entries, 0 mismatches.
- The unit flyers_minions (w4) has the same two files with changes of its own: the later integration merges them.
- `integration/mapping.toml`: two `[[tu]]` blocks, both `ported`. `integration/types.toml`: 4 types; `mapping/types.toml` had none of the names.

### Deviations

- `integration/deviations_sec5.md`: one row (B-10), for `update` of both kinds. The cause is the walker's stick heading (`_subaddiejoy_entrypoint_9`), the reason that `walker_input_control.toml` already gives for `sucoasterplayer_entrypoint_2`.
  - Measured in o0005 to o0007. In each of the 12 cases every tiny value was set to 0 on its own: the heading alone makes the two sides agree in all 12. The port stops in `angle_difference_magnitude` on a number of about 3e-41 to 7e-41.
  - It takes a yaw of exactly 0: with the walker's lower limits off there is no such yaw in 4000 cases and none differs; with the yaw alone limited, 5 and 7 differ.
  - No other function of the two kinds differs, with the limits on or off.
- **Stops of the original in `update`:** hillbilly 341 of 4000: 326 are the hand at 3e9 (`float_to_short`), 14 a place at the actor's own (the yaw divides by a distance of 0, `yaw_of_xz_vector`), 1 is case 1261. 2D baddy 10, all of the second kind.
- **Case 1261** stops on both sides, at different places: the original goes past the heading and stops at the hand's 3e9; the port stopped before that, at the heading.

### Verification

- Unit test: `is_near` on the reach of the hideout, at any height. The descriptors' slots are checked by the adapter.
- Oracle, ten runs (w6-o0001 to o0010):
  - o0001: the first build stopped at two missing `Default`s; o0002: a wrong type name in the specs.
  - o0003: 28 entries, 112000 cases: 24 without a mismatch. In `first_update` and `update` the specs did not declare the float-to-int stop, and the walker's adapter took a position for the anchor (see above). The port was not changed.
  - o0004: `update` left, with 8 (hillbilly) and 4 (2D baddy) of 4000 cases: tiny numbers (B-10).
  - o0005 to o0007: the B-10 measurement (see the deviations). It also showed that the cases' own limit on the player's position was needed by `update` alone, where `b10` covers it: the limit is gone.
  - o0008: with `b10`, all 28 entries, 112000 cases, and the walker's 76 and the walkers' 23 entries: 0 mismatches. The original stops in 780 and 793 cases of `first_update` and in 327 of the hillbilly's `update`, the port too.
  - o0009: the first run with the driver's button pressed. Before, the specs' `values` list was read as a choice at random; it is the sequence of a case's calls, so the first call always got 0 (and the 2D baddy always its first model). The mutants m0177, m0220 and m0397 showed it. Now `populate` draws the answers. All 28 entries, 112000 cases: 0 mismatches, the port was not changed. The new branch check itself had the wrong number for the hillbilly's hidden state.
  - o0010: green with the check corrected. The original stops in 799 (hillbilly) and 852 (2D baddy) cases of `first_update` and in 342 of the hillbilly's `update`, the port too. (The stops by cause in the deviations were counted on the cases of o0005 to o0007.)
- **Branch check:** a whole run fails unless `update` meets the button pressed and not pressed in idle, stroll, chase and hidden, for both kinds; `should_rise`, `should_emerge` and `driver_presses_action` both answers; and the 2D baddy all three models.
  - Afterwards `clippy` turned two arms of `hillbilly::update` into guards; the mutation baseline and the gate ran them again.
- **Directed cases:** every reason 0 to 9 and 255 with every state, hidden and not, driven and not, with both models; all the members' states in the updates; the hideout at, above and below its reach; the sinking at, above and below its safe time; the frame's parity; both models and another; 3e9 on one axis of the start's position and of the hand's, and places beyond a halfword; wide yaws.
- Mutation: 401 mutants, last round w6-0007 (the whole job): 394 caught (4 of them by the panic of the registration test), 4 equivalent, 3 build errors. No verdict stands on a timeout. The round carried 370 verdicts from w6-0004 to w6-0006 on the same sources, and ran 31 mutants, 20 of them as a check of carried ones.
  - Build errors, each with the compiling copy that is caught: m0103 (`hillbilly::on_state_request`, an index past the array) -> m0398; m0279 (the same in `baddy_2d`) -> m0399; m0389 (`baddy_2d` keeps the animation's asset, with a name that is not in scope) -> m0400.
  - Equivalent: m0144 and m0153 (`hillbilly::enter_own_state`), m0313 and m0328 (`baddy_2d::enter_own_state`): `set_collidable(false)` turned to `true` or dropped. `enter_state` calls `become_corpse` (`func_80802260_sucoaster`), which clears the flag again, and nothing in between reads it.
  - Source hash of the result = source hash of the final tree: yes.
- `rest_fns.py` for the plan: 0 open.
