## Findings: bt_game_content::interactables::{pine_grove_door, grill_door, colosseum_portcullis, waterfall_grill, trash_can_lid, cauldron_keep_entry_door} (from overlays/ch/{platuegrill, mine/grilldoor, mine/grill2switches, lava/archgrill, lava/archgrill3switches, lava/archgrillswitch, waterfall/grill, waterfall/grillswitch, fantasy/trashcanbits, cauldronentrydoor}.c)

5a-1 of layer 5a: the 61 functions of ten TUs, six kinds built on the door library (`interactables/door`) and, for the switches, on the switch library (`SwitchWorld`, `bind_linked`, `on_message_linked`). `rest_fns.py` shows 0 open for the plan `5a/g1/arch_grill.md`.

| TU | Rust | Functions | Compared | Cases |
|---|---|---|---|---|
| `overlays/ch/platuegrill.c` | `pine_grove_door` | 6 | 4 | 1500 each |
| `overlays/ch/mine/grilldoor.c` | `grill_door` | 4 | 3 | 3000 each |
| `overlays/ch/mine/grill2switches.c` | `grill_door` (switches) | 8 | 4 | 800 each |
| `overlays/ch/lava/archgrill.c` | `colosseum_portcullis` | 5 | 3 | 3000 each |
| `overlays/ch/lava/archgrill3switches.c` | `colosseum_portcullis` (switches) | 11 | 6 | 800 each |
| `overlays/ch/lava/archgrillswitch.c` | `colosseum_portcullis` (inert switch) | 3 | 2 | 300 each |
| `overlays/ch/waterfall/grill.c` | `waterfall_grill` | 5 | 4 | 3000 each |
| `overlays/ch/waterfall/grillswitch.c` | `waterfall_grill` (switch) | 3 | 2 | 800 each |
| `overlays/ch/fantasy/trashcanbits.c` | `trash_can_lid` | 6 | 4 | 800 to 3000 |
| `overlays/ch/cauldronentrydoor.c` | `cauldron_keep_entry_door` | 10 | 8 | 3000 each |

40 entries are compared; the others are the descriptor getters (`*_entrypoint_N`: they hand out an address, `content_kind_registration` and the registration entries check the descriptors).

### The port

- One module per kind family, registered through `interactable_kinds`. Each descriptor sets only its own hooks (the other slots are the framework's standard ones, as in the other kinds of the content).
- Doors are built with the door library (`make_sliding`, `make_fading`, `set_move_time`, `set_open_delay`, `use_sound_preset`, `set_event`); the switches are linked switches of the switch library.
- Typed kind state: `SwitchPair` (the grill door's pair of switch bits), `WaterfallGrill` (home), `KeepEntryDoor` (shock cooldown), `Drawbridge` (frames waited, angle, speed), `SparkBox` (data block 1 of the keep door).
- ROM content in `Interactables`: `PortcullisData` (the stage table and two sounds) and `CauldronKeepEntryData` (hum, landing, lowering).
- **`TimerExpiry(9)`** is the waterfall grill's expiry (`WATERFALL_GRILL`, confirmed by the coordinator: 4b-2's table reserves it).
- `portcullis_on_message` and `waterfall_timer_expired` use the bound `<Kind>World = DoorWorld/Services + SwitchWorld` to call `SwitchServices::send_to_actor_id`; the pine door's services trait has `SwitchWorld` as a supertrait for its grill's `is_stopped` and `send_to_actor_id` (coordinator, rule 19a).
- The delayed call that ends the keep's landing shake, `stop_landing_shake(world, word)`, is the timed call itself (the word is the shake's number), so the oracle covers it.

### The services methods (one line each: port item and bound, why it is a service)

Rule 19a: a callee is a services method when the bound of its port item is wider than the kind's bound; the others are called directly.

