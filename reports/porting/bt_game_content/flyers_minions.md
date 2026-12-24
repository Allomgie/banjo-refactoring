## Findings: the four members of the flyer and the minions of Hag 1's arena (wave 5, unit 5b-1 flyers_minions)

`bt_game_content::actors::enemies::{lil_terry, zubba, fire_imp}` and `actors::bosses::hag1::minions::{fly, ground, spawner}`: all 25 functions of six overlays, seven actor kinds. Plan: `docs/plans/5b/g1/flyers_minions.md`.

| TU | Rust | Functions | Kinds |
|---|---|---|---|
| `overlays/ch/lilterry.c` | `enemies::lil_terry` | 2 | 1 |
| `overlays/ch/zubba.c` | `enemies::zubba` | 3 | 1 |
| `overlays/ch/fire/imp.c` | `enemies::fire_imp` | 3 | 1 |
| `overlays/ch/digger/fly.c` | `hag1::minions::fly` | 3 | 2 |
| `overlays/ch/digger/ground.c` | `hag1::minions::ground` | 7 | 1 |
| `overlays/ch/digger/groundgen.c` | `hag1::minions::spawner` | 7 | 1 |

### The port

- **Shape:** the flyer's members and the ground minion take their descriptor from the library (`flyer::member_info`, `walker::member_info`) and replace the slots they have functions of their own for. Block 0 is a plain `Flyer` or `Walker`; the fire imp's `FireImp` adds the chatter timer.
- **Shared item added:** `ai/flyer.rs`: `member_info::<W, S>(handlers)`, one new function, no change to existing code. The table of contact handlers is a parameter: the fire imp has `FIRE_IMP_HIT` (13), the others `FLYER_HIT` (12).
- **Merged:** the two getters of `chdiggerfly` are one `info` with two aliases.
- **`landed`** (lifecycle bit 20) is `minions::set_landed`, visible in `actors::bosses::hag1` (P2-18). The spawner sets it at the end of a throw, a placed ground minion in its first update. The boss's attacks and the lift of the arena's exit will set it too.
- **The descriptors' standard slots** (the path follower, the spawn) and the empty hook `func_80102EC0` are left `None` and named in the module docs (D-W5-111).
- **`actors/bosses/hag1.rs`** is based on w2's file, with only `pub mod minions;`. `pub mod shell;` is left out until main has `shell.rs`.
- **Hunks outside the modules:** `actors/enemies.rs`, `actors/bosses.rs` (modules, bounds, kinds), `state.rs` (`Enemies::{fire_imp, zubba}`, `Bosses::hag1_minions`), `actor_ids.rs` (`GROUND_MINION`), `handlers.rs` (`FIRE_IMP_HIT`), `ai/walker.rs` (`set_notice_delay` is `pub(in crate::actors)`, allowed by the coordinator).

### Missing results (Q-5b1-16), settled with the built object

- `ground::on_message` returns the walker's reply with a block and 0 without one.
- `spawner::on_message` returns 1 for the two messages it takes and 0 for another; the oracle compares the result.

### Services (rule 19a)

Each line names the original callee, the port item and its bound. Lil Terry and the flying minions need the flyer's services only.

