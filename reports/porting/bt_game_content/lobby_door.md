## Findings: bt_game_content::interactables::{lobby_door, ggm_lobby_door, lift_doors, battery_door, roof_doors, main_entrance, washer_door, weldar_door} (wave 5, unit 5a-1 lobby_door)

The doors of Grunty Industries and of Glitter Gulch Mine's lobby: the two Jiggy doors (`chfactorylobbydoor`, `chminelobbydoor`), the lift shafts' doors with their call switches, the battery doors, the roof's double door and cutscene door with their switches, the main entrance with its three switches, the door only the washing machine opens, and Weldar's door with the washing-machine switch. 16 kinds, 51 functions of 8 TUs.

| TU | Rust | Functions | Compared | Cases | Traps | Mismatches |
|---|---|---|---|---|---|---|
| `overlays/ch/factory/lobbydoor.c` | `interactables::lobby_door` | 5 | 5 entry lines | 15000 | 0 | 0 |
| `overlays/ch/mine/lobbydoor.c` | `interactables::ggm_lobby_door` | 5 | 5 entry lines | 15000 | 0 | 0 |
| `overlays/ch/factory/liftdoor.c` | `interactables::lift_doors` | 5 | 5 entry lines | 15000 | 0 | 0 |
| `overlays/ch/factory/battery.c` (the four door functions) | `interactables::battery_door` | 4 | 4 entry lines | 12000 | 0 | 0 |
| `overlays/ch/factory/roofbits.c` (the 11 door functions) | `interactables::roof_doors` | 11 | 11 entry lines | 33000 | 0 | 0 |
| `overlays/ch/factory/maindoor.c` | `interactables::main_entrance` | 10 | 10 entry lines | 30000 | 0 | 0 |
| `overlays/ch/factory/btwmdoor.c` | `interactables::washer_door` | 3 | 3 entry lines | 9000 | 0 | 0 |
| `overlays/ch/bosskogsdoor.c` | `interactables::weldar_door` | 8 | 8 entry lines | 24000 | 0 | 0 |

(51 entry lines in 16 specification files, 153000 cases in the last oracle run `w4-o0010`, 0 mismatches.)

### The port

- Files: `lobby_door.rs`, `ggm_lobby_door.rs`, `lift_doors.rs`, `battery_door.rs`, `roof_doors.rs`, `main_entrance.rs`, `washer_door.rs`, `weldar_door.rs` in `crates/bt-game-content/src/interactables/`; `interactables.rs` got the eight `pub mod`s, the world bundles in the union lists and the kind lists in `interactable_kinds`; `state.rs` got the data fields (`lobby_door`, `ggm_lobby_door`, `roof_doors`, `main_entrance`, `washer_door`, `weldar_door`) on `Interactables` (hunks outside the modules, as in earlier units).
- Kind pattern: `ActorInfo` hooks with `..ActorInfo::default()`, typed local state (`MainDoor`, `WasherDoor`, `WeldarDoor`, `WashingMachineSwitch`; the switches use the switch library's `Switch`, the doors the door library's block), 16 `KindEntry`s each with its real `KindDataRef` (`kind_data(OVERLAY, address)`, the pub consts `*_DATA`). The door library (`door::make_pitch`, `make_sliding`, `set_event`, ...) and the switch library (`switch::update`, `on_message`, ...) are the existing ports and run for real in the oracle.
- Hunks outside my modules: `battery.rs` got `pub fn floor_flag_of(map: MapId) -> Option<GameFlag>` (`floor_flag` calls it; `battery_door` uses it), and, at the coordinator's request, `BatteryServices::steer` takes the kit's last argument `anchor: Option<&Vec3>` (the battery passes `None`) and `BatteryServices::turn_after_step` takes `obstacle: &ShortVec3` (the route's `obstacle_position`) like beehive's trait and the kit's port items, so the forwarding unifies them (local hunk; the battery adapter `content_interactables_battery.rs` follows: it writes the steer's result into the route block in place and reads the block word for `turn_after_step`; the battery unit tests (38 of the interactables) pass and the oracle of battery on the final tree, w4-o0013, is green: 22 entry lines, 33000 cases, 0 mismatches; if this conflicts with 511 the hunk is these two signatures and their two call sites); the shared adapter `mips-runner/port_tests/src/content_interactables_door_world.rs` got four stubs for the services of the new traits (`play_sound_with_pitch_and_volume` stub `func_800C3FC0`, `play_sound_later` stub `func_800C9BB4`, `ManagerWorld::current_map` stub `func_800EA05C`, and the macro `door_cutscene_world_stubs!`: `start_cutscene` now logs the stub `_glcutDll_entrypoint_6(map, cutscene)`; `run_sound_script` falls back to `crate::content_interactables_lobby_door::script_symbol`).
- Shared `DoorCase`: the unit's own inherent helpers in its adapter carry the unit prefix (`lobby_model_height`, `lobby_model_set`, `lobby_dialog_started`, `lobby_cutscene_started`, `lobby_particles`), as the coordinator's integration rule asks; the unit added no field to `DoorCase`.
- After the rebase on 512/513: the adapter's own `impl SwitchServices for DoorCase` is removed; the one of `content_interactables_switch_sets.rs` serves both units (its two contact hooks `main_player_attack_on` and `main_player_touch_attack`, `unreachable!` before, now log the stubs `func_8008FCC8` and `func_8008FCF4`). Oracle w4-o0014 after the rebase: lobby_door (51 entries), battery (22), switch_sets (28), world_entry_doors (37), world_entry_kinds, door (33), temple (28), wasp_statue (5): all green, 0 mismatches. No Rust port file changed, so no new mutation round.
- Services (rule 19a). One line per method: the original callee, the port item and its bound, and whether the method is new or reused. All methods are **new** in this unit's traits (the same callees exist as methods of other units' traits; the traits are narrow and per kind, as in the earlier units). `SwitchServices`, `DoorWorld` and `ManagerWorld` are reused as they are.

