# Findings report: `bt_game_content::actors::bosses::dragon_brothers::{arena_pod, fireball, egg_shot, platform}` (wave 5, unit `5b-6 dragon_parts`)

The four parts of the dragon brothers' arena: the last 29 of the 60 functions of `overlays/ch/dragonbrothers.c` (plan `plans/5b/g6/dragon_parts.md`); the dragon itself (31) is the unit `dragon_brothers`. With this unit the TU is complete.
Modules `crates/bt-game-content/src/actors/bosses/dragon_brothers/{arena_pod,fireball,egg_shot,platform}.rs` with their unit tests in `<module>/tests.rs`, and `shared.rs` (see "Shape"); specification
`verification/specs/bt_game_content/actors/bosses/dragon_parts.toml`; adapter `port_tests/src/content_actors_bosses_dragon_parts.rs` with its test of the same name. `rest_fns.py` reports 0 open for the unit.

## Functions

| Original | Rust | What it does |
|---|---|---|
| `chdragonbrothers_entrypoint_1` | `arena_pod::entry` | The registry's entry of the pods. |
| `func_80803574` | `arena_pod::first_update` | The pod takes its place on the circle, lowered; after its dragon's defeat it is gone. |
| `func_808036E4` | `arena_pod::on_remove` | The removal: nothing to do. |
| `func_808036EC` | `arena_pod::set_state` | Puts the pod into a state. |
| `func_808037B0` | `arena_pod::egg_landed` | An egg has landed in the pod: an open pod throws it on, unless the eggs it has thrown and those on their way already are enough to close it. |
| `func_808038AC` | `arena_pod::update` | A frame of the pod. |
| `func_80803DC4` | `arena_pod::on_message` | Answers its own deferred message with the throw, and an egg that touches it by taking it. |
| `func_80803EFC` | `arena_pod::draw` | Draws the pod, with its inside when it is raised. |
| `chdragonbrothers_entrypoint_2` | `fireball::entry` | The registry's entry of the fireball. |
| `func_80803F4C` | `fireball::first_update` | Aims the ball at the player: the dragon has turned it already, the pitch is its own. |
| `func_808040A0` | `fireball::on_remove` | The removal: nothing to do. |
| `func_808040A8` | `fireball::update` | A frame of the flight. |
| `func_80804318` | `fireball::draw` | Draws the ball. |
| `func_80804350` | `fireball::on_message` | Dresses the pieces of its explosion, and throws a player back whom it touches. |
| `chdragonbrothers_entrypoint_3` | `egg_shot::entry` | The registry's entry of the egg shots. |
| `func_8080449C` | `egg_shot::first_update` | The egg leaves its pod, as the sprite of its type. |
| `func_80804610` | `egg_shot::advance_frame` | Shows the sprite's next frame. |
| `func_808046CC` | `egg_shot::leave_trail` | Leaves the puffs of the trail that are due, and in every other frame a fire egg's flame. |
| `func_808048A4` | `egg_shot::on_remove` | The removal: nothing to do. |
| `func_808048AC` | `egg_shot::hit_dragon` | Whether the egg hits the dragon: then it bursts. |
| `func_808049D4` | `egg_shot::burst` | The egg bursts: a grenade egg with its blast, the others with the burst of their type. |
| `func_80804AA4` | `egg_shot::update` | A frame of the flight. |
| `func_80804C6C` | `egg_shot::on_message` | Takes note of an explosion; no other message concerns it. |
| `func_80804C90` | `egg_shot::draw` | Draws the egg's sprite, however far it is. |
| `chdragonbrothers_entrypoint_4` | `platform::entry` | The registry's entry of the platform. |
| `func_80804CD0` | `platform::first_update` | The platform takes its place, lowered and upside down. |
| `func_80804DB0` | `platform::on_remove` | The removal: nothing to do. |
| `func_80804DB8` | `platform::set_state` | Puts the platform into a state; a move ends with a sound. |
| `func_80804E1C` | `platform::update` | A frame of the platform: at rest it waits for the dragon's command, else it moves on. |

