## Findings: the six members of the walker (wave 5, unit 5b-1 walkers)

`bt_game_content::actors::enemies::{bigfoot, pirate, warrior, goblin, fairground_worker, tdl_dinosaur}`: all 23 functions of six overlays, nine actor kinds. Plan: `docs/plans/5b/g1/walkers.md`.

| TU | Rust | Functions | Kinds |
|---|---|---|---|
| `overlays/ch/bigfoot.c` | `bigfoot` | 2 | 1 |
| `overlays/ch/lagoon/pirate.c` | `pirate` | 2 | 1 |
| `overlays/ch/warriorbaddy.c` | `warrior` | 2 | 1 |
| `overlays/ch/factory/goblin.c` | `goblin` | 4 | 1 |
| `overlays/ch/fair/groundworker.c` | `fairground_worker` | 8 | 4 |
| `overlays/ch/dino/coaster.c` | `tdl_dinosaur` | 5 | 1 |

### The port

- **Shape:** a member's block 0 is a plain `Walker`. Its descriptor takes the walker's hooks from `walker::member_info::<W, Walker>()` and replaces the slots it has functions of its own for.
- **Shared items added:**
  - `ai/walker.rs`: `member_info`, the walker's descriptor for a member.
  - `ai/walker/common.rs`: `GroundRing`, `emit_ground_ring` and `GroundRingServices`, the ring of particles of a stomp (plan C16). The goblin and the workers use it; the ground minion will.
- **Merged:** the four getters of `chfairgroundworker` are one `info` with four aliases. Their descriptors have the same hooks; `WORKERS` holds the four ids and data places.
- **Hunks outside the modules:** `actors/enemies.rs` (modules, bounds of `EnemiesWorld`, `enemy_kinds`) and `state.rs` (`Enemies::{fairground_worker, goblin, tdl_dinosaur}`).

### Differences to the plan

- **The warrior's leash bit** is `presentation.overlay_resident()`, the accessor main has for it.
- **The roar** has no constant in `AbilityId`; `ROAR` is a private constant of `tdl_dinosaur`.
- **Registration:** `<kind>_kinds()` returns the entries, as the other enemies do; the plan has `<kind>_entry()` and `entries()`.
- **The dinosaur's two words in `Motion::velocity`** are read through private functions of the module.
- **The message hooks of the goblin and the workers** return the walker's result. The C has no `return`; the object code leaves the result of the call in `v0` (Q-5b1-16).

### Services (rule 19a)

Each line names the original callee, the port item and its bound. Every item needs more than `ActorWorld`, therefore a service. Bigfoot, the pirate and the warrior need the walker's services only.

- `GroundRingServices::add_emitter`: A new emitter with room for some particles (`func_800B53A4`; `EmitterManager::add`, `ParticleWorld`).
- `GoblinServices::next_int_in`: `func_800DC128`: a random integer between two bounds (`Rng::next_int_in`; bound `EngineWorld`).
- `FairgroundWorkerServices::place_shadow_by_state`: `_chbadshad_entrypoint_3`: places the actor's shadow under a bone while the actor is in a state of the list, else at the position (`shadow::place_shadow_by_state`; bound `ShadowWorld + ResourceWorld`).
- `DinosaurServices::approach`: `_subaddiedialog_entrypoint_7`: starts the dialog of a player who approaches, if there is one (`kit::talk::approach`; bound `ApproachWorld`).
- `DinosaurServices::start_animation`: `func_80101FDC`: starts an animation of the kind's table and makes it the actor's state (`animation::playback::start_animation`; bound `AnimationWorld + EngineWorld`).
- `DinosaurServices::main_player_learn_ability`: `func_8009032C`: teaches the main player an ability (`player::api::main_player::main_player_learn_ability`; bound `PartyWorld + BySlotServices`).
- `DinosaurServices::set_shot_scaled`: `_gcdialogcamera_entrypoint_3`: frames the dialog's camera by a framing at a scale (`dialog::camera::set_shot_scaled`; bound `DialogCameraBounds`).
- `DinosaurServices::set_shot_direction`: `_gcdialogcamera_entrypoint_5`: the rotation the dialog's camera looks from (`dialog::camera::set_shot_direction`; bound `DialogCameraBounds`).

### Rule 18: world forwarding

- `gen_world_forwarding.py` was run after the last body edit, and `--check` is clean. No override rows, no config edit.
- Changed: `crates/bt-game/src/world/forward/content_actors_enemies.rs` (`GroundRingServices`, `GoblinServices`, `FairgroundWorkerServices` and `DinosaurServices` with 8 `not_ported!` methods) and `forward/mod.rs`.

### For W2b (data with decomp symbols)

- `GoblinData`: `stomp_particle` is `D_808002E0_chfactorygoblin`.
- `FairgroundWorkerData`: `shadow_bone_states` is `D_80800428_chfairgroundworker`, `stomp_particle` is `D_80800430_chfairgroundworker`.
- `DinosaurData`: `ice_chunks` is `D_80800468_chdinocoaster`, `approach_dialog` is `D_80800528_chdinocoaster`, `dialog_framing` is `D_80800544_chdinocoaster`.

### Integration notes

