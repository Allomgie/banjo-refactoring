# Findings report: `bt_game_content::collectibles::stop_n_swop` (wave 5, unit `5a-5/stop_n_swop`)

Port of the Stop 'n' Swop items: `overlays/ch/icekey.c` (overlay `chicekey`, 621, 2 functions), `overlays/ch/secreteggs.c` (`chsecreteggs`, 626, 5 functions) and `overlays/ch/bkcart.c` (`chbkcart`, 624,
4 functions). 11 of 11 functions ported, none deferred. Plan: `plans/5a/g5/stop_n_swop.md`. `rest_fns.py` on the plan: **0 open**. The Glowbos of the same brief are in `glowbo.md`.

Files (content crate, `crates/bt-game-content/src/collectibles/`): `stop_n_swop.rs` (with the services trait `StopNSwopServices` and the test world), `stop_n_swop/{ice_key,eggs,bk_cart}.rs` and `stop_n_swop/{ice_key,eggs,bk_cart}/tests.rs`; `collectibles.rs`, `state.rs` (`Collectibles.ice_key`, `.eggs`,
`.bk_cart`); `bt-game-core/.../messages.rs` (`Message::DONE_WITH_EGG` = 0x18, D-W5-26) and `kazooie/hatch.rs` (uses it). Specification: `verification/specs/bt_game_content/collectibles/stop_n_swop/{ice_key(2),eggs(10),bk_cart(11)}.toml`.
Adapters and tests (`mips-runner/port_tests`): `content_collectibles_stop_n_swop_{ice_key,eggs,bk_cart,world}.rs` and `tests/content_collectibles_stop_n_swop_{ice_key,eggs,bk_cart}.rs`.

## Functions

| Original | Rust item |
|---|---|
| `chicekey_entrypoint_0`, `func_80800000_chicekey` | `ice_key::ice_key_entry`, `ice_key::on_message` |
| `chsecreteggs_entrypoint_0` | `eggs::egg_entry` |
| `func_80800000_chsecreteggs` sparkle, `_808000C0` first update, `_80800118` update, `_80800328` message hook | `eggs::{sparkle, first_update, update, on_message}` |
| `chbkcart_entrypoint_0` | `bk_cart::bk_cart_entry` |
| `func_80800000_chbkcart` first update, `_80800130` update, `_808004DC` message hook (and its `AFTER_LOOP` branch) | `bk_cart::{first_update, update, on_message, drop_item}` |
| the egg colours by model | `eggs::EggColour::of_model` (port item) |

## Shape

Three kinds as `KindEntry`s over `StopNSwopServices: GlowboServices` (rule 19). The cart's local state is `BkCart` (speed, last route block as a float, top speed) over `impl KindState`; the cart's
variant (50 = ice key, 51 = blue egg, 52 = pink egg) is `behaviour.placement_value()`. The hatching egg is the presentation's bit 5. ROM content for W2b (`IceKeyData`, `EggsData`, `BkCartData`, in
`collectibles.ice_key`, `.eggs`, `.bk_cart`, no load rows written): the key's burst, the egg's sparkle script and the two idle windows, the cart's speed curve, step window, movement duration and dialog camera framing.
The ROM descriptor addresses are consts of the modules. The `Default` of each is a zero placeholder W2b overwrites.

## Services methods (rule 19a): one line each

All are methods of `StopNSwopServices` (`stop_n_swop.rs`; port item and bound in each doc comment); the glowbo and jinjo services are reused.