## Shape

- **A module per part**, as the plan has it, and `dragon_brothers::shared`, which the plan does not have (the model is `mingy_jongo::shared`): the services of the parts, the registry's rows of the four kinds, the way to the dragon (`join_dragon`, `dragon_of`,
  `partner`), the brother of a part, and the random spin that the fireball and the egg shot have in common.
- **The pod's update** (`func_808038AC`, a switch of nine states) is a match over the state for what moves, and a table `next_state(state, command)` for where the dragon's command leads: the original repeats the switch over the command in six of its cases.
- **States have names** (`arena_pod::states`, `platform::states`); the types of egg are `egg_shot::egg_types`.
- **What the two brothers' fireballs differ in** is a pair of `BallData` in the content; the code asks once for the ball of its brother.
- **`EGG_HIT` (0x54)** stays in `dragon_brothers::messages`, where the dragon, its receiver, declares it; the egg shot uses it from there.
- **\[O1\] kept as they are**: the fireball's spin is added once in a frame, without the frame's time (C12); from the first frame of its flight on the egg shot has its position in the words of its spin, and turns by it (C20). The oracle compares the
  rotation and these words after each call. An egg shot that bursts on a wall is not taken off `eggs_in_flight` or `eggs_at_pod`, unlike one that hits the dragon.

## Services (rules 19, 19a)

`DragonPartsServices: DragonBrothersServices`: the parts use 19 methods of the dragon's trait and need the following on top. The dragon itself does not get them.

| Method | Original | Port item, bound |
|---|---|---|
| `next_unit` | `func_800DC0C0` | `Rng::next_unit`; bound `EngineWorld` |
| `next_float_in` | `func_800DC178` | `Rng::next_float_in`; bound `EngineWorld` |
| `start_animation` | `func_80101FDC` | `playback::start_animation`; bound `AnimationWorld + EngineWorld` |
| `segment_hit` | `func_800C6A7C` | `collision::segment_hit`; bound `CollisionEnv` |
| `sphere_hits_model` | `_subaddiecustomhits_entrypoint_2` | `kit::custom_hits::sphere_hits_model`; bound `ActorWorld + EngineWorld + ModelWorld + ModelRenderWorld + CollisionWorld` |
| `sprite_frame_count` | `func_800EC3E8` with `func_800AF5A0` | `markers::model_asset` with the sprite's `frame_count`; bound `ActorWorld + ModelWorld` |
| `set_keep_small` | `func_800E24D8` | `SpriteRenderer::set_keep_small`; bound `SpriteWorld` |
| `draw_billboard` | `_subaddiedraw25d_entrypoint_2` | `kit::draw_2_5d::draw_billboard`; bound `SpriteDrawWorld` |
| `run_particle_script` | `func_800BABB8` | `particles::script::run_script`; bound `ParticleWorld` |
| `set_emitter_flags` | `func_800BA5A8` | `Emitter::set_flags`; bound `ParticleWorld` |
| `spawn_egg_burst` | `_fxegg_entrypoint_0` | `egg_effects::spawn_egg_burst`; bound `EggBounds` |
| `spawn_egg_trail_slot12` | `_fxegg_entrypoint_1` | `egg_effects::spawn_egg_trail_slot12`; bound `EggBounds` |
| `spawn_egg_trail_slot11` | `_fxegg_entrypoint_2` | `egg_effects::spawn_egg_trail_slot11`; bound `EggBounds` |
| `spawn_fire_egg_flame` | `_fxegg_entrypoint_3` | `egg_effects::spawn_fire_egg_flame`; bound `EggBounds` |
| `spawn_egg_smoke` | `_fxegg_entrypoint_5` | `egg_effects::spawn_egg_smoke`; bound `EggBounds` |
| `spawn_golden_egg_trail` | `_fxegg_entrypoint_6` | `egg_effects::spawn_golden_egg_trail`; bound `EggBounds` |
| `play_in_channel` | `func_8010D930` | `ChannelPool::play`; bound `SoundWorld`, as `HitWorld::play_in_channel` |
| `explode` | `_chexploder_entrypoint_3` | `exploder::explode`; bound `ExploderBounds` |
| `set_exploder_section` | `_chexploder_entrypoint_9` | `exploder::set_exploder_section`; bound `ExploderBounds` |
| `set_exploder_impact_sound` | `_chexploder_entrypoint_13` | `exploder::set_exploder_impact_sound`; bound `ExploderBounds` |
| `set_exploder_dust` | `_chexploder_entrypoint_15` | `exploder::set_exploder_dust`; bound `ExploderBounds` |

