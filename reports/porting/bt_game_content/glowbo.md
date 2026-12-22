# Findings report: `bt_game_content::collectibles::glowbo` (wave 5, unit `5a-5/glowbo`)

Port of the Glowbos: `overlays/ch/glowbo.c` (overlay `chglowbo`, 414, 18 functions: the walking Glowbo, the paid kinds (Mumbo's and Humba's), the reward Glowbo and the
spawn hooks). 18 of 18 functions ported, none deferred. Plan: `plans/5a/g5/glowbo.md`. `rest_fns.py` on the plan: **0 open**. The Stop 'n' Swop items of the same brief are in `stop_n_swop.md`.

Files (content crate, `crates/bt-game-content/src/collectibles/`): `glowbo.rs`, `glowbo/{shared,tests}.rs`; `collectibles.rs` (module, bound, the kinds), `state.rs`
(`Collectibles.glowbo`), `pickups/tests.rs` (registry test: 50 kinds). Specification (`verification/specs/bt_game_content/collectibles/`): `glowbo.toml` (29 entries).
Adapters and tests (`mips-runner/port_tests`): `content_collectibles_glowbo.rs`, `content_collectibles_glowbo_world.rs` (`impl GlowboServices for KindsWorld`) and
`tests/content_collectibles_glowbo.rs`; `content_collectibles_kinds_world.rs` extended (`GlowboAdapter`).

## Functions

| Original | Rust item |
|---|---|
| `chglowbo_entrypoint_0` .. `_3` (the four kinds) | `glowbo::{glowbo,paid_glowbo,paid_mega_glowbo,reward_glowbo}_entry` |
| `chglowbo_entrypoint_4` spawn at the point, `_5` spawn at the player (deferred), `_6` queue (`queue_glowbo_reward`) | `spawn_reward_at_point`, `spawn_reward_at_player`, `queue_reward` |
| `func_80800000` pulse | `pulse` |
| `func_8080013C` first update, `_808002F4` update, `_80800880` message hook | `first_update`, `update` (with the private states `walk` and `circle`), `on_message` |
| `func_80800A48` paid first update, `_80800B10` paid update | `paid_first_update`, `paid_update` |
| `func_80801258` arc speed | `arc_speed` |
| `func_80800E28` reward first update, `_80800F64` reward update, `_80801118` reward draw, `_8080115C` reward message | `reward_first_update`, `reward_update`, `reward_draw`, `reward_on_message` |
| the host's writes of a paid Glowbo (Mumbo, Humba) | `release_to_host` (port item, no original) |

## Shape

