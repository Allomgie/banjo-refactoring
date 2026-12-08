## Findings: bt_game_core::actors::player::states::fly (wave 4d, s3/fly, TU `overlays/bs/bfly.c`)

All 52 functions of `overlays/bs/bfly.c` (the Banjo-Kazooie flight states: take-off, free flight, beak bomb, recovery, crash, bonk, hit, bounce, locked and drone flight, the family's interrupt answers and the ten state-hook rows with their getters) in `actors/player/states/fly.rs`, with the unit tests in `fly/tests.rs` and the stand-in world `fly/test_world.rs`. Oracle test `actors_player_states_fly` (5 tests, 52 spec entries of 3000 cases each, 0 mismatches, 0 undefined; the last run took 100 s). The TU is set to "ported" in the mapping fragment: every function carries a `doc(alias)`.

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_80800000_bsbfly` | `spawn_flight_sparkle` | 3000 | 0 | 0 |
| `func_808000AC_bsbfly` | `set_up_flight_movement` | 3000 | 0 | 0 |
| `func_80800128_bsbfly` | `enter_flight_session` | 3000 | 0 | 0 |
| `func_80800188_bsbfly` | `leave_flight_session` | 3000 | 0 | 0 |
| `func_808009D0_bsbfly` | `mark_dive_impact` | 3000 | 0 | 0 |
| `func_80800A24_bsbfly` | `set_dive_phase` | 3000 | 0 | 0 |
| `func_80800C38_bsbfly` | `steer_dive` | 3000 | 0 | 0 |
| `func_80800D80_bsbfly` | `dive_contact_state` | 3000 | 0 | 0 |
| `func_8080145C_bsbfly` | `crash_dust_ring` | 3000 | 0 | 0 |
| `func_808015C4_bsbfly` | `crash_sounds` | 3000 | 0 | 0 |
| `func_80801BB4_bsbfly` | `flight_interrupt` | 3000 | 0 | 0 |
| `func_8080042C_bsbfly` | `fly_interrupt` | 3000 | 0 | 0 |
| `func_808003E0_bsbfly` | `take_off_exit` | 3000 | 0 | 0 |
| `func_80800248_bsbfly` | `take_off_enter` | 3000 | 0 | 0 |
| `func_80800320_bsbfly` | `take_off_update` | 3000 | 0 | 0 |
| `bsbfly_entrypoint_0` | `take_off_hook` | 3000 | 0 | 0 |
| `func_80800454_bsbfly` | `fly_exit` | 3000 | 0 | 0 |
| `func_8080050C_bsbfly` | `fly_enter` | 3000 | 0 | 0 |
| `func_80800624_bsbfly` | `fly_update` | 3000 | 0 | 0 |
| `bsbfly_entrypoint_1` | `fly_hook` | 3000 | 0 | 0 |
| `func_80801138_bsbfly` | `beak_bomb_exit` | 3000 | 0 | 0 |
| `func_80800D50_bsbfly` | `beak_bomb_enter` | 3000 | 0 | 0 |
| `func_80800F10_bsbfly` | `beak_bomb_update` | 3000 | 0 | 0 |
| `bsbfly_entrypoint_2` | `beak_bomb_hook` | 3000 | 0 | 0 |
| `func_80801178_bsbfly` | `recovery_exit` | 3000 | 0 | 0 |
| `func_80801208_bsbfly` | `recovery_enter` | 3000 | 0 | 0 |
| `func_80801334_bsbfly` | `recovery_update` | 3000 | 0 | 0 |
| `bsbfly_entrypoint_3` | `recovery_hook` | 3000 | 0 | 0 |
| `func_8080183C_bsbfly` | `crash_exit` | 3000 | 0 | 0 |
| `func_808014E8_bsbfly` | `crash_enter` | 3000 | 0 | 0 |
| `func_808016B4_bsbfly` | `crash_update` | 3000 | 0 | 0 |
| `bsbfly_entrypoint_4` | `crash_hook` | 3000 | 0 | 0 |
| `func_808018F4_bsbfly` | `knocked_exit` | 3000 | 0 | 0 |
| `func_8080188C_bsbfly` | `bonk_enter` | 3000 | 0 | 0 |
| `func_808018D0_bsbfly` | `knocked_update` | 3000 | 0 | 0 |
| `bsbfly_entrypoint_5` | `bonk_hook` | 3000 | 0 | 0 |
| `func_808019A4_bsbfly` | `knocked_exit` | 3000 | 0 | 0 |
| `func_8080193C_bsbfly` | `flight_hit_enter` | 3000 | 0 | 0 |
| `func_80801980_bsbfly` | `knocked_update` | 3000 | 0 | 0 |
| `bsbfly_entrypoint_6` | `flight_hit_hook` | 3000 | 0 | 0 |
| `func_80801A44_bsbfly` | `flight_bounce_exit` | 3000 | 0 | 0 |
| `func_808019EC_bsbfly` | `flight_bounce_enter` | 3000 | 0 | 0 |
| `func_80801A1C_bsbfly` | `flight_bounce_update` | 3000 | 0 | 0 |
| `bsbfly_entrypoint_7` | `flight_bounce_hook` | 3000 | 0 | 0 |
| `func_80801B80_bsbfly` | `flight_locked_exit` | 3000 | 0 | 0 |
| `func_80801A80_bsbfly` | `flight_locked_enter` | 3000 | 0 | 0 |
| `func_80801AEC_bsbfly` | `flight_locked_update` | 3000 | 0 | 0 |
| `bsbfly_entrypoint_8` | `flight_locked_hook` | 3000 | 0 | 0 |
| `func_80801CBC_bsbfly` | `flight_drone_exit` | 3000 | 0 | 0 |
| `func_80801C58_bsbfly` | `flight_drone_enter` | 3000 | 0 | 0 |
| `func_80801C9C_bsbfly` | `flight_drone_update` | 3000 | 0 | 0 |
| `bsbfly_entrypoint_9` | `flight_drone_hook` | 3000 | 0 | 0 |

### Design

One module of hooks and getters plus the flight families' shared part (the session, the helpers the two families share with the literals as a `FlightProfile`, and the hooks the two TUs have byte for byte); `kazooie::fly` calls that part. The ten states share one session (class 9 of the state table): `enter_flight_session` allocates the 0x20-byte flight memory when the previous state is not of class 9 and `leave_flight_session` frees it when the next is not (`StateMemory::Flight`, `FlightMemory` {countdown, dive start, dive direction, queued flap}). The scratch words +0x15C (the boost the fly state starts on) and +0x160 (the phase of the state) are views over `StateScratch`; the phases are the enums `DivePhase`, `ClimbPhase`, `CrashPhase`, `RecoveryPhase` (each with `of(u32)`; the original stores a number and another number does nothing but let the update decide).

The services the module needs are the narrow trait `FlightStateServices` (one method per original callee that no other owner has) beside the existing `AttackServices`, `FlightServices` and `FlightWorld`. Callees of the movement, collision, physics and flag blocks run for real (they are in `allow` of the spec entries): the port calls `reset_gravity`, `reset_terminal_velocity`, `set_physics_mode`, `player.is_stable()`, the first-person mode, the collision tracker's contact and floor flags directly, so no stub stands for them.

The adapter (`port_tests/src/actors_player_states_fly.rs`) reuses `AtkWorld` (new fields `data` and `shot_memory`): it loads the player's blocks (boost, state timer, water, buttons, flight, first person, collision tracker, common, invulnerability, pitch, roll, position, state block, stick) and the flight memory, runs the port and writes them back; the flight memory is allocated, written in place or freed on the served heap as the port's value says against what the record held. The decoded cases leave the stub values at zero, so `populate` draws them (`stub_outputs`), the `random_bool` stubs, the stick's and the state table's marks and the memory.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| C-services: `baphysics_reset_gravity`, `baphysics_reset_terminal_velocity`, `player_isStable`, `func_8008DD04`, `func_8009650C`, `func_80096628`, the first-person mode, the floor flags and `falling_far` as services | called directly on the player's blocks (`reset_gravity`, `is_stable()`, `collision.contact()`, `collision.floor_flags()`, `first_person.mode()`, `is_falling_far()`) | the oracle treats a callee as a stub or as real, never both: the originals call them in the middle of code that is real in the callee closure, so they run real | oracle runs w5-o0003 to o0011 |
| T12 `FlightMemory` (root file `states/memory.rs`) | `{countdown, dive_start, dive_direction, flap_queued}` with `Default`, accessors `StateMemory::flight()` / `flight_mut()` | the plan's block had no fields; the original's offsets (+0x00, +0x04, +0x10, +0x1C) are the layout of the spec. **Root file changed (T12): `memory.rs`.** | `bfly.c` (the `kazfly` offsets) |
| §9 camera calls | the dive camera, the flying camera flag and the death camera are `FlightStateServices` methods that ask `func_800A4CA8` (an object of the case) and pass it on | the callee's first argument is the camera pointer, not a number | oracle (pointer argument mismatch of `_ncbafly_entrypoint_4`) |
| §9 spec form | `func_800A4CA8` returns a `ptr` with `object = "Handle*"` and the `_ncba*` stubs take a `ptr` as first argument | a random word could normalise as the stack in the log | w5-o0007 |
| call closure of the spec generator | tail branches (`b`) to another function count as calls (`func_80013818` is reached by `b` from `func_800137AC`/`func_800137C4`) | the trig helper was missing from `allow` | w5-o0004 |

### C lookups

`bfly.c` was read in full for the K&R calls (see `decomp_notes.md`): `func_80800128_bsbfly()`, `func_80800188_bsbfly()` without arguments, the float literals passed as raw words, the doubled read of the squared distance in the beak bomb's update, and the dead read of the velocity in the recovery's update. The dive's direction is written in place into the flight's memory (`(u8 *) player->kazfly + 0x10`) by the aim and read by the camera call and the contact test.

### Glitch candidates and narrowed domains

- Glitch candidates: none found beyond the notes above. The crash's first phase tests the animation at 0.2 and the 0.92 test is its `else` (the death check runs only on the frame the animation passes 0.2): the port keeps the order.
- Narrowed domain 1 (memory): a function that allocates the flight memory (it calls `bastatemem_entrypoint_0`) meets none exactly when the previous state is not of class 9; every other function meets one. A state of the family without memory reads through a null pointer, and an enter with a memory left from a state that was not left is a state the machine does not produce.
- Narrowed domain 2 (B-10): eleven spec entries carry `b10` (`func_808019EC`, `func_80800D50`, `func_80800F10`, `func_8080188C`, `func_8080193C`, `func_80800A24`, `func_80800C38`, `func_80800248`, `func_8080050C`, `func_80800624`, `func_80800D80`, all `_bsbfly`): angles and directions just above the smallest normal float reach the rotation and the dive's contact test; the console flushes the subnormal products or stops, the port computes them. The angles are the camera's yaw and pitch in degrees and the directions unit vectors of the aim or stored velocities, so no caller passes such values. One row each in `deviations_sec5.md`.
- Narrowed domain 3: the dive's phase argument of `set_dive_phase` is a literal from 0 to 3 at every call.

### Declarations

`integration/types.toml`: `FlightTuning`, `DiveEnds`, `FlightProfile` (size 0x88), `DivePhase`, `ClimbPhase`, `CrashPhase`, `RecoveryPhase` (the other four plan types, `FlightMemory` and the scratch views, were declared by the plan or 4c-3). `types_classify --check` on a scratch copy of the catalogue: 0 problems. The mapping fragment sets `overlays/bs/bfly.c` to ported.

### Deferred closed

None: the register `mapping/deferred.toml` has no entry for this TU, so there is no `deferred.toml` fragment.

### Helpers

Called from other modules (not owned here): `actors::player::movement::flight` (`crash_launch`, `end_launch`, `enter_flight_first_person`, `flight_aim`, `flight_next_state`, `landing_next_state`, `leave_flight`, `red_feathers`, `start_flight`, `steer_flight`, `stop_wing_sound`, `take_off`, `update_wing_sound`, the traits `FlightWorld`, `MovementDataAccess`), `actors::player::movement::physics` (`reset_gravity`, `reset_terminal_velocity`, `set_physics_mode`), `states::beak_barge` (`AttackServices`), `states::feathery_flap` (`FlightServices`), `states::kazooie` (`hook_of`), `states::memory` (`FlightMemory`, `StateMemory`), `bt_core::math` (`vec3`, `scalar`, `trig`). Helper modules of the port: `fly/test_world.rs` (generated stand-in world), `fly/tests.rs`.

### Oracle and gate runs

`oracle.sh run actors_player_states_fly`: w5-o0011 passed (5 tests, 52 entries x 3000 cases, 0 mismatches, 100 s; each test well under 400 s). Final gate: `gate_full.sh 5 --no-stamp`: GREEN in 990 s on 24 cores (rerun after the review rework) (fmt, clippy -D warnings, cargo test, cargo doc, check_mapping tree/coverage/deferred, lint_port, spec_skeleton --check, types_classify --check, gen_tu_map --check, runner suite 674 of 674 passed).

### Unit tests

38 tests in `fly/tests.rs`: the ten hook rows name their four functions (function-pointer comparison against swapped-pointer mutants), the phase types take their words, and the decisions between two calls of one stub (the dive's contact test: water override, no contact, the bounce flag, a flat contact; the impact point; ending/holding the dive phase; steering without the stick).

### Mutation check

Generated once (`scripts/make_mutants.py`, frozen as `scripts/mutants.toml`; later ids only appended by `scripts/append_mutants.py` and `append_mutants2.py`): 725 mutants over the 52 targets: comparison, arithmetic, constant, float-literal, condition, `&&`/`||`, removed-call and boolean mutants of every line of `fly.rs`, the swapped function pointers of the ten hook rows (40), pairs of adjacent calls swapped (86), and delegations calling the wrong sibling or with a wrong argument (12 hand mutants, suffix C).

| Round | Ticket | Mutants | Result |
|---|---|---|---|
| 1 | w5-0001 | 725 | 637 caught by the oracle, 7 caught by the unit tests, 74 survived, 7 build errors (swaps of two calls that borrow `world` twice, and a `|`-to-`&` in a pattern: they do not compile and change no behaviour) |
| 2 | w5-0002 (`--only` the 74 survivors) | 74 | 24 caught by the new unit tests, 49 expected equivalent, 1 survived (`fly-A476`, the drone interrupt's one call) |
| 3 | w5-0003 (`--only fly-A476`) | 1 | 1 caught by the new unit test `the_drone_state_answers_an_interrupt_through_the_drone` |
| 4 | w5-0004 (`--only` the nine mutants whose equivalence the review withdrew: fly-A272, B12, B29, B35, B47, B59, B63, B67, B78) | 9 | 9 caught by new unit tests (they pin the order of a service call and the store before it with a probe, and the sign of zero in the steering) |

The 24 gaps of round 1 were closed with unit tests in `fly/tests.rs` (11 new tests plus the recording stand-in world with an answerable vector, delta and last state): the take-off's fall test at a vertical velocity of 0 (`<` against `<=`), the climb (the boost's count, the band 80 to 300 of the pitch with both bounds, the glide's duration 0.62, slow pitch rate and phase), the leave of the fly state (the egg-aim flags by the next state and the first person's mode), the dive's contact test (the health decides between the bonk and the knock-out), the beak bomb's distance bound (exactly 16 000 000 does not end the dive, 16 000 001 does), the crash's death announcement at health 0, the drone's physics mode at mode 14, the updraft's boost of 6.0 in the fly state only, the recovery's hover at exactly 0, and the drone interrupt.

Equivalent mutants (40, each with its reason in `mutants.toml` as `reason`; they still run every round and none was caught):
- Adjacent setters of different fields swapped (the yaw's update mode and bounded speed, the roll's and the pitch's rates, the gravity and the terminal velocity, the two egg-aim flag clears, the physics' target yaw, velocity, target speed and gravity, the scratch's phase and pending boost, the controller's index, duration, transition duration and playback type before `start()`, the roll's, pitch's and yaw's ideals, the boost's start and the scratch word, the flight block's climb bias and fast flag, the dive's flag and step timer, the steering and the pitch by the stick): B0, B1, B2, B8, B13 to B19, B21 to B23, B25, B26, B30 to B32, B36, B44, B45, B49 to B51, B56, B58, B68, B73, B75, B76 (the writes touch different fields and nothing reads either between them).
- B5 (the memory slot store against `start_flight`, which touches neither) and B77 (`pitch_by_stick` writes only the pitch's ideal; `update_wing_sound` reads the yaw, the camera, the flight block and the sound handle).
- B78 (`boost.update` against `set_state`), B12, B29, B35, B47, B59, B63, B67 (a service call swapped with a store) and A272 are not equivalent: in the game the service's callee may read the store (the state change runs the exit hook, which switches the boost off; the camera, the collision mode, the model height, the marker, the death announcement read the player's blocks), and a -0.0 from the removed rotation can reach the velocity. Each is caught by a unit test that reads the store at the moment of the call (a probe of the recording world) or compares the velocity bit for bit.
- `A173` (`<` to `<=` at a pitch target of exactly 300.0 stores the same 300.0), `A513`, `A514` and `B79` (the phase 0 stored in the beak bomb's enter is overwritten by the phase 1 of `set_dive_phase(Aiming)` with no read in between), `A550` (`crash_launch` tests only `mode == 0`, so the modes 1 and 2 are alike).

Source hash of the result = source hash of the final tree: yes (the last round, w5-0004, runs on the final tree; nothing is edited after its submit). Equivalents 40, survivors 0, build errors 7 (round 1).