| Method (original) | Port item | Bound / why a service | New or same as an existing trait's |
|---|---|---|---|
| `new_emitter` (`func_800B53A4`) | `EmitterManager::add` | ParticleWorld | new |
| `set_emitter_asset` (`func_800BA3FC`) | `Emitter::set_asset` | ParticleWorld | new |
| `player_standing_on` (`_plsu_entrypoint_3`) | `PartyWorld::player_standing_on` | PartyWorld | new |
| `send_interrupt_from` (`func_800F7BC8`) | `requests::send_interrupt_from` | SendBounds | new |
| `push_from_point` (`func_800F7700`) | `requests::push_from_point` | SendBounds | new |
| `animation_stopped` (`func_80101DDC`) | `playback::is_stopped` | AnimationWorld | new |
| `standard_pre_draw` (`func_801015D0`) | `model_draw::standard_pre_draw` | DrawWorld | new |
| `set_part_selector` (`func_800DF744`) | `ModelSettings::set_part_selector` | ModelRenderWorld | same as `NestsServices` |
| `item_count` (`func_800D1A04`) | `Inventory::count` | reached through the collectibles' state, not `ActorWorld` | new |
| `turn_yaw_to_player_or_camera` (`func_8010CEAC`) | `player_sense::turn_yaw_to_player_or_camera` | ActorWorld + PlayerWorld + ViewWorld + EngineWorld | new |
| `set_bounce_yaw` (`_chbounce_entrypoint_3`) | `BounceSpawner::set_yaw` | PhysicsState | new |
| `start_bounce` (`_chbounce_entrypoint_5`) | `bounce::start_bounce` | BounceEnv | new |
| `spawn_bounce_as` (`_chbounce_entrypoint_7`) | `bounce::spawn_bounce_as` | BounceEnv | new |
| `set_shot_position` (`_gcdialogcamera_entrypoint_4`) | `camera::set_shot_position` | DialogCameraBounds | new |
| `set_shot_scaled` (`_gcdialogcamera_entrypoint_3`) | `camera::set_shot_scaled` | DialogCameraBounds | new |

## Direct calls whose originals are stubbed or need state the case lacks (D-W5-52, rule 20)

| Port item | Bound | State the original needs | Coverage gap |
|---|---|---|---|
| `send_to_actor_id(0x514, DONE_WITH_EGG, 1)` (end of the egg's hatch) | `ActorWorld` | the actors with id 0x514 and their message hooks | the adapter logs the call after the hatch flag 0x3E7; the unit test `the_hatch_tells_the_listener_of_the_hatch_and_only_it` pins the id, the message and the argument |

## Deviations from the plan and decisions

- **Egg draw hook** (`func_801018A4`) has no port item: the egg's `info.draw` is `None` (as the plan's note says); the draw reaches the pre-draw message only.
- **Cart variants**: a variant outside 50..52 has nothing to drop; the original throws what its last variable held, the port panics (unit-tested). The key row of the bounce kit is 20 (`KEY_ROW`), the egg row 18, the shot's remnant row 19.
- **Egg state past the animation table** (3 rows) panics in the pre-draw (the original reads past the table).
- **`Message::DONE_WITH_EGG`** (0x18): local hunk in `bt-game-core/.../messages.rs` and `kazooie/hatch.rs` (D-W5-26); note for 5c/5d: their `HATCH` becomes it.
- **Layout (coordinator's decision)**: `stop_n_swop` is not a mapped module itself, so the services trait (formerly `shared.rs`) lives in `stop_n_swop.rs` and the unit tests are split by kind into `ice_key/tests.rs`, `eggs/tests.rs` and `bk_cart/tests.rs`; the shared test world is `stop_n_swop::test_world` (cfg(test)). `check_mapping.py tree`: 0 problems.
- **Regeneration (`gen_world_forwarding.py`)**: clean (`--check`: 46 files, 0 changed).
- **Integration fragments** (`workers/w5/integration/`): `lib_rs.txt`, `mapping.toml` (TUs `icekey.c`, `secreteggs.c`, `bkcart.c`, `glowbo.c`). No `types.toml`, no `deferred.toml`, no override rows, no config edits.

## Glitch candidates and narrowed domains (coverage gaps)

- **Cart**: the oracle uses the variants 50..52 only; the player sense's `noticeable` (+0xE) and `present` (+0xC) are set explicitly.
- **Egg**: the hatching bit is drawn at random; the idle windows' terminators (-1.0) are ROM data.
- The ice key's touch order (burst, item, line, jingle, delete) is compared by the stub log.

## rest_fns

`python3 workers/rest_fns.py --repo .../w5/banjo-refactoring plans/5a/g5/stop_n_swop.md`: **0 open** (icekey.c 2, secreteggs.c 5, bkcart.c 4: all ported, 0 deferred).

## Tests and checks

- MODULES entries to add (`port_tests/src/lib.rs`, already in my tree): `content_collectibles_stop_n_swop_{ice_key,eggs,bk_cart}::SPEC`.
- Unit tests: 44 in the three `tests.rs` files (the glowbo tests' recording world, extended by `StopNSwopServices` in `stop_n_swop::test_world`).
- Oracle and mutants: see `glowbo.md`, section "Tests and checks" and "Mutants" (one run set for the whole brief).