#### `LobbyDoorServices: DoorWorld + ManagerWorld` (`lobby_door`, shared with `ggm_lobby_door`)

- `is_spawned`: `func_800D0A9C`: whether a collectible has spawned (`collectibles::registry::is_spawned`; bound `CollectibleServices`). **new.**
- `starting_transformation`: `func_8009E958`: the transformation the game starts the player in (`LifecycleWorld::starting_transformation`). **new.**
- `approach`: `_subaddiedialog_entrypoint_7`: the approach dialog of a kind with fixed texts (`talk::approach`; bound `ApproachWorld`). **new.**

#### `LiftDoorsServices: SwitchServices` (+ `LiftDoorsWorld`)

- `probe_floor_ahead`: `func_80105010`: casts a segment ahead of the actor to the floor and keeps what it hits (`floor::probe_floor_ahead`; bound `ActorWorld + SpatialWorld`). **new.**

#### `BatteryDoorServices: DoorWorld + ManagerWorld`

- `scaled_model_height`: `func_80103EF4`: the height of the actor's model, scaled (`scaled_model_height`; bound `ActorWorld + ModelWorld`). **new.**
- `set_model`: `func_80103140`: gives an actor a model and an animation asset (`model::set_model`; bound `ResourceWorld`). **new.**
- `start_dialog`: `_subaddiedialog_entrypoint_11`: starts a dialog with the camera looking at a point (`talk::start_dialog`; bound `DialogWorld`). **new.**
- `noticeable_player_within_circle`: `func_8010CA74`: whether a player the actor can notice is in a circle (`PlayerSense::noticeable_player_within_circle`; bound `PlayerWorld`). **new.**

#### `RoofDoorsServices: DoorWorld`

- `scaled_model_height`: `func_80103EF4` (`scaled_model_height`; bound `ActorWorld + ModelWorld`). **new.**

#### `RoofSwitchesServices: SwitchServices + ContentWorld` (+ `RoofSwitchesWorld`)

- `defer_message`: `func_80108B04`: queues a message to an actor after the actor loop (`spawn::defer_message`; bound `DeferredWorld`). **new.**
- `start_cutscene`: `_glcutDll_entrypoint_6`: starts a cutscene (`cutscene::director::start_cutscene`; bound `DirectorBounds`). **new.**

#### `MainDoorServices: DoorWorld + ManagerWorld`

- `scaled_model_height`: `func_80103EF4` (`scaled_model_height`; bound `ActorWorld + ModelWorld`). **new.**
- `replace_return_point`: `func_8009EC88`: replaces a return point (`Transit::replace_return_point`; bound `TransitState`). **new.**

#### `EntranceSwitchesServices: SwitchServices + ContentWorld` (+ `EntranceSwitchesWorld`)