- `integration/lib_rs.txt`: `content_actors_enemies_walkers` (the adapter) and `content_enemies_ai_walker_cases` (a helper without a `SPEC`: the walker's cases, moved out of its test so that the members' test can use them).
- **MODULES entries** (in my `port_tests/src/lib.rs`), all with the same `candidate`: `content_actors_enemies_walkers_<kind>`, six.
- `integration/mapping.toml`: six `[[tu]]` blocks, all `ported`. `integration/types.toml`: 4 types.
- `integration/deviations_sec5.md`: one B-10 row.
- **The walker's oracle test and adapter changed**, its results did not: w6-o0008 has 76 entries, 129100 cases, 0 mismatches.
  - Adapter: `HostShape` (the block of the test's host or the plain 0x1C bytes), items made `pub(crate)`, tables for the members' particles and ice lists, and the log of a kept block.
  - Cases: moved to `content_enemies_ai_walker_cases`; new are the start with a block that is there already and the switch `LOWER_LIMITS`, on by default, which only the B-10 measurement turned off.

### Deviations and equivalence decisions

- **No difference in behaviour is known**, and `integration/deviations.md` is not needed.
- **The descriptors' standard slots** (the path follower at +0x10, the spawn at +0x38) are not named in `member_info`, as in most kinds. Nothing in the port fills them yet; the coordinator takes that gap of the wiring to the author.
- **`walker::start` always answers true** (Q-5b1-3), in the original and in the port. The warrior tests the answer, so its other branch is unreachable; the port keeps the branch.
- **Tiny numbers (B-10).** The cases keep places, angles and headings at 0 or 1e-6 and more, and the stick's strength at one of four values. What the limits leave out was measured with a copy of the test without them (the 14 hook functions, 33000 cases; the descriptors have no float; the copy is deleted):
  - 206 cases in 8 functions differ: the dinosaur's `update` 50, `align_to_slope` 34 and `on_message` 7; the workers' `emit_stomp_ring` 48, `on_message` 21 and `update` 2; the goblin's `emit_stomp_ring` 30 and `on_message` 14.
  - 187 agree as they are when the host flushes subnormal results to zero, as the console does.
  - In 18 the console stops with a float trap. The port returns in 5 and panics in 13; with the flush it panics in all 18, so both sides stop. By the operands and the panic it is the yaw of a vector whose squared length is zero.
  - 1 case (the dinosaur's `update`) has nothing to do with tiny numbers: without the limits the copy drew a stick strength of about 1e6, and the target speed does not fit an `i32`. The console stops and the port panics. The stick gives 0 to 1.
  - The row in `integration/deviations_sec5.md` has the 205 cases of B-10.

### Verification

- Unit tests: none of the unit's own. The members are first updates, hooks and constants, which the oracle covers.
- Oracle: 10 tickets in w6, 8 of them ran (o0003 and o0005 were cancelled).
  - o0001 and o0002: the first runs. An allow list of the dinosaur was too short, and 12 cases of its message hook differed (B-10).
  - o0004, o0006 and o0007: a diagnosis copy of the test for the B-10 measurement; it is deleted. o0006 did not compile, o0007 is the measurement.
  - o0008: both tests, 0 mismatches. Members 23 entries, 54000 cases; walker 76 entries, 129100 cases.
  - o0009: the members' test after the cases of the damped turn back were added: 0 mismatches, 23 entries, 54000 cases.
- Mutation, round 1: all 187 mutants in w6-0001: 174 caught (11 of them by a panic), 12 survived, 1 build error.
  - m0014, m0023, m0025, m0037 and m0039 (a member's hook dropped, so that the walker's stands in the slot) ran against the getter only. The entries of the hooks are added to their targets.
  - m0134, m0136, m0138 and m0140 (an id of the workers) are caught by `content_kind_registration`, which is added to their targets.
  - m0160 and m0161 (the factor and the dead zone of the turn back) led to new cases: a time step of 0.1 and yaws on both sides of the dead zone.
  - Equivalent (accepted by the coordinator): m0085, the length of the up vector that stands in for a missing floor. `yaw_and_tilt_of_vector` answers `None` below a horizontal length of 0.01, so a vector straight up has no direction and both angles stay 0 for any length of it.
  - m0021b is the compiling copy of the build error m0021.
  - The walker's m0033 is in this job as `m0033w` and caught; the line in `enemies_ai_walker.md` is corrected.
- Mutation, round 2: the whole job, 188 mutants in w6-0002: 185 caught, 1 expected-equivalent, 1 build error, 1 survived. m0162 (the largest step of the turn back) was caught in round 1; the new cases had taken the place of the wide yaws that showed it. The cases have such yaws again; oracle w6-o0010: 0 mismatches, 23 entries, 54000 cases.
- Mutation, last round: the whole job again, 188 mutants on one tree in w6-0003 (source hash 4c4d2c80fd61): 186 caught (15 of them by a panic), 1 expected-equivalent (m0085), 1 build error (m0021, whose copy m0021b is caught), no survivor and no loop.
  - No verdict was carried over; every mutant ran in this job.
  - The tool's line: source hash of the result = source hash of the final tree: yes.
- **Not covered:** the warrior's branch for `walker::start` answering false. The walker's start always answers true, so the branch is unreachable (Q-5b1-3). The port keeps it as the original has it.
- `rest_fns.py` for the plan: 0 open.
