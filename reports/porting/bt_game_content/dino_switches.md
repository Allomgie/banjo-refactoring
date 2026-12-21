## Findings: bt_game_content::interactables::dino_switches (wave 5, unit 5a-2 U3)

Terrydactyland's switches and the doors they open: 16 original functions in one TU, four kinds (switch 0x130, timed switch 0x433, hit switch 0x434, door 0x364) over one table of twelve rows.

| TU | Rust | Functions | Compared | Cases | Traps | Mismatches |
|---|---|---|---|---|---|---|
| `overlays/ch/dino/switches.c` | `interactables::dino_switches` | 16 (the four descriptor getters as `*_info`, compared by the address they hand out) | 16 entry lines | 24000 | 0 | 0 |

### The port

- Files: `crates/bt-game-content/src/interactables/dino_switches.rs`; `interactables.rs` got the `pub mod`, `DinoSwitchesWorld` in the union lists and `dino_switches_kinds()` in `interactable_kinds`; `state.rs` got the field `dino_switches: DinoSwitchesData` on `Interactables` (hunks outside the module).
- Kind pattern: `ActorInfo` hooks with `..ActorInfo::default()` (the descriptors' other slots hold the framework's functions), typed local state (`DinoSwitch`: the row and the switch library's `Switch`, embedded; `DinoRow`: the row), every `KindEntry` has a real `KindDataRef` (overlay 267 at 0xC30, 0xC78, 0xCC0, 0xD08, as the pub consts `*_DATA`).
- The switch and the timed switch are the switch library's (`switch::update`, `bind_flag`, `set_pressers`, `deactivate_when_pressed`, `on_message`); the door's update is the door library's `door::update`, its messages `door::on_message`.
- Services (rule 19a; narrow trait `DinoSwitchesServices: SwitchServices`, bundle `DinoSwitchesWorld` with a blanket impl; the kit's items that need only `ActorWorld` are direct calls: `target_instance`, `actor_by_instance`, `send_message`, `send_to_marker`, `send_to_actor_id`, `set_collidable`, `set_draw_layer`, `set_active`, `set_ignored_hit_sources`, the reply register):

#### `DinoSwitchesServices`

- `collected_state`: `func_800D0B68`: 1 if a collectible is collected, 0 if not, -1 if it has no flag (`collectibles::registry::collected_state`; bound `CollectibleServices`).
- `current_map`: `func_800EA05C`: the map the world is in (`WorldManager::current_map`; bound `ManagerWorld`).
- `start_timer`, `enable_timer`, `set_timer_expiry`, `timer_expiry`, `timer_running`: `func_800CE8D8`, `func_800CE88C`, `func_800CE928`, `func_800CE95C`, `func_800CEAA8` (`timers::*`; bound `TimerState`, the session's timers).
- `start_cutscene`, `end_cutscene`, `cutscene_runs`: `_glcutDll_entrypoint_6`, `_17`, `_19` (`cutscene::director::*`; bound `DirectorBounds`).
- `set_model`, `set_model_keeping_animation`: `func_80103140`, `func_801032B0` (`framework::model::*`; bound `ResourceWorld`).
- `make_sliding`, `set_move_time`, `use_sound_preset`, `door_on_message`: `_chdoormake_entrypoint_3`, `_5`, `_8`, `_chdoor_entrypoint_1` (`door::*`; bound `DoorWorld`, the door library's wide bound).
- `set_event`, `set_event_flag`, `set_event_cutscene`: `_chdoormake_entrypoint_9`, `_10`, `_12` (`door::set_event*`, 5a-1; bound `DoorWorld`). **These three are not on main yet** (they are in the door rest, W4_P03's 5a-1): the methods have the plan's signatures (door.md F13 to F16), so the integration only has to implement them in the forwarding to the door rest.
- The switch library's own services (`SwitchServices`: the progress flags, `play_animation`, `has_passed`, `set_animation_timer`, `play_sound_list`, `has_transformation_in`, the players) are used as they are.

### Rule 18: world forwarding

`python3 tools/gen_world_forwarding.py` was run after the last body edit (`--check` clean). No override rows, no forward config edit, no load row. Changed by regeneration: 2 files of 46, among them the stand-in of `DinoSwitchesServices` in `crates/bt-game/src/world/forward/content_interactables.rs`.

### For W2b (`<Module>Data` types with decomp symbols)

- `DinoSwitchesData`: `D_80800B20_chdinoswitches`: 12 rows of 20 bytes (`DinoSwitchRow`: variant u16, flag u16, pressers u32, switch model u16, door shot i16 (-1 none), door model u16, door options u16, map u16, door flag u16 (0xFFFF none)); the rows lie as separate symbols in the C (`D_80800B28`, `B2C`, `B34`, ... `B70`) over the one table. The descriptors `D_80800C30`, `C78`, `CC0`, `D08_chdinoswitches` (overlay 267).
- The animation tables the switch answers with (`D_8011A270`, `D_8011A248`) are the core's; the port names them `AnimationTableRef(0xA270)` and `(0xA248)` (the address's low halfword, until the loader numbers them: wave 6).
- The timed switch's expiry is `TimerExpiry(2)` (`DINO_SWITCHES`); the arm in `bt_game`'s `run_timer_expiry` that calls `timer_expired` is wave 6.

### Integration notes

- `integration/lib_rs.txt`: `pub mod content_interactables_dino_switches;`. One `SPEC` constant in the adapter; the registry entry is `content_interactables_dino_switches::SPEC`.
- `integration/mapping.toml`: one `[[tu]]` block, `ported` (16 of 16 aliased; `rest_fns.py` shows 0 open). `integration/types.toml`: `DinoSwitchRow` (origin `src/overlays/ch/dino/switches.c:E20`), `DinoSwitchesData`, `DinoSwitch`, `DinoRow`. No mapping status was changed in the repository.
- Standard-slots note: the kinds use the update, first update and message slots only (the door's update is the door library's); the other slots are the framework's.
- Test code: `port_tests/src/content_interactables_dino_switches.rs`, test `port_tests/tests/content_interactables_dino_switches.rs`, spec `verification/specs/bt_game_content/interactables/dino_switches.toml` (generated by `scratch/gen_spec.py`).

### Deviations and equivalence decisions

- **\[D\] The lookup takes the actor** (`find_row(world, actor)`); the original's unrolled compare of rows 1 to 3 and its four rows a turn are one loop over rows 1 to 11.
- **\[D\] The door's flag as `Option`** (0xFFFF none): only row 4 sets it, and its ROM value is 0x676; no row of the ROM has 0xFFFF, so that branch is not reached by the oracle (rule 20 gap).
- **\[D\] `set_switch_model` takes the row** (the original reads word 0 of whichever kind's block; the callers pass it).
- **\[O\] A partner is required where the original reads through NULL**: the timed switch's press and the expiry's pair in the map of the cutscene panic where the original reads address 0x74; the oracle keeps the cases off these glitch paths (a partner is always set for the timed switch, the pair exists whenever the map is the cutscene's).
- The hook of the timer is a function address in the original (`_chdinoswitches_entrypoint_4`'s syscall stub 0x80085FB0); the port stores its own `TimerExpiry` id.

### Verification

- Oracle: 7 runs (w4-o0001 to w4-o0007; o0007 on the final tree, PASSED, 16 of 16 entries, 24000 cases, 0 mismatches). o0001: getters compared against the wrong base (the overlay is relocated), TU-internal callees (`func_80800108` and friends) missing from `allow`, the collision-bit chain `func_8010A5B0`; o0002/o0003: the cases' random transformation word (the library stores a byte) and library players not steered like the switch tests (`steer_library`); o0004: a marker token that is no marker; o0005: PASSED (24000 cases, 0 mismatches); o0006: PASSED after the marker's packed word was made random (the survivor of the first mutation round, `set_collidable`).
- Mutation: 250 mutants (generated by `scratch/gen_mut.py`, frozen; m216 to m249 appended by `scratch/gen_mut_append.py`: compiling copies of the 14 build-error mutants and targeted ones). Tickets: w4-0001 (110 mutants, 95 caught, 14 build-error, 1 survived), w4-0002 (106: 95, 10 build-error, 1), w4-0003 (35: 34, 1), and the **final round** w4-0010 (m000 to m124: 110 caught, 14 build-error whose compiling copies are m216 to m250) and w4-0011 (m125 to m250: 115 caught, 10 build-error, 1 survived), both with source hash of the result = source hash of the final tree: yes. (w4-0006 to w4-0008 died or were cancelled by a Claude Code restart and the pause; no result.)
  - m062 (`1..ROW_COUNT` as `0..ROW_COUNT` in `find_row`): equivalent (`expect = "equivalent"`), row 0 is the fallback and returns 0 either way.
  - m234 (the door kind's `update` slot set to `None`, copy of m046): **coverage gap** (rule 20): the oracle calls the functions directly, not through the `ActorInfo` slots, and the registration guard test checks ids only; a hook-wiring test would need a full test world. The other kinds' hooks are the same pattern.
  - The remaining build-error mutants have compiling copies (m216 to m250) that were caught.
- Coverage gaps (rule 20) beyond that: no ROM row has door flag 0xFFFF, so the `None` path of the door's flag is not reached; unreachable methods of `SwitchServices` are covered by the switch library's own oracle.
- Process slips: none involving git; a Claude Code restart killed tickets w4-0006 to w4-0008 (resubmitted).
- Gate: see the coordinator's message (run after this report).