| Module | Method | Original | Port item and bound |
|---|---|---|---|
| `pine_grove_door` (`PineGroveDoorServices`) | `scaled_model_height` | `func_80103EF4` | `metrics::scaled_model_height`; bound `ActorWorld + ModelWorld`. |
| `trash_can_lid` (`TrashCanLidServices`) | `main_player` | `func_800F54E4` | `PartyWorld::main_player`; bound `PartyWorld`. |
| `waterfall_grill` (`WaterfallGrillServices`) | `start_timer` | `func_800CE8D8` | `timers::start_timer`; bound `TimerState`. |
| `waterfall_grill` | `enable_timer` | `func_800CE88C` | `timers::enable_timer`; bound `TimerState`. |
| `waterfall_grill` | `set_timer_expiry` | `func_800CE928` | `timers::set_timer_expiry`; bound `TimerState`. |
| `waterfall_grill` | `timer_expiry` | `func_800CE95C` | `timers::timer_expiry`; bound `TimerState`. |
| `waterfall_grill` | `timer_running` | `func_800CEAA8` | `timers::timer_running`; bound `TimerState`. |
| `waterfall_grill` | `player_within_cylinder` | `func_8010CB0C` | `PlayerSense::player_within_cylinder`; bound `ActorWorld` read from the framework. |
| `cauldron_keep_entry_door` (`CauldronKeepEntryServices`) | `chance` | `func_800DC298` | `Rng::chance`, behind `EngineWorld::rng_mut`. |
| `cauldron_keep_entry_door` | `electric_arc` | `_chelectricfence_entrypoint_2` | `electric_sparks::electric_arc`; bound `ElectricSparkBounds`. |
| `cauldron_keep_entry_door` | `electric_zap` | `_chelectricfence_entrypoint_1` | `electric_sparks::electric_zap`; bound `ElectricSparkBounds`. |
| `cauldron_keep_entry_door` | `bounds` | `func_800EC75C` | `markers::bounds`; bound `ActorWorld + ModelWorld`. |
| `cauldron_keep_entry_door` | `fetch_data_block` | `func_80100094` | fetches the actor's data block; the typed block is then read from the actor (precedent: cannon, bill_drill, wall_crusher). |
| `cauldron_keep_entry_door` | `scaled_model_bounds` | `func_80104004` | `metrics::scaled_model_bounds`; bound `ResourceWorld`. |