- `set_model`: `func_80103140` (`model::set_model`; bound `ResourceWorld`). **new.**
- `start_cutscene`: `_glcutDll_entrypoint_6` (`cutscene::director::start_cutscene`; bound `DirectorBounds`). **new.**

#### `WasherDoorServices: DoorWorld`

- `scaled_model_height`: `func_80103EF4` (`scaled_model_height`; bound `ActorWorld + ModelWorld`). **new.**
- `player_in_territory`: `func_8010C500`: whether the main player is in the actor's territory (`player_in_territory`; bound `ActorWorld + SpatialWorld`). **new.**
- `main_player`: `func_800F54E4`: the main player's slot (`Roster::main`; bound `PartyWorld`). **new** (the same method as `SwitchServices`' in name and signature, but the trait does not extend `SwitchServices`).
- `start_dialog`: `_subaddiedialog_entrypoint_11` (`talk::start_dialog`; bound `DialogWorld`). **new.**

#### `WeldarDoorServices: DoorWorld`

- `scaled_model_height`: `func_80103EF4` (`scaled_model_height`; bound `ActorWorld + ModelWorld`). **new.**
- `create_from_script`: `func_800BBCB8`: runs a particle script at a position with a count (`ParticleWorld::create_from_script`). **new.**

#### `WashingMachineSwitchServices: SwitchServices + ContentWorld` (+ `WashingMachineSwitchWorld`)

- `play_one_shot`: `_subaddieaudioquick_entrypoint_2`: plays a one-shot sound of an actor (`kit::audio::play_one_shot`; bound `ActorWorld + SoundWorld`). **new.**
- `create_from_script`: `func_800BBCB8` (`ParticleWorld::create_from_script`). **new.**
- `animation_timer`: `func_80101F24`: the animation's time as a fraction (`animation::playback::timer`; bound `AnimationWorld`). **new.**
- `main_release_pod`: `_capod_entrypoint_14`: releases the main camera's pod (`main_release_pod`; bound `PodWorld`). **new.**
- `start_dialog`: `_subaddiedialog_entrypoint_11` (`talk::start_dialog`; bound `DialogWorld`). **new.**
- `start_cutscene`: `_glcutDll_entrypoint_6` (`cutscene::director::start_cutscene`; bound `DirectorBounds`). **new.**

### Rule 18: world forwarding

`python3 -B tools/gen_world_forwarding.py` was run after the last trait edit (`--check` clean). No override rows, no forward config edit, no load row. Changed by regeneration: `crates/bt-game/src/world/forward/content_interactables.rs` got the stand-ins (`not_ported!` methods) of the ten traits above (`LobbyDoorServices`, `LiftDoorsServices`, `BatteryDoorServices`, `RoofDoorsServices`, `RoofSwitchesServices`, `MainDoorServices`, `EntranceSwitchesServices`, `WasherDoorServices`, `WeldarDoorServices`, `WashingMachineSwitchServices`) and `crates/bt-game/src/world/forward/mod.rs` the bundle list (`LiftDoorsWorld`, `RoofSwitchesWorld`, `EntranceSwitchesWorld`, `WashingMachineSwitchWorld`). Two stand-ins were regenerated during the unit after a trait edit (`BatteryDoorServices::set_model` added; `WasherDoorServices::player_in_territory` added).

### For W2b (`<Module>Data` types with decomp symbols)

- `LobbyDoorData` (`lobby_door`): `D_808001A8_chfactorylobbydoor`, the approach dialog of the announcement (`ApproachDialog`). `GgmLobbyDoorData` (`ggm_lobby_door`): `D_80800238_chminelobbydoor`, the approach dialog of the hint. (`LobbyDoorParams` is code: the Jiggy, the sound preset and the opening text of each door.)
- `RoofDoorsData`: `D_80800A98_chfactoryroofbits`: where the double door's switch spawns the double door (`Vec3`).
- `MainEntranceData`: `D_808004C0_chfactorymaindoor` (the rising loop), `D_808004CC_chfactorymaindoor` (the sound when it has risen), both `SoundDesc`.
- `WasherDoorData`: `D_80800320_chfactorybtwmdoor` (moving loop), `D_8080032C_chfactorybtwmdoor` (finished), `D_80800338_chfactorybtwmdoor` (start), `SoundDesc`.
- `WeldarDoorData`: `D_808008B0_chbosskogsdoor` (dust and sparks, `ParticleScriptRef`), `D_808008E8` (rising loop), `D_808008F8` (risen), `D_80800904` (fourth stage ends), `D_8080090C` (stage loop), `D_80800988` (pull), `D_80800994` (touch), `D_808009A0` (burst sound), all `SoundDesc`, and `D_808009B0_chbosskogsdoor` (the burst, `ParticleScriptRef`).
- The battery doors, lift doors and roof doors' other tables are code constants of the modules (flags, maps, models).