- `ZubbaServices::update_loop_sound_in_range`: `_subaddieaudioloop_entrypoint_5`: keeps the actor's loop sound going while it is enabled and the listener is within the range, the standard one for `None` (`kit::audio::update_loop_sound_in_range`; bound `ActorWorld + SoundWorld + PlayerWorld + CutsceneWorld + ViewWorld`).
- `FireImpServices::step_timer_or_expire`: `func_800D90A4`: counts a timer down by the frame's time; whether it is at or below 0 (`FrameTime::step_timer_or_expire`; bound `EngineWorld`).
- `GroundMinionServices::assign_territory_here`: `_subaddieDll_entrypoint_1`: gives the actor the territory at its position; whether there is one (`kit::util::assign_territory_here`; bound `ActorWorld + SpatialWorld`).
- `GroundMinionServices::start_animation`: `func_80101FDC`: starts an animation, which is also the state (`playback::start_animation`; bound `AnimationWorld + EngineWorld`).
- `MinionSpawnerServices::next_unit`: `func_800DC0C0`: a random number from 0 to 1 (`Rng::next_unit`; bound `EngineWorld`).
- `MinionSpawnerServices::next_float_in`: `func_800DC178`: a random number of a range (`Rng::next_float_in`; bound `EngineWorld`).
- `MinionSpawnerServices::step_timer`: `func_800D9078`: counts a timer down by the frame's time; whether it reaches 0 (`FrameTime::step_timer`; bound `EngineWorld`).
- `MinionSpawnerServices::territory_volume_at`: `func_800CC338`: the volume of a territory group that holds a point, trying one first; -1 for none (`SpatialWorld::territory_volume_at`).
- `MinionSpawnerServices::map_segment_hit`: `func_800BEF00`: the first triangle of the map between two points; `to` becomes the hit point (`map_query::map_segment_hit`; bound `MapQueryWorld`).
- `MinionSpawnerServices::defer_message`: `func_80108B04`: sends the actor a message after the actor loop (`spawn::defer_message`; bound `DeferredWorld`).
- `MinionSpawnerServices::start_animation`: `func_80101FDC`: starts an animation, which is also the state (`playback::start_animation`; bound `AnimationWorld + EngineWorld`).
- `MinionSpawnerServices::play_one_shot`: `_subaddieaudioquick_entrypoint_2`: plays a one-shot sound of the actor at a point (`kit::audio::play_one_shot`; bound `ActorWorld + SoundWorld`).
- `MinionSpawnerServices::main_player_push_out_of_cylinder`: `func_8008FB10`: pushes the main player out of a cylinder; whether it pushed (`main_player_push_out_of_cylinder`; bound `PartyWorld + PlayerWorld`).
- `MinionSpawnerServices::spawn_debris`: `func_800B4470`: a burst of debris (`effects::spawn_debris`; bound `ParticleWorld + EffectTablesQuery`).
- `MinionSpawnerServices::play_positional_sound_muffled_underwater`: `func_800C4104`: plays a sound at a point, muffled under water (`SoundWorld::play_positional_sound_muffled_underwater`).

### Rule 18: world forwarding

- `gen_world_forwarding.py` was run after the last body edit, and `--check` is clean. No override rows, no config edit.
- Changed: `crates/bt-game/src/world/forward/{content_actors_bosses.rs, content_actors_enemies.rs, mod.rs}` (15 services of this unit).

### For W2b (data with decomp symbols)

- `ZubbaData`: `buzz` is `D_808001C0_chzubba`.
- `FireImpData`: `chatter` is `D_80800240_chfireimp`.
- `MinionSpawnerData`: `throw_sound` is `D_80800548_chdiggergroundgen`, `landing_dust` is `D_80800554_chdiggergroundgen`.
- `GroundMinionData`: `stomp_particle` is `D_80800450_chdiggerground`.

### Integration notes

- `integration/lib_rs.txt`: three adapters and `content_enemies_ai_flyer_cases`, a helper without a `SPEC` (the flyer's cases, moved out of its test so that the members' test can use them).
- **MODULES entries** (in my `port_tests/src/lib.rs`): `content_actors_enemies_flyers_{fire_imp,fly_minion,lil_terry,zubba}`, `content_actors_bosses_hag1_spawner`, `content_actors_bosses_hag1_ground_minion`, `content_actors_bosses_hag1_ground_minion_requests`.
- **The flyer's adapter and test changed**, its results did not (32 entries, 0 mismatches): `HostShape`, items made `pub(crate)`, the cases moved out.
- **Taken over from w6 (5b-1 walkers), byte for byte:** `ai/walker/common.rs`, `enemies/ai/walker.toml`, `src/content_enemies_ai_walker.rs`, `tests/content_enemies_ai_walker.rs`.
- **Merged with main's newer state:** `ai/walker.rs` (main's plus w6's `member_info`) and `src/content_enemies_ai_walker_cases.rs` (w6's plus main's newer case of a cue without a free source).
- `integration/mapping.toml`: six `[[tu]]` blocks, all `ported`. `integration/types.toml`: 7 types. `integration/deviations_sec5.md`: one B-10 row. `integration/deviations.md`: two rows (null guards).

### Deviations and equivalence decisions