No services method for `is_stopped`, `send_to_actor_id` (pine grill: `SwitchWorld`'s) or for the portcullis' and the waterfall's `send_to_actor_id`: the kind's bound includes `SwitchWorld`, so they are called there and the oracle's world logs the stub.

### The data types for W2b (`<Module>Data`, decomp symbols)

| Type | Symbols |
|---|---|
| `PortcullisData` (`Interactables::colosseum_portcullis`) | `D_80800610_chlavaarchgrill` (the twelve rows of the rules), `D_80800688_chlavaarchgrill` (slide loop), `D_80800698_chlavaarchgrill` (stop) |
| `CauldronKeepEntryData` (`Interactables::cauldron_keep_entry`) | `D_80800520_chcauldronentrydoor` (hum), `D_80800534_chcauldronentrydoor` (landing), `D_80800540_chcauldronentrydoor` (lowering) |

### Stand-ins changed by regeneration (`tools/gen_world_forwarding.py`)

`crates/bt-game/src/world/forward/content_interactables.rs`: the stand-ins of the new services traits (regenerated after each services change; `--check` green). No override rows and no load rows.

### Foreign files touched (local hunks)

- `crates/bt-game-content/src/state.rs`: the two `Interactables` fields `colosseum_portcullis: PortcullisData` and `cauldron_keep_entry: CauldronKeepEntryData` (accepted by the coordinator).
- `crates/bt-game-content/src/interactables.rs`: the `pub mod` lines, `use` lines, the bounds and the `kinds.extend` lines.
- `crates/bt-game-content/src/interactables/drawbridge_switches.rs` (accepted): its drawbridge messages now come from `cauldron_keep_entry_door::messages` (`use ... as bridge_messages`).
- `mips-runner/port_tests/src/lib.rs`: `pub mod content_interactables_arch_grill;` and the 14 extra `MODULES` entries below (accepted).
- `mips-runner/port_tests/src/content_interactables_door_world.rs` (door-world hunk, accepted): stubs for `start_track_if_free` (`func_800FC6B0`), `clear_progress_flag` (`func_800DA524`), `current_map` (`func_800EA05C`), `start_shake` (`func_800E15CC`), `stop_shake` (`func_800E1720`), `progress_counter`/`set_progress_counter`; the sound scripts of the unit; `kind_info` takes the activity radius from the descriptor (+0x18); new `DoorCase` members, all with the `arch_` prefix (coordinator's rule): `arch_lazy_block`, `arch_settle_block`, `arch_timed`, `arch_timed_logged`, `arch_data_block_1`, `arch_info_stub`, `arch_flush_timed`. The unit implements no trait a second time for `DoorCase`; its impls are for its own services traits.

### Extra specifications and `MODULES` entries

The adapter's `SPEC` is the pine grove spec. Further entries, already in `lib.rs`: `content_interactables_arch_grill_` + `grill_door`, `grill_door_run`, `grill_door_switches`, `colosseum_portcullis`, `colosseum_portcullis_switches`, `colosseum_portcullis_inert_switch`, `waterfall_grill`, `waterfall_grill_run`, `waterfall_grill_switch`, `trash_can_lid`, `trash_can_lid_run`, `trash_can_switch`, `cauldron_keep_entry_door`, `cauldron_keep_entry_door_run`.

The specs are generated by `scratch/gen_specs.py` + `specs_defs.py` of the worker (door specs take the committed link-grill prelude, switch specs the drawbridge-switch prelude; the door block's flag has no -1 because every kind of the unit builds its door with a flag).

### Coverage gaps (rule 20) and deviations

- **B-10 (subnormal):** the door builder's float-to-integer conversions trap in the port for a fraction just above the smallest normal float where the original returns; the switch library's timer step has the same flush. 20 functions carry a `b10` text in their spec and two rows in `integration/deviations_sec5.md` (door driven: pine/grill/waterfall/trash/keep first updates and hooks; switch on_messages). Latent: the door only sees the fractions 0 to 1 of its motion and angles of whole degrees.
- **Float-to-int traps:** the specs of the door-driven functions use `traps = "float_to_int"` (the keep door's `on_message` too).
- The waterfall's two branches of the expiry (mine / elsewhere) and the grill door's, portcullis' and lid's message branches are reached by the oracle (the lid's close branch needs the actor to accept messages: the test's tweak sets behaviour bit 28).
- Unreachable by the oracle and left as boundary cases: the lid's `distance² > 4e6` at exact equality (m0279).

### Verification

- Oracle: 15 tickets (w2-o0001 to w2-o0015; the first runs found the adapter and specification gaps: hooks' allow lists, the switch prelude, stubs of the door world, the keep door's real data block, the strike's marker word, `traps`); the last, w2-o0015, is green: 15 specifications, 40 compared entries, 0 mismatches.
- Mutation (`mut.sh`, frozen mutants of every ported body, generated 2026-12-22 by `scratch/gen_mutants.py`, 461 plus 5 appended after the pine grill and the landing shake changed): rounds on earlier trees: w2-0001 (80), w2-0002 (190), w2-0003 (191): 16 survivors, from which the oracle was extended (pine grill `is_stopped`/send, the lid's accepts-messages draw, `stop_landing_shake` as the timed call, the constant `WATERFALL_GRILL` in a unit test); chunks of the near-final tree: w2-0005 (155: 113 caught, 41 build errors, 1 survivor), w2-0006 (155: 132 caught, 1 caught by unit test, 17 build errors, 5 survivors). Final ticket w2-0008 (192 mutants: the last third plus the 42 of the lid, on the final tree): 173 caught, 13 build errors, 6 survived; source hash of the result = source hash of the final tree: yes. The lid's close branch (m0280, m0281) is caught since the specification's player range takes effect.
- Survivors judged equivalent or boundary: `grill_door_first_update` and `waterfall_grill_first_update` yaw 0.0 -> 1.0 (the slide goes along pitch 90, the yaw has no effect on the stored whole-number position), `set_move_time(2.0)` in the pine door and the lid (256 · 2.0 = 0x200 = the library's default), `drawbridge_update` `angle > 360` -> `>=` (clamps to 360 either way), `fetch_data_block` removed (the oracle's world hands the block out: not observable), `>` -> `>=` of the lid's closing distance (exact equality of a squared distance).
- Lints: `cargo fmt --check` and `clippy -D warnings` of both repos (own targets), `cargo doc -D warnings`, `lint_port.py`, `check_mapping.py tree`, `gen_world_forwarding.py --check`: green. Gate: see the final message.
