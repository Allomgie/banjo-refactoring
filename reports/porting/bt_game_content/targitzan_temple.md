# Findings report: `bt_game_content::interactables` Targitzan's temple doors (wave 5, unit `5a-1 targitzan_temple`)

Port of the seven TUs of the temple's door family: `overlays/ch/temple/internaldoor.c` (5 functions), `bossdoor.c` (3), `lobbydoor.c` (7), `brokendoorpiece.c` (4), `ch/stadiumdoors.c` (3), `ch/colldoors.c` (3) and
`ch/gate1doors.c` (7): **32 originals in the plan, 32 ported**, none dropped (the six descriptor getters become the kinds' `info` functions). Plan: `plans/5a/g1/targitzan_temple.md`. Per D-W5-31 (PS-0) the target module of `ch/gate1doors.c`
is `bt_game::interactables::jade_snake_grove_gate` (mapping edit already in the tree). Files (under `crates/bt-game-content/src/interactables/`): `targitzan_temple.rs` (the services trait `TempleDoorsServices`,
`TempleDoorsContent`, the kinds), `targitzan_temple/{internal_doors,statue_doors,broken_door_piece}.rs`, `kickball_stadium_doors.rs` (`RoundDoorsServices`, `RoundDoor`), `colosseum_doors.rs`,
`jade_snake_grove_gate.rs` (`JadeSnakeGroveGateServices`). Specifications (`verification/specs/bt_game_content/interactables/`): `internal_doors.toml` + `internal_doors_run.toml`, `statue_doors.toml` + `statue_doors_run.toml`,
`boss_lobby_door.toml` + `boss_lobby_door_run.toml`, `kickball_stadium_doors.toml`, `colosseum_doors.toml`, `jade_snake_grove_gate.toml`, `broken_door_piece.toml`. Adapters (`mips-runner/port_tests`):
`src/content_interactables_temple.rs` with `tests/content_interactables_temple.rs`; the broken piece runs in the breakables adapter (`content_interactables_breakables.rs`, `SPEC_BROKEN_DOOR_PIECE`). The doors are built with
the door library (`door/`, K0b and the door unit); the world they run on is the door unit's `DoorCase` (`content_interactables_door_world.rs`).

## Functions

| Overlay | Ported | Rust items |
|---|---|---|
| `chtempleinternaldoor` | 5 of 5 | `internal_door_info`, `internal_door_first_update`, `internal_door_update`, `internal_door_on_message`, `internal_door_set_model` (+ `internal_door_row`, the table row of a door) |
| `chtemplebossdoor` | 3 of 3 | `statue_door_info`, `statue_door_first_update`, `statue_door_on_message` |
| `chtemplelobbydoor` | 7 of 7 | `boss_lobby_door_info`, `boss_lobby_door_first_update`, `boss_lobby_door_on_remove`, `boss_lobby_door_update`, `boss_lobby_door_hint`, `boss_lobby_door_introduce`, `boss_lobby_door_on_message`, `end_handover` |
| `chtemplebrokendoorpiece` | 4 of 4 | `broken_piece_info`, `broken_piece_first_update` (empty), `broken_piece_burst`, `broken_piece_on_message` |
| `chstadiumdoors` | 3 of 3 | `stadium_door_info`, `stadium_door_first_update`, `stadium_door_update` |
| `chcolldoors` | 3 of 3 | `colosseum_door_info`, `colosseum_door_first_update`, `colosseum_door_update` |
| `chgate1doors` | 7 of 7 | `left_leaf_info`, `right_leaf_info`, `leaf_on_message`, `left_leaf_first_update`, `left_leaf_update`, `right_leaf_first_update`, `right_leaf_update` |

Oracle: 28 comparable entries in the temple adapter (the six getters are not entries: they hand out an address; `temple_kinds` in `bt_game` checks the kinds' overlay, offset, id and hooks, including that the broken piece 0x12A has no update hook), plus the broken piece's
entries in the breakables adapter. 0 traps, 0 mismatches in the last run of every test. `integration/mapping.toml`: the seven TUs (`internaldoor.c`, `bossdoor.c`, `lobbydoor.c`, `brokendoorpiece.c`, `stadiumdoors.c`, `colldoors.c`, `gate1doors.c`) -> `ported`, together with `ch/doormake.c` of the door unit (eight `[[tu]]` blocks).

## Shape

- **`TempleDoorsServices: DoorWorld + ManagerWorld`**, one narrow trait of **10** methods; `RoundDoorsServices` (1 method) is the stadium's and the colosseum's; `JadeSnakeGroveGateServices` (3 methods) is the gate's. `InteractablesWorld` gets the three traits and its blanket impl;
  `interactable_kinds` extends the table with the temple's kinds (`targitzan_temple_kinds`, and the stadium, colosseum and gate kinds).
- **Rules (19) and (19a), decided by the callee's bound.** Kept direct: the door library, the kit's animation calls, the camera's pod, the cutscene's delayed line, the progress flags, `markers::set_collidable`, the maths. One line per services method:

| Trait | Method | Original | Port item, bound | Why a service |
|---|---|---|---|---|
| `TempleDoorsServices` | `collected_count` | `func_800D035C` | `collectibles::registry::collected_count`, `CollectibleServices` | outside `ActorWorld` |
| | `set_model` | `func_80103140` | `model::set_model`, `ResourceWorld` | resources |
| | `starting_transformation` | `func_8009E958` | `LifecycleWorld::starting_transformation` | outside `ActorWorld` |
| | `send_interrupt` | `func_800F7B9C` | `state_machine::send_interrupt`, `PlayersState + StateTableWorld` | outside `ActorWorld` |
| | `mark_marker_for_deletion` | `func_800FFA88` | `Framework::mark_marker_for_deletion` | marker table of the framework |
| | `main_player` | `func_800F54E4` | `Roster::main` | outside `ActorWorld` |
| | `raise_first_person_on_arrival` | `func_800F49D4` with `_bsfirstp_entrypoint_18` | `Drone::set_on_arrival` with `first_person::raise_from_actor`, `FirstPersonStatesBounds` | outside `ActorWorld` (the hook is a function address) |
| | `defer_alternate_message` | `func_80108BD4` | `spawn::defer_alternate_message`, `DeferredWorld` | outside `ActorWorld` |
| | `start_dialog` | `_subaddiedialog_entrypoint_11` | `talk::start_dialog`, `DialogWorld` | the dialog system answers |
| | `approach` | `_subaddiedialog_entrypoint_7` | `talk::approach`, `ApproachWorld` | the dialog system answers |
| `RoundDoorsServices` | `unlock_frontend_entry` | `_gcfrontend_entrypoint_9` | `SessionWorld::unlock_frontend_entry` | outside `ActorWorld` |
| `JadeSnakeGroveGateServices` | `spawn_debris_column` | `func_80109748` | `effects::spawn_debris_column`, `EngineWorld + ParticleWorld + EffectTablesQuery` | outside `ActorWorld` |
| | `reset_activity_radius_everywhere` | `_subaddieDll_entrypoint_4(actor, 1)` | `kit::util::reset_activity_radius`, `ActorWorld` (a service so that the oracle runs the stub; the DLL call is a loader stub, rule 21: overlay `subaddieDll` named in the spec) | the spec stubs the DLL entry |
| | `nearest_actor_of` | `_subaddiefind_entrypoint_0` | `kit::find::nearest_to_point`, `Framework` | the partner lookup is a stub; the case hands out the partner |

  The gate's leaf message hook reaches the other leaf through `DeflectWorld::actor_of_marker` (`func_80106790`), which the case world stubs.
- **State.** The internal doors read their row from the table by the variant; the colosseum doors keep the typed local `ColosseumDoor`. The oracle clears the typed local before `finish()` and restores the raw bytes
  (an adapter detail: raw `actor_bytes` of a typed local panics). The boss lobby door's hint is a static of the original overlay (`D_808003E8_chtemplelobbydoor`): it lives in `TempleDoorsContent` and stays written (see [D] below).
- **`<Module>Data` types with their decomp symbols (for W2b, rule 18):** `TempleDoorsContent.internal_doors` = `D_80800208_chtempleinternaldoor` (13 rows of `InternalDoorRow`: model, distance), `TempleDoorsContent.boss_lobby_hint` = `D_808003E8_chtemplelobbydoor` (`ApproachDialog`), `BrokenPieceData` = the particle script and the sound script of
  `chtemplebrokendoorpiece` (`D_80800000` region), `StatueDoorParams` (the two placed statue doors: statues needed, shot) and `RoundDoor` (the flag a round is won by and the frontend entry; rows of `chstadiumdoors` and `chcolldoors`). `integration/types.toml` lists them (`origin = []`).
- **Regeneration stand-ins** (`tools/gen_world_forwarding.py`, `--check` passes): `crates/bt-game/src/world/forward/content_interactables.rs` has `not_ported!` stand-ins for `TempleDoorsServices` (10), `RoundDoorsServices` (1) and `JadeSnakeGroveGateServices` (3). No override or load rows.

## Differences from the plan, equivalence decisions

- **\[D\] Variants that are not placed panic (D-W5-17, DEVIATIONS rows 1 and 2).** The statue door's first update (`bossdoor.c`) switches on the placement variant (0x32, 0x33 for 10 and 20 statues); for another variant no case matches and the original compares the uninitialised local `required`. The colosseum
  door's first update (`colldoors.c`) has the same shape (three placed variants, 0x33 to 0x35, `flag_set` uninitialised). The port panics with a message that names the variant. Both are glitch candidates. **D-W5-17 stays OPEN**: the placement walk that would show which variants the ROM places was dropped (a repo test must not print ROM values;
  `crates/bt-assets/tests/placement_rom.rs` was deleted), so the door variants outside the placed ones stay unverified. The same open line names the glow ids of `fire_torch`, **0x2A7, 0x2A8, 0x2A9 and 0x2AC**: they panic in `fire_torch` (485) until the same placement walk checks them (ids only).
- **\[D\] The handover byte of the statue door** is the top byte of the door options (the original stores the talk's handover in the options' high byte).
- **\[D\] The boss lobby door's hint** is a static of the overlay: the first call writes its texts and they stay; `TempleDoorsContent.boss_lobby_hint` keeps that, the update writes only the first time.
- **\[D\] The broken door piece (0x12A) has no update hook**: the getter's descriptor has none, `temple_kinds` asserts it.
- **\[D\] The gate's leaves** are the author's names for the two kinds (Q-5a1-11): left leaf 0x128, right leaf 0x129; the module is `jade_snake_grove_gate` (D-W5-31).
- **\[E\] `b10`** (B-10, the console flushes subnormals): on the door unit's `make_yaw`, `make_pitch`, `make_rolling` entries (door report), and on every specification of this unit that has float draws.

## Narrowed domains \[A\]

Placement variants: the internal doors draw the thirteen rows (and a few beyond for the guard), the statue doors the two placed variants (and, for the panic test, others in unit tests only), the colosseum doors 0x33 to 0x35; the lobby door's talk state 0..4; the gate's leaves carry a partner marker in nine of ten cases.
The `first_update` and the rest of the doors with state are split into two specifications (`<name>.toml`, `<name>_run.toml`) so that the rest runs from a state the first update has produced.

## Coverage gaps

- Rule (20) pinned kit calls: none of the unit's kit calls is pinned; the calls the oracle cannot run are the services (stubbed, one stub per method, arguments compared). The services' ports have their own oracle tests in their modules (`dialog`, `first_person`, `effects`).
- **D-W5-17 open** (see above): the variants outside the placed ones; the panics are not run by the oracle (they are unit tests).
- The model of the doors' "pushes out" branch is as in the door report (D-W5-45).

## Declarations added

`integration/types.toml` (the types above), `integration/mapping.toml` (8 TUs: these 7 plus `doormake.c`, `ported`), `integration/lib_rs.txt` (`pub mod content_interactables_temple;`), `integration/deviations.md` (the two panic rows; table order Where, Bug, Reachability, Status). No deferred rows.
Edits outside the unit's files: `crates/bt-game-content/src/interactables.rs` (the `pub mod` lines, the three services traits in `InteractablesWorld` and its blanket impl, the kinds), `crates/bt-game-content/src/state.rs` (`targitzan_temple` content), `crates/bt-game/tests/temple_kinds.rs` (new test) and the regenerated `crates/bt-game/src/world/forward/content_interactables.rs`.
In the oracle crate: `port_tests/src/lib.rs` (the `pub mod` line and the registry rows), `content_interactables_door_world.rs` (`DoorCase::adopt`, stubs `func_80106790`, `func_800DA544`, `func_800C4140`), `content_interactables_breakables.rs` (`is_message` includes the broken piece's hook).

**`MODULES` entries for integration** (one per specification; already in the worker's `port_tests/src/lib.rs`, all with `candidate: content_interactables_temple::candidate` except the first): `content_interactables_temple` (`SPEC`, internal doors, first update), `content_interactables_temple_internal_doors_run`, `content_interactables_temple_statue_doors`, `..._statue_doors_run`,
`content_interactables_temple_boss_lobby_door`, `..._boss_lobby_door_run`, `content_interactables_temple_kickball_stadium_doors`, `content_interactables_temple_colosseum_doors`, `content_interactables_temple_jade_snake_grove_gate`; and, in the breakables adapter, `content_interactables_breakables_broken_door_piece` (`candidate: content_interactables_breakables::candidate`).

## Tests and checks

- Oracle: 27 runs by the worker for the two units (`w3-o0001` to `w3-o0027`; the temple's last run `w3-o0027` after the colosseum spec's equal-height draw, the breakables' `w3-o0026`); the first runs fixed the specifications (allow lists, the DLL overlays, the partner stubs of the gate, the handed-out actors) and the adapters. 0 mismatches in the last run.
- Unit tests (`bt_game_content`, `interactables::`): `the_two_placed_variants_ask_for_ten_and_twenty_statues`, `another_variant_is_a_panic`, `the_handover_is_the_top_byte_of_the_options` (statue doors), `the_rounds_are_the_three_placed_variants` (stadium and colosseum rounds); `bt_game`: `temple_kinds`.
- Mutation: `scripts/mutants.toml`, 290 mutants for the door and the temple together (ids `d-` door 74, `i-` internal doors 29, `s-` statue and lobby doors 82, `b-` broken piece 10, `k-` stadium doors 18, `c-` colosseum doors 19, `g-` gate 58; ids frozen after the first generation). Final rounds on one tree (**source hash of the result = source hash of the final tree: yes**, both tickets, `c538dc23c688`; zero build errors, zero not applied):
  `w3-0006` (`d-`, `b-`, `c-`, `k-`: 121 mutants): 119 caught, 2 caught by a unit test (`d-event-flag-mask`, `d-event-mask-const`: `an_event_keeps_fifteen_bits_of_its_shown_flag`), 0 survivors; `w3-0007` (`i-`, `s-`, `g-`: 169 mutants): 167 caught, 2 expected-equivalent (`i-slide-yaw`: the slide is at pitch 90 degrees, the horizontal part is `cos(90)` times the length = 0, so the yaw changes no coordinate; `i-no-move-time`: the build already stores `Door::DEFAULT_MOVE_TIME` = 0x200 ticks = 2 s = `MOVE_SECONDS`).
  Total 286 caught, 2 caught-unit, 2 equivalent, **0 survivors**. Earlier rounds: `w3-0001` (door, 74): 71 caught, 2 survivors (the two shown-flag mask mutants: closed with the helper `shown_flag_bits` and its unit test), 1 build error (`d-preset-loop`: rewritten in place, compiles, caught); `w3-0002` died without a result and `w3-0003` was cancelled while running (both resubmitted unchanged),
  `w3-0004` (114): 110 caught, 2 caught-unit, 2 survivors (`i-slide-yaw`, `i-no-move-time`, now expected-equivalent); `w3-0005`: 1 survivor (`c-height-test`: `y < open_height` against `<=` needs the door's height equal to the target; closed by `special = [0.0, 1.0]` on the `open_height` field of `colosseum_doors.toml`, so that equal values are drawn).
- Lints: `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`, `cargo doc -D warnings` in both repositories, `gen_world_forwarding.py --check`, `check_mapping.py tree` (0 problems), `rest_fns.py` 0 open, `types_classify.py` and `gen_tu_map.py` regenerated after PS-0.
- Gate: `gate_full.sh 3 --no-stamp`, see the final message.