- **No difference in behaviour is known** apart from tiny numbers (below), which have a row in `integration/deviations_sec5.md`, and from the two guards below, which the game does not reach.
- **Two guards panic where the console writes through a null pointer** (two rows in `integration/deviations.md`, both unreachable): `spawn_minion`, if the minion cannot be spawned (the standard constructor always gives an actor), and `carry_minion`, if the thrown minion is gone (until it lands it has no contacts, takes no message and is deleted by nobody; a map that is left saves it with its spawner). The two panics have no unit test.
- **`choose_landing` draws until a point fits**, as the original does. The test bounds the draws by what the case's stubs answer; the port has no bound.
- **The link to a minion that is gone** is cleared in the spawner's block when it is looked up, as the original's callee does through the pointer it gets.
- **`walker::start` always answers true** (Q-5b1-3), so the early return of `ground::wake` is unreachable. The port keeps the branch as the original has it.
- **Tiny numbers (B-10).** The two shared case files (the flyer's and the walker's) keep places, angles and headings at 0 or 1e-6 and more; this unit adds no filter of its own. What the limits leave out was measured with a copy of the tests without them (12 hook functions of the flyer's members and the ground minion, 37000 cases, w4-o0009; the copy is deleted):
  - 313 cases differ: `zubba::update` 114, `fire_imp::update` 114, `ground::emit_stomp_ring` 61, `ground::on_message` 19, `ground::update` 3, `fire_imp::first_update` 1, `fly::first_update` 1. The other five functions have none.
  - 308 agree when the host flushes subnormal results to zero, as the console does.
  - In 4 (`fire_imp::update` 2, `ground::update` 2) both sides stop at the yaw of a vector whose squared length is zero. The port panics in `trig::arcsin_cells`; the last functions the console enters are the yaw's (`func_800F1EA4` or `func_800F1DF4`), `func_80013B70` and `func_80013ABC`, the original of `arcsin_cells`. Until then both sides have the same calls, objects and state. This is shown to the function, not to the instruction: the harness does not give out the address of the stop.
  - 1 (`ground::update`, case 219) has nothing to do with tiny numbers: the copy drew a stick strength of about 910000, and the target speed does not fit an `i32`. Both sides stop. The stick gives 0 to 1.
  - The spawner was not measured: its cases have no lower limits, and its oracle has 0 mismatches.

### Verification

- Unit tests: none of the unit's own. The functions are hooks and constants, which the oracle covers.
- Oracle: 11 tickets in w4, 10 of them ran (o0008 was cancelled).
  - o0001: the flyer's members, 11 entries, 0 mismatches; the flyer's own test with its cases moved out, 32 entries, 0 mismatches. The spawner's spec did not load.
  - o0002 to o0004: corrections of the spawner's spec and adapter (callback fields, the log of a NULL argument, a missing allow entry). The port was not changed for them.
  - o0005: the spawner, 7 entries, 21000 cases, 0 mismatches.
  - o0006: the ground minion, 7 entries, 21000 cases, 0 mismatches; the walker's own test on the merged files, 76 entries, 129100 cases, 0 mismatches.
  - o0007 and o0009: the B-10 measurement.
  - o0010: all three tests of the unit and the flyer's on the final tree, before the mutants: 57 entries, 0 mismatches.
  - o0011: the same with `ground_requests.toml`, after round 1 of the mutants: 58 entries, 0 mismatches.
- **Directed cases:** a heading refused and a point outside the territory in the spawner's landing loop; the throw at its first and last point and in the frame that ends the timer; the listener at the exact edge of the fire imp's chatter; the Zubba's buzz in the first and last state of its range and in both neighbours; the ground minion placed and spawned, with and without block 0.
- Mutation, round 1: all 199 mutants in w4-0001: 193 caught (12 of them by a panic), 3 survived, 3 build errors.
  - m0093 (the argument of the message that activates a waking minion) was a gap: `ground.toml` leaves the argument of every message out, because the argument of the walker's own state requests has an unset byte. `ground_requests.toml` runs the update once more with those requests as a stub and compares the argument.
  - Equivalent: m0089 (the descriptor's draw slot dropped) and m0124 (the condition of the draw negated). The walker's draw hook is the standard draw and nothing else, which is also what the minion's hook calls for a sleeping one, so both arms make the same call.
  - m0016b, m0049b and m0063b are the compiling copies of the build errors m0016, m0049 and m0063 (an index beyond an array of two).
- Mutation, last round: the whole job of 202 mutants on the final tree in w4-0002: 197 caught (12 of them by a panic), 2 equivalent (above), 3 build errors with their compiling copies caught; no timeout. Source hash of the result = source hash of the final tree: yes.
- `rest_fns.py` for the plan: 0 open.