### Integration notes

- `integration/lib_rs.txt`: `pub mod content_interactables_lobby_door;`. The adapter module is one file for all eight modules (shared `DoorCase`); the 16 specification files are the 16 `SPEC_*` constants (`specs!`), the MODULES entries of the specifications beyond the first two are directly in `port_tests/src/lib.rs` (`content_interactables_lobby_door_run`, `..._ggm_lobby_door`, `..._ggm_lobby_door_run`, `..._battery_door`, `..._battery_door_run`, `..._lift_doors`, `..._lift_doors_switch`, `..._main_entrance`, `..._main_entrance_switch`, `..._roof_doors`, `..._roof_doors_run`, `..._roof_doors_switch`, `..._washer_door`, `..._weldar_door`, `..._weldar_switch`). `content_kind_registration` stays green.
- `integration/mapping.toml`: eight `[[tu]]` blocks, all `ported` (the notes of `battery.c` and `roofbits.c` merge the earlier ports' functions: 22 + 4 and 10 + 11). `integration/types.toml`: `LobbyDoorParams`, `LobbyDoorData`, `GgmLobbyDoorData`, `RoofDoorsData`, `MainDoor`, `MainEntranceData`, `WasherDoor`, `WasherDoorData`, `WeldarDoor`, `WashingMachineSwitch`, `WeldarDoorData` (all `origin = []`; the local types with fields). `rest_fns.py` shows 0 open for all eight TUs.
- Test code: `port_tests/src/content_interactables_lobby_door.rs`, test `port_tests/tests/content_interactables_lobby_door.rs` (env `CONTENT_INTERACTABLES_LOBBY_DOOR_ONLY=<original names, comma separated>`), 16 specifications `verification/specs/bt_game_content/interactables/{lobby_door,lobby_door_run,ggm_lobby_door,ggm_lobby_door_run,lift_doors,lift_doors_switch,battery_door,battery_door_run,roof_doors,roof_doors_run,roof_doors_switch,main_entrance,main_entrance_switch,washer_door,weldar_door,weldar_switch}.toml` (generated by `scratch/gen_specs.py`, `defs_lobby.py`, `defs_rest.py`).
- The DLL entry points of the lobby doors are loader stubs (rule 21): the specifications compare the descriptor getters by the address they hand out.

### Deviations and equivalence decisions

- **\[D\] The own helpers are functions of the module** (`floor_done`, `floor_flag`, `look_at_player`, `touched`, `line_said`, `timer_at`, ...), compared through their callers with `callees = "tu"`.
- **\[D\] The states are an index into the animation table** (`MAIN_RISING`, `WASHER_OPENING`, `WELDAR_DOOR_FIRST_STAGE`, `SWITCH_PULLED`, ...), as in the original (`unk70_10` is the animation number).
- **\[O\] Switch flags are 16-bit** (`GameFlag(u16)`): the original keeps them in a word and its flag library truncates them; the specifications draw them from 0 to 65535.
- **\[O\] Battery doors on a map that is none of the four floors**: the original writes through a null handle; the port builds no door. The oracle keeps the first update on the four floors' maps (steer).
- **\[O\] The washer door's territory and form are asked again for the closing**, as the original does (`look_at_player` asks `player_in_territory` and the form twice).

### Verification

- Oracle: 12 tickets (w4-o0001 to w4-o0012). o0001 to o0006 went through the adapter's start-up problems (the overlays of the switch specifications missing, the switch flag word truncated, a missing stub for `_glcutDll_entrypoint_6`, the washer's `player_in_territory` made a service, `func_800D91B8` allowed, the flag range, the lift's `send_to_actor_id`); o0007 passed all 51 entry lines; o0008 after the first mutation round's spec changes (the tannoy announce reached, the first-move texts, the Jiggy assertion); o0009 failed (121 mismatches in `washing_machine_switch_update`: the dust call's second argument was typed `ptr`, now `f32[3]` like the door's spark); o0010 PASSED (51 entry lines, 153000 cases, 0 mismatches); o0011 after the leftover check and the stub weights, PASSED; o0012 on the final tree (the animation time fractions in `steer`), PASSED: 51 entry lines, 153000 cases, 0 mismatches. Oracle runs of the unit: 12 (plus w4-o0013 for battery).
- Mutation: 587 mutants generated (514 by `scratch/gen_mutants.py`, frozen as m0000 to m0513; 73 appended by `scratch/gen_mutants_append.py` and an inline script: m0514 to m0579 are compiling copies of the 66 build-error mutants (const lines: a changed literal; statement chains: the whole statement), m0580 to m0586 the copies of seven mutants whose text `cargo fmt` reformatted). 129 of them are not in the final round: the 66 build-error originals, 56 appended copies identical to an existing mutant (the const copy equals the generated literal mutant) and the 7 reformatted originals. **Final round w4-0008 (the final tree, after the battery signature hunk and the adapter's `lobby_` renames; source hash of the result = source hash of the final tree: yes, `88527757c4a7`): 458 mutants, 446 caught, 6 expected-equivalent, 6 survived (all coverage gaps below), 0 build-error, 0 not-applied.** Tickets: w4-0001 (baseline red: the unit build of `weldar_door` lacked `TransformationMask`, fixed), w4-0002 (m0000 to m0099: 75 caught, 12 survived, 13 build-error), w4-0003 (514: 412 caught, 36 survived, 66 build-error), w4-0004 (524 with the 66 build-error ids by my mistake: 440 caught, 5 expected-equivalent, 13 survived), w4-0005 (458: 445 caught, 6 expected-equivalent, 7 survived), w4-0006 (the same round before the battery hunk), w4-0007 (after the battery hunk), w4-0008 (the final one, identical result). Survivors were closed by oracle changes: the Jiggy assertion in `is_spawned`, the model assertion and the leftover check of the adapter's pre-asked calls (`world.asked`), the tannoy and first-move stubs, the territory/message/timer weights of the main door, washer door and weldar switch, `has_passed` drawn per call, the animation's time drawn from fractions (the stub's random float is almost never in the dust window).
  - m0004, m0047, m0084 (the slide yaw 0.0 as 1.0 for a slide of pitch 90 degrees): equivalent (`expect = "equivalent"`): the horizontal part of the direction is multiplied by the cosine of the pitch, zero, so every yaw gives the same motion.
  - m0446 (`<` as `<=` at the fourth stage's limit): equivalent: differs only when the spark's height after the step equals the limit exactly, which the sampled floats never produce.
  - m0483 (`>` as `>=` at the dust's start time): equivalent: differs only when the animation's time equals 0.4 exactly; the drawn fractions avoid it.
  - m0507 (`main_release_pod(false)` as `true`): equivalent: the original's `_capod_entrypoint_14` takes no argument, so the oracle cannot observe the port's flag.
  - m0044, m0065, m0066 (the lift's `send_to_actor_id`) and m0143, m0159, m0186 (the roof double door's spawn): **coverage gaps** (rule 20, below).
- Coverage gaps (rule 20):
  - The lift door's `send_to_actor_id` delivery (m0044, m0065, m0066: the id of the target, its argument, the call itself): the case holds one actor, no actor has the id 0x3B8, and the recursion the original would start is infinite; not covered.
  - The roof double door's spawn (`spawn_at_point(DOUBLE_DOOR, double_door_place, SPAWN_YAW)` in `double_door_switch_on_message`, m0143, m0159, m0186): the port's spawn needs the whole spawn machinery; the specification excludes the message and the id 0x3D; not covered.
  - The battery door's first update on a map that is none of the four floors (original null write); steered off.
  - The direct calls of the kit in the doors' builders (`door::make_pitch`, `make_sliding`, `set_event`, `use_sound_preset`, `set_move_time`, `set_open_delay`) run for real and are compared by the block they write; the library's own oracles cover their other branches.
- Process slips: two huge outputs (an allow-list grep and a full `mut.sh result` table: dumped into the context, cut afterwards, later always with `cut`; a third `grep` of a spec's allow list once more); one read-only `git log -1` typed by mistake (output discarded, noted in `NOTES.md`). No other git.
- Gate: see the coordinator's message (run after this report).