Regeneration: `tools/gen_world_forwarding.py` wrote `crates/bt-game/src/world/forward/content_actors_bosses.rs`; `--check` passes. `shared.rs` calls `super::marker` by its path: an import of that name would reach the generated file, where it collides with the
parameters called `marker`.

## Differences from the plan

- C7: message 0x2C (`Message::OWNER_GONE`) goes to the egg that touches the pod itself; its marker kind then decides the type of the egg shot. The guard's text is "the pod's egg shot is spawned", in the form of the dragon's.
- C12: a hit does not change the state and does not fade the ball: the explosion removes it (`ExploderOptions::REMOVE_SOURCE`). It fades without a hit, below the arena.
- C16: the first update makes the egg shot collidable, not uncollidable.
- C18: the flame of the fire egg depends on the frame's parity alone, the other types' puffs on the trail's timer.
- C20: what ends the flight is the height below the arena, not the timer; the timer is the time in which the egg shot leaves its pod and hits nothing. It takes the egg off `eggs_in_flight`, not off `eggs_at_pod`.
- C21: a dragon that cannot be hurt (states other than 7 to 13) gets no message; then the egg is taken off `eggs_at_pod` here, not below 0.
- C23: the message hook answers 1 to `SKELETON_EXPLODED` (0xF), not 0 to all.
- C26: the first update also turns the platform upside down and scales it; the partner and the active bit only come before the brother's defeat.
- C28: the sound comes with the end of a move (states 2 and 4), not in state 1.
- The four removal hooks are empty in the original and stay as functions of the port, because the descriptors name them.
- Dropped because nobody reads them (O5): the scaled spin of the fireball and of the egg shot, the sum of position and velocity in `func_808048AC`, the fourth argument of `_fxegg_entrypoint_0` in `func_808049D4`.

## Decisions

- **\[D\] The egg shot's spawn** panics on `None` where the console would write through null (P1-11; `integration/deviations.md`). The guard is never hit.
- **Guards for what the original reads through null**: a part whose dragon is not there (`join_dragon`), a part without a partner (`partner`), an explosion without an exploder in the reply register (`fireball::dress_pieces`), an egg shot without a prop
  (`egg_shot::advance_frame`). Each says in its `# Panics` what the original does.
- **`defer_message`** is asked only for a pod that is drawn, as in the original; the bit is `activity.drawn_this_frame`, which the mapping's open question called the "loaded" bit.

## Adapter

- The world is the dragon's (`DragonCase` of `content_actors_bosses_dragon_brothers.rs`): the new adapter adds the services of the parts, reads and writes the local block of each kind, the egg shot's data block and the cube props. The dragon's adapter
  changed for that: its helpers are `pub(crate)`, the case is loaded by one function for both, its lists of scripts hold those of the parts too, and four services ask which part calls, because the dragon passes points in its frame and the parts the
  place itself.
