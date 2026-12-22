## Findings: bt_game_content::interactables::battery (wave 5, unit 5a-4 U1)

The carriable batteries of Grunty Industries: 22 of the 26 functions of `overlays/ch/factory/battery.c` (the four door functions `func_8080150C`, `func_80801728`, `func_80801804` and `chfactorybattery_entrypoint_2` are 5a-1's `battery_door`). One kind (actor 0x28C, overlay 577) and its passenger handlers in the taxi pack.

| TU | Rust | Functions | Compared | Cases | Traps | Mismatches |
|---|---|---|---|---|---|---|
| `overlays/ch/factory/battery.c` | `interactables::battery` | 22 (the two descriptor getters `chfactorybattery_entrypoint_0/1` as `passenger_handlers`/`battery_info`, compared by the address they hand out) | 22 entry lines | 33000 | 0 | 0 |

### The port

- Files: `crates/bt-game-content/src/interactables/battery.rs`; `interactables.rs` got the `pub mod`, `BatteryWorld` in the union lists and `battery_kinds()` in `interactable_kinds`; `state.rs` got the field `battery: BatteryData` on `Interactables` (hunks outside the module).
- Kind pattern: `ActorInfo` hooks (update, on_remove, on_message) with `..ActorInfo::default()`, typed local state (`BatteryLocal`: the motion; `BatteryStun`, `BatteryRoute`: the two data blocks), one `KindEntry` with the real `KindDataRef` (overlay 577, offset 0x1BA8, the pub const `BATTERY_DATA`). The taxi pack's handler table is `passenger_handlers()` (`pick_passenger`, `place_passenger`).
- Hunks outside the module (named, accepted by the coordinator): `Message::POSSESSED`/`RELEASED` (ids 1 and 2) in `bt-game-core/.../messages.rs` with the catalogue test lines (the walking beehive of 5a-1 uses them too); `PassengerHandlers::pick` and `taxi_pack::pick_passenger` take `&mut Vec3` for the out point (was `&Vec3`) with the adapter `actors_player_taxi_pack` updated (oracle w4-o0009 green, 45 entries).
- `floor_flag` is `pub` for `battery_door`.
- Services (rule 19a; narrow trait `BatteryServices: ActorWorld`, bundle `BatteryWorld: ActorWorld + BatteryServices + LightServices + ContentWorld` with a blanket impl; the kit's items that need only `ActorWorld` are direct calls; the light is `LightServices`). One line per method: the original callee, the port item and its bound, and whether it is new or reused. Four methods are the same name and signature as `SwitchServices`' (no subtrait: it would bring about 28 unrelated methods into every world); the other 42 have no equally named method in an existing narrow trait, and their port items have core bounds.

#### `BatteryServices`

- `nearest_prop_position_by_id`: `_gccubesearch_entrypoint_12`: the position of the nearest node prop of an id (`nearest_prop_position_by_id`; bound `SpatialState + ActorWorld`). **new.**
- `taxi_state`: `func_800CB3E0`: the state of a slot of the taxi pack (`TaxiPack::state`; bound `PlayersState`). **new.**
- `taxi_start_drop`: `_subaddietaxi_entrypoint_10`: starts a passenger's fall out of the pack (`start_drop`; bound `TaxiServices`). **new.**
- `taxi_start_flight`: `_subaddietaxi_entrypoint_0`: starts a passenger's flight into the pack (`start_flight`; bound `TaxiServices`). **new.**
- `taxi_fly`: `_subaddietaxi_entrypoint_1`: a frame of the flight; whether it is over (`fly`; bound `TaxiServices`). **new.**
- `taxi_drop`: `_subaddietaxi_entrypoint_11`: a frame of the fall; whether it is over (`drop`; bound `TaxiServices`). **new.**
- `taxi_can_pick_up`: `_subaddietaxi_entrypoint_2`: whether the player can pick the passenger up (`can_pick_up`; bound `TaxiServices`). **new.**
- `taxi_restore`: `_subaddietaxi_entrypoint_5`: puts a passenger back at its pose (`restore`; bound `TaxiServices + ManagerWorld`). **new.**
- `taxi_store_position`: `_subaddietaxi_entrypoint_9`: keeps the passenger's pose in its slot (`store_position`; bound `PassengersWorld + ActorWorld + ManagerWorld`). **new.**
- `taxi_claim`: `_subaddietaxi_entrypoint_13`: claims a slot for the passenger (`claim`; bound `PassengersWorld + ActorWorld + ManagerWorld`). **new.**
- `queue_spawn_passenger`: `_chbaddiesetup_entrypoint_6` with `_subaddietaxi_entrypoint_16`: queues the spawn of a passenger from six words (`DeferredWorld::deferred_mut().push(spawn_passenger::<Self>, words)`; bound `DeferredWorld + TaxiServices`). **new.**
- `current_map`: `func_800EA05C`: the map the world is in (`ManagerWorld::current_map`; bound `ManagerWorld`). **new.**
- `progress_flag`: `func_800DA298`: whether a progress flag is set (`ProgressWorld::progress_flag`; the same method as `SwitchServices`'). **reused (same name and signature as `SwitchServices`).**
- `set_progress_flag`: `func_800DA544`: sets a progress flag (`ProgressWorld::set_progress_flag`; the same method as `SwitchServices`'). **reused (same name and signature as `SwitchServices`).**
- `scaled_model_radius`: `func_80103EAC`: the radius of the actor's model, scaled (`scaled_model_radius`; bound `ActorWorld + ModelWorld`). **new.**
- `scaled_model_height`: `func_80103EF4`: the height of the actor's model, scaled (`scaled_model_height`; bound `ActorWorld + ModelWorld`). **new.**
- `drawn_point`: `_subaddieskeleton_entrypoint_2`: the point of a bone of the drawn model (`drawn_point`; bound `ActorWorld + EngineWorld`). **new.**
- `next_int_in`: `func_800DC128`: a random integer in a range (`Rng::next_int_in`; the generator is the engine's). **new.**
- `next_float_in`: `func_800DC178`: a random float in a range (`Rng::next_float_in`). **new.**
- `step_timer`: `func_800D90A4`: counts a timer down by the frame's time; true when it has run out (`FrameTime::step_timer_or_expire`; the frame time is the host's). **new.**
- `animation_timer`: `func_80101F24`: the animation's time as a fraction (`animation::playback::timer`; bound `AnimationWorld`). **new.**
- `play_animation`: `func_80102424`: plays an entry of the actor's animations and makes it the actor's state (`play_animation`; bound `AnimationWorld + EngineWorld`). **reused (same name and signature as `SwitchServices`).**
- `update_stun_fx`: `_subaddiefx_entrypoint_0`: a frame of the stun effect around a bone (`update_stun_fx`; bound `ModelWorld + EngineWorld + ParticleWorld + SoundWorld + ViewWorld`). **new.**
- `stop_stun_fx`: `_subaddiefx_entrypoint_1`: stops the stun effect (`stop_stun_fx`; bound `ActorWorld + SoundWorld`). **new.**
- `play_one_shot_at`: `_subaddieaudioquick_entrypoint_3`: plays a sound once at a point of the actor (`play_one_shot_at`; bound `AnimationWorld + SoundWorld`). **new.**
- `update_loop_sound`: `_subaddieaudioloop_entrypoint_4`: keeps the actor's loop sound going (`update_loop_sound`; bound `ActorWorld + SoundWorld`). **new.**
- `main_player`: `func_800F54E4`: the main player (`Roster::main`; bound `PartyWorld`). **reused (same name and signature as `SwitchServices`).**
- `push_out_of_cylinder`: `func_800F4EC8`: pushes a player out of a cylinder (`push_out_of_cylinder`; bound `PlayersState + BySlotServices`). **new.**
- `yaw_to_player_of`: `func_8010CD50`: the yaw from the actor to a player (`yaw_to_player_of`; bound `ActorWorld + PlayerWorld`). **new.**
- `territory_volume`: `func_800CC63C`: a volume of a territory group (`ZoneBounds::territory_volume`; bound `SpatialState`). **new.**
- `player_in_territory`: `func_8010C500`: whether the player is in the actor's territory (`player_in_territory`; bound `ActorWorld + SpatialWorld`). **new.**
- `noticeable_player_within_cylinder`: `func_8010C9FC`: whether a player the actor can notice is in a cylinder (`PlayerSense::noticeable_player_within_cylinder`; bound `PlayerWorld`). **new.**
- `is_turn_frame`: `_subaddierouteDll_entrypoint_4`: whether this frame is the actor's turn frame (`is_turn_frame`; bound `ActorWorld + EngineWorld`). **new.**
- `turn_randomly_unless_blocked`: `_subaddierouteDll_entrypoint_6`: turns the actor to a random yaw unless the last step was blocked (`turn_randomly_unless_blocked`; bound `ActorWorld + EngineWorld`). **new.**
- `steer`: `_subaddierouteDll_entrypoint_7`: steers the actor (`steer`; bound `SteerWorld`). **new.**
- `turn_after_step`: `_subaddierouteDll_entrypoint_5`: turns the actor after a steering step (`turn_after_step`; bound `ActorWorld + EngineWorld`). **new.**
- `acquire_route`: `_subaddierouteDll_entrypoint_1`: gives the actor a route in its territory (`acquire_route`; bound `ActorWorld + SpatialWorld`). **new.**
- `assign_territory_here`: `_subaddieDll_entrypoint_1`: gives the actor the territory it stands in (`assign_territory_here`; bound `ActorWorld + SpatialWorld`). **new.**
- `move_actor_scaled`: `func_8010C3A8`: moves the actor by a move word with a speed scale (`move_actor_scaled`; bound `StepsEnv`). **new.**
- `move_actor_or_stay`: `func_8010BA80`: moves the actor, undoing a step that ends in given bits (`move_actor_or_stay`; bound `StepsEnv`). **new.**
- `button_frames`: `_subaddiejoy_entrypoint_6`: the frames a button of the actor's controller has been held (`kit::joy::button_frames`; bound `JoyWorld`). **new.**
- `steer_by_stick`: `_subaddiejoy_entrypoint_3`: the stick's strength, and the steering it gives (`kit::joy::steer_by_stick`; bound `JoyWorld`). **new.**
- `hit_from_point`: `func_800F7A2C`: hits a player from a point (`hit_from_point`; bound `SendBounds`). **new.**
- `set_respawn_state`: `func_80107070`: sets the respawn state of an actor (`set_respawn_state`; bound `PhysicsWorld + AnimationWorld + EngineWorld + ManagerWorld + SoundWorld + SpatialWorld + TriggerWorld`). **new.**
- `standard_pre_draw`: `func_801015D0`: the standard pre-draw of the actor's model (`standard_pre_draw`; bound `DrawWorld`). **new.**
- `set_part_selector`: `func_800DF744`: sets the shown state of a part of the model (`set_part_selector`; bound `ModelRenderWorld`). **new.**

### Rule 18: world forwarding

`python3 tools/gen_world_forwarding.py` was run after the last body edit (`--check` clean). No override rows, no forward config edit, no load row. Changed by regeneration: 2 files of 46: `crates/bt-game/src/world/forward/content_interactables.rs` (the stand-in of `BatteryServices`, 46 `not_ported!` methods) and `crates/bt-game/src/world/forward/mod.rs` (the bundle list: `BatteryWorld`).

### For W2b (`<Module>Data` types with decomp symbols)

- `BatteryData`: three light colours (`D_80801B3C_chfactorybattery`: the stunned light; `D_80801B48`: the spark's dark end; `D_80801B54`: the bright end; three ints each, as `IntRgb`), the two sounds (`D_80801B60`: the step, `D_80801B78`: the spark's loop; the oracle reads the low halfword of the first word, 0x04D5 and 0x052E, as `SoundScriptRef`) and the wanderer's speed curve `D_80801B88` (four points of two floats: `CurvePoint`). The descriptor of the update kind is `D_80801BA8_chfactorybattery` (overlay 577), the passenger handlers' is `D_80801B34`.
- The sockets and the map to flag table are consts of the module (they are code constants in the original: `func_80800480`, `func_80800580`), not ROM data.

### Integration notes

- `integration/lib_rs.txt`: `pub mod content_interactables_battery;`. One `SPEC` constant in the adapter; the registry entry is `content_interactables_battery::SPEC`.
- `integration/mapping.toml`: one `[[tu]]` block, status `in_progress` (22 of 26 aliased; `rest_fns.py` shows 0 open for the plan's target; the four door functions of the TU have no alias until 5a-1's `battery_door` lands). `integration/types.toml`: `BatteryData`, `BatteryLocal`, `BatteryStun`, `BatteryRoute` (all `origin = []`, port-only). `integration/deviations_sec5.md`: one B-10 row (`update`). No mapping status was changed in the repository.
- Standard-slots note: the kind uses the update, on_remove and on_message slots only; the other slots are the framework's.
- Test code: `port_tests/src/content_interactables_battery.rs`, test `port_tests/tests/content_interactables_battery.rs`, spec `verification/specs/bt_game_content/interactables/battery.toml` (generated by `scratch/gen_spec.py`).

### Deviations and equivalence decisions

- **\[D\] The own helpers are functions of the module** (`floor_done`, `floor_flag`, `on_battery_floor`, `slot_delivered`, `socket`, `taxi_slot`, `enter_state`, ...), compared one by one with `callees = "function"`; the tables of maps (flags, sockets, placements) are consts keyed by the map id.
- **\[D\] The states are an index into the animation table** (`states::STUNNED` ... `SOCKET`, `AnimationIndex`), as in the original (`unk70_10` is the animation number).
- **\[O\] A delivery needs a socket**: `on_taxi_event` for a delivered passenger on a map that is not a battery floor panics (the original copies an unwritten stack point); the oracle keeps the cases off that path (a delivery runs on a floor map). `snap_to_placement` panics when no prop is found (the original's search result is not read, the stub answers 1): not covered, a precondition.
- **\[O\] Blocks are the heap's**: the two data blocks (`BatteryStun`, `BatteryRoute`) are the objects of the handle table in the oracle (the kit's block functions run for real; the allocation `func_8001B668` is the only stub and the adapter logs it where the port allocates a block without a call). The route block's reset (`_subaddierouteDll_entrypoint_3`, the port's `SteerResult::reset`) is logged the same way.
- **\[D\] The route library's entry 1 and the others stay stubs** (a loaded overlay turns the loader stub into the real call, so the specification does not load `subaddierouteDll`).

### Verification

- Oracle: 12 tickets (w4-o0001 to w4-o0012; o0002 was cancelled before it started; o0008 passed with every entry green, o0012 on the final tree, PASSED: 22 entry lines, 33000 cases, 0 mismatches), plus w4-o0009 for the taxi pack (`actors_player_taxi_pack`, 45 entries, 0 mismatches). o0001: the marker's unlisted words were random (prop pointer), the array inputs read as objects, allow lists of the kit; o0003: the original left the allowed code at the collision-bit helpers and the route library, a delivery off a floor in the port; o0004 to o0007: kit math helpers of `update` (angle compare, `mlAbsF` ...) and the message send's overlay lookups; o0007: two cases with a subnormal intermediate in `update` (B-10, `b10` on the function, row in the fragment).
- Mutation: 363 mutants (357 generated by `scratch/gen_mutants.py`, frozen as m0000 to m0356; m0357 to m0362 appended by `scratch/gen_mutants_append.py`: compiling copies of the six build-error mutants m0053, m0163, m0287, m0312, m0350, m0354). Tickets: w4-0001 (m0000 to m0099: 96 caught, 3 survived, 1 build-error), w4-0003 (m0100 to m0356 and three re-runs: 244 caught, 11 survived, 5 build-error), w4-0002 and w4-0004 cancelled before they started (tree edits / lints), w4-0005 and w4-0006 (a full round and the eight survivors with the equivalence flags, before the adapter's clippy fixes: 349 caught, 8 survived, 6 build-error; stale since), and the **final round** w4-0007 (all 363 mutants on the final tree, after the last edit of any kind: 349 caught, 5 survived, 3 expected-equivalent, 6 build-error whose compiling copies m0357 to m0362 are all among the caught; "source hash of the result = source hash of the final tree: yes"). After w4-0001 the oracle test got steering for what its survivors showed (the pick's target at the socket's range of 1000, placements that name no slot, the driven yaw at its target) and the stun effect's stubs got an `inout` block (the original's real effect on it): that closed m0037, m0058, m0162, m0168, m0296. What stays:
  - m0198 (`-` as `+` in the hop's progress): equivalent (`expect = "equivalent"`), `sin_degrees` has the period 360 and the two progresses differ by 360 degrees.
  - m0201 (the else branch's progress 0 as 1.0): equivalent, sin(180 degrees) is 0 as sin(0) is.
  - m0346 (`DAMP_DEAD_ZONE` 2 instead of 1): equivalent, the damped turn is entered only when the yaw is 3 degrees or more from its target, so a zone below 3 is never reached.
  - m0166 and m0169 (`<` as `<=` in the wanderer's aim window): **coverage gap** (rule 20), the borders are the equality of `toward + 90` and `away` (or `away` and `toward - 90`) with `toward` an arctangent: a measure-zero event for the random and special values.
  - m0003, m0143, m0177 (a motion written back after `taxi_start_drop`, `taxi_drop` and `move_actor_scaled`): **coverage gap**, those stubs have no effect on the actor's motion (the original's kit changes it, the oracle's stub cannot: its arguments are the actor and scalars), and the effect of the kit functions is the kit's own oracles' business.
- Coverage gaps (rule 20): `taxi_start_drop`'s change of the motion (and the other taxi stubs) is not observable, the oracle's stubs have no side effects (m0003); `play_animation` never changes the state in the oracle; `snap_to_placement`'s panic path (cubesearch stub answers 1); data blocks absent in states that need them are preconditions.
- Process slips: one `cargo check -p port_tests --lib --tests` (all test targets of port_tests, check only) instead of `--test content_interactables_battery`; one `git status` typed by mistake inside a combined command (read-only, output discarded); `mut.sh status`/`wait` polling with a short `read -t` loop once while another worker's mutation job blocked cargo. No git otherwise.
- Gate: see the coordinator's message (run after this report).