Four kinds as `KindEntry`s over `GlowboServices: RouteServices: JinjoServices` (rule 19). Typed state: `Glowbo` (the actor's data block 0: number, light, pulse, cooldown, section), `GlowboMotion`
(the inline +0x18 block: target, speed, velocity, gravity; handed to the move steps as a `Motion`) and `RouteBlock` (the steering result, data block 1). ROM content for W2b (`GlowboData`,
`collectibles.glowbo`, no load rows written): the speed curve, the sounds, the light colour, the 18 speeds of the numbers, the movement duration, the burst script and the reward point. The ROM
descriptors are consts of `glowbo.rs`. `GlowboData::default` is a zero placeholder that W2b overwrites.

## Services methods (rule 19a): one line each

All are methods of `RouteServices` or `GlowboServices` (`glowbo/shared.rs`; port item and bound in each doc comment). A service is each original callee the oracle replaces by a stub (R-reach).

| Method (original) | Port item | Bound / why a service | New or same as an existing trait's |
|---|---|---|---|
| `acquire_route` (`_subaddierouteDll_entrypoint_1`) | `kit::route::acquire_route` | ActorWorld + SpatialWorld | same as `BeehiveServices`, `BatteryServices` |
| `is_turn_frame` (`_subaddierouteDll_entrypoint_4`) | `kit::route::is_turn_frame` | ActorWorld + EngineWorld | same as `BeehiveServices`, `BatteryServices` |
| `turn_after_step` (`_subaddierouteDll_entrypoint_5`) | `kit::route::turn_after_step` | ActorWorld + EngineWorld | same as `BeehiveServices` (the battery's takes `&SteerResult` for the obstacle) |
| `turn_randomly_unless_blocked` (`_subaddierouteDll_entrypoint_6`) | `kit::route::turn_randomly_unless_blocked` | ActorWorld + EngineWorld | same as `BatteryServices` |
| `steer` (`_subaddierouteDll_entrypoint_7`) | `kit::route::steer` | SteerWorld | same as `BeehiveServices` (the battery's lacks the `anchor` argument) |
| `assign_territory_here` (`_subaddieDll_entrypoint_1`) | `kit::util::assign_territory_here` | ActorWorld + SpatialWorld | same as `BatteryServices`, `CannonServices` |
| `section_of` (`_subaddiesect_entrypoint_1`) | `kit::section::section_of` | ActorWorld + SpatialWorld | same as `NestsServices`, `BeehiveServices`, the move pads and warp pad |
| `follow_section` (`_subaddiesect_entrypoint_0`) | `kit::section::follow_section` | ResourceWorld + SpatialWorld | same as `BeehiveServices` |
| `main_player_present` (`func_80090128`) | `main_player_present` | PlayersState | new |
| `player_in_territory` (`func_8010C500`) | `player_sense::player_in_territory` | ActorWorld + SpatialWorld | same as `BatteryServices`, `BeehiveServices`, bubble elevator, cannon |
| `yaw_to_player_of` (`func_8010CD50`) | `player_sense::yaw_to_player_of` | ActorWorld + PlayerWorld | same as `BatteryServices` |
| `move_actor` (`func_8010B990`) | `steps::move_actor` | StepsEnv | new |
| `move_actor_scaled` (`func_8010C3A8`) | `steps::move_actor_scaled` | StepsEnv | same as `BeehiveServices`, `BatteryServices` |
| `set_duration_by_speed` (`func_801026CC`) | `playback::set_duration_by_speed` | AnimationWorld + CheatWorld | same as `BeehiveServices` |
| `play_positional_sound_later` (`func_800C9C70`) | `cutscene::play_positional_sound_later` | EngineWorld + SoundWorld | new |
| `set_env_colour` (`func_800DF5D8`) | `ModelSettings::set_env_color` | ModelRenderWorld | new |
| `push_deferred` (`_chbaddiesetup_entrypoint_0`) | `DeferredCalls::push` | DeferredWorld | new |

Signatures are exactly the kit port items' (names, argument types, `anchor: Option<&Vec3>` of `steer`, `&ShortVec3` of `turn_after_step`), so the World forwarding can unify the traits of the beehives and the battery with `RouteServices`; "same" is checked against the traits in the other workers' trees at the time of writing. The route services `acquire_route`, `turn_after_step` and `steer` return nothing or a flag the original's callee also leaves void; the adapter's stubs answer the flag the spec fixes. The rest is reused from `JinjoServices`.

## Direct calls whose originals are stubbed or need state the case lacks (D-W5-52, rule 20)

None in `glowbo`: every direct call of the kit runs its original in the oracle's world, or is a service above. The one gap of the unit is `send_to_actor_id` in the egg's hatch (`stop_n_swop.md`).

## Deviations from the plan and decisions

- **`arc_speed` is bounded** (`func_80801258_chglowbo`): the original's loop hangs for a gravity that is not below zero or a frame time of zero; the port stops after `MAX_ARC_STEPS` (100 000) with a panic. The oracle domain keeps the gravity negative; the unit test `an_arc_of_exactly_the_bound_still_ends_and_one_step_more_is_refused` pins the bound exactly.
- **The speed table is read by the number**: a number of 18 or more reads past the 18 speeds in the original; the port panics (unit-tested).
- **The route services** (`acquire_route`, `turn_after_step`, `steer`) return false/nothing because the original callees are void or their result is unused; the port keeps them as calls so the order is compared.
- **Stand-ins** `HealServices::queue_glowbo_reward` and `StatueServices::glowbo_appears` stay `not_ported!` in the forwarding (W2b wires them to `queue_reward` and the entry's services).
- **Regeneration (`gen_world_forwarding.py`)**: clean (`--check`: 46 files, 0 changed).
- **Integration fragments** (`workers/w5/integration/`): `lib_rs.txt` (the six `pub mod` lines for glowbo and the stop_n_swop family), `mapping.toml` (the four TUs). No `types.toml`, no `deferred.toml`, no override rows, no config edits.

## Glitch candidates and narrowed domains (coverage gaps)

- **Light range**: the oracle draws the glow block's `light` within 1..20 so the pulse always has a light (the no-light branch is unit-tested).
- **Player sense**: the oracle sets `present` (+0xC) and `noticeable` (+0xE) of the sense; `func_8010CB84` reads +0xC.
- **Float equality**: boundaries at exact float values (the pulse's 0.6, the walk's squared distance, the reward's landing at equal height) are pinned by unit tests where the arithmetic is exact.

## rest_fns

`python3 workers/rest_fns.py --repo .../w5/banjo-refactoring plans/5a/g5/glowbo.md`: **0 open** (glowbo.c 18 ported, 0 deferred).

## Tests and checks

- MODULES entries to add (`port_tests/src/lib.rs`, already in my tree): `content_collectibles_glowbo::SPEC` (the world module has none).
- Unit tests: 71 in `glowbo/tests.rs` (a recording world over the full stack) plus the registry test of `pickups/tests.rs`.
- Oracle (both reports): 25 runs in all for the unit (w5-o0001 to w5-o0025). The final tree (after the coordinator's layout change): glowbo w5-o0022 (29 entries, 0 mismatches), ice_key w5-o0023 (2), eggs w5-o0024 (10), bk_cart w5-o0025 (11), all 0 mismatches; no `ORACLE STORE ALARM`. Failures on the way: spec fields (`cases` on entries, `per_call` of 1), allow-list names (underscore rules for stubs of loaded and unloaded overlays), the label inside a function (`func_800136E4`, use holder `func_800136D0`), the by-value struct arguments of `func_801026CC`, the player-sense fields (+0xC/+0xE), the light range, the math helpers and `func_8010CB84`/`func_800F0064` in `allow`.
- Mutants: see the section below.

## Mutants (final section, for both reports)

485 ids from `scratch/gen_mutants.py` -> `scripts/mutants.toml` (g0000..g0484: operators, comparisons, booleans, constants, indexes and removed statements on every line of the ported bodies of `glowbo.rs` and `stop_n_swop/{ice_key,eggs,bk_cart}.rs`, run against the oracle test of each original and the unit tests of the module), plus 17 compiling copies of the 17 build-error mutants appended (g0485..g0501; g0487, g0488, g0496, g0497 re-valued after a duplicate check). Ten mutants (g0034, g0035, g0221, g0223, g0314, g0379, g0383, g0384, g0394, g0402) had their `old` text re-pointed at the multi-line form `cargo fmt` gave their statements; the mutation is the same.
Rounds: w5-0001 (g0000..g0159: 139 caught, 14 survived, 7 build-error); w5-0003 (all 485: 431 caught, 15 caught-unit, 22 survived, 17 build-error), after which the unit tests were extended (pulse with a distinct colour table, the update, walk, circle, paid and reward states, the motion words handed to and taken from the steps, the placeholder contents, the exact arc bound, the cart's first update, update and messages, the eggs' first update and update, the hatch's message to actor 0x514). **Final round on the final tree** (w5-0005, all 502 ids, source hash `d97dc0a32715`, run after the move of the services trait into `stop_n_swop.rs` and the split of the stop_n_swop tests; g0278 and g0279 now point at `stop_n_swop.rs`; "source hash of the result = source hash of the final tree: yes"): 440 caught, 44 caught-unit, 17 build-error (g0000, g0001, g0003, g0005, g0020, g0091, g0104, g0243, g0245, g0340, g0357, g0359, g0364, g0371, g0375, g0461, g0462; copied by g0485..g0501, all caught), **1 survived**.

The survivor is not equivalent in the ROM, but the unit tests cannot tell it apart:
- **g0203** `reward_update`, state 8, `target.y < position.y` to `<=`: at exactly equal heights with a vertical speed of 0 the original skips the move; the mutant moves along the yaw by the speed and then lands at once, which resets the vertical speed and the height. Only the horizontal move differs, and the unit tests install the zero sine table all kinds' tests share, so the direction is zero. The oracle does not draw exactly equal float heights.

The 44 caught-unit mutants are thresholds and exact boundaries that random inputs do not hit: the pulse's 0.6/1.0 bounds, the walk's squared-distance bound and the player-near sphere, the circle's yaw step, the paid arc's boundaries, the arc bound, the cart's flee bound (squared distance 1 000 000), the introduction radius 0x258, the cart's variant flags and the eggs' idle windows and listener. Each is pinned by a named unit test.
Checks on the final tree: `cargo fmt --check` (both repos), clippy `-D warnings` (`bt_game_content --lib --tests`, `bt_game`/`bt_game_core --lib --tests`, `port_tests --lib`), `cargo doc` with `-D warnings` (both repos), `types_classify --check`, `lint_port.py` (0 findings), `gen_world_forwarding.py` and `--check`: clean. `check_mapping.py tree`: 0 problems. Gate: see the final message.