- `content_actors_bosses_dragon_cases.rs` is a helper without a SPEC: the array of three actors and the stubs' answers, which stood in the dragon's oracle test; both tests use it.
- The scripts and points of the content are symbols and ROM words; so are the actor ids of the four descriptors.
- A message to an actor and the spawn go through the kinds of the case: their hooks are the stubs of `func_8010108C` and `func_80108C90`.
- Touching actors never have the marker kinds 0x26F and 0x270: for them `sueggmisc_entrypoint_0` reads the descriptor of the toucher, which the case does not have. `is_egg` has its own oracle test.
- The stubs that hand out an emitter give 0 as well, after which the flags are not set.

## Declarations added

- Content: the five modules in `dragon_brothers.rs`; the fields `arena_pod`, `fireball`, `egg_shot`, `platform` and `move_sound` of `DragonBrothersContent`; `part_kinds` in `boss_kinds` and `DragonPartsServices` in `BossesWorld` (`actors/bosses.rs`);
  the range in the doc comment of `Bosses::dragon_brothers` (`state.rs`).
- `port_tests/src/lib.rs`: the two modules and the `MODULES` row of `content_actors_bosses_dragon_parts`.
- `integration/`: `mapping.toml` (60 of 60, `ported`), `types.toml` (5 types; `FireballData` and `EggShot` are left out, because the mapping has other types of these names), `lib_rs.txt`, `deviations.md`. No row for B-10: the oracle found no function with a subnormal result.

## Tests and checks

- Oracle: 4 runs (`w7-o0001` to `w7-o0004`). `w7-o0001` is the dragon's test with its corrected table value, on its own: 31 functions, 0 mismatches. `w7-o0002` and `w7-o0003` stopped on mistakes of the new cases (a label of the original that is no
  symbol, the type of the cube prop's word, null pointers that the specification logs as a pointee). `w7-o0004` ran both tests: the parts 29 functions and the dragon 31, 3000 cases each, 0 traps, 0 mismatches. The cases that the first mutation round
  asked for came after it; the baselines of the mutation tickets and the gate ran them, again with 0 mismatches.
- Unit tests: 22 new ones (32 with the dragon's), in the module of each part and in `dragon_brothers::tests`. They cover what the oracle cannot see: the hooks of the four descriptors and their registration; the guards; and the changes of state, because the
  oracle's stub of the animation leaves the state as it is.
- Mutation, first round, in two parts (`w7-0001`, `w7-0003`; `w7-0002` did not build because of a mistake in the test and ran nothing): 479 generated mutants. Four survived: `p013` (the part already had its partner before its first update) and `p068`, `p108`,
  `p127` (no case met the height exactly at which a pod's speed changes). All four were gaps of the cases, closed in the oracle test. 12 build errors have compiling copies (`a000` to `a009`, `a011`, `a012`); `a010` is an added one. No mutant is
  claimed to be equivalent.
- Mutation, final round: the whole job, `w7-0004`, source hash `750feb1a45b0`: 480 mutants, 473 caught (237 of them carried over from `w7-0003` on the same sources, 13 run again as a check), 4 caught by a unit test (`p018`, `p030`: an
  open pod that is left cannot be hit any more; `a010`; `a011`), 3 timeouts (`p279`, `p281`, `p290`: a trail's timer that never gets past 0 is an endless loop), 0 build errors, 0 survivors.
- After `w7-0004` one thing changed: `cargo doc` rejected a redundant link in the module comment of `dragon_brothers.rs`; it is corrected and the comment wrapped anew (three lines, comments only). The source hash of the final tree is therefore
  `00819a07c02c`. The author released `w7-0004` for it on 2026-12-24 (differences in comment lines only); the repeat `w7-0005` was cancelled before it started.
- `table_values.py` over the tests, the adapters, the specification, this report and the fragments: only round numbers and literals of the C code.
- Lints: `cargo fmt --check` and clippy with `-D warnings` in both repositories, `cargo doc` with `-D warnings`, `check_mapping.py tree`, `gen_world_forwarding.py --check` and `rest_fns.py` (0 open) without findings.
- Gate: `gate_full.sh 7 --no-stamp`, see the final message.
