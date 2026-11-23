## Findings: bt_game_core::world::triggers, plan g1/triggers (step rest_triggers: core2/1EA78C0.c, core2/1EAEB40.c)

Ported: the 10 functions of the plan in `world/triggers.rs` (under K0-D's declarations, which are unchanged): `func_800CDFD0` (`touch_triggers`, with the private `trigger_holds`), `func_800CE1A8` (`in_diamond`), `func_800CE21C` (`Triggers::trigger_kind_of`), `func_800CE2DC` (`Triggers::init_kinds`), `func_800CE308` (`collect_trigger_kinds`), `func_800D5318` (`dispatch_trigger`), `func_800D5300` and `func_800D530C` (the variants `Nothing` of the two handler enums), `func_800D5424` and `func_800D542C` (`camera_path_of_selector`, `camera_path_node_id`). The two tables of 80 function pointers are the enums `EnterTriggerHandler` and `TouchTriggerHandler` with `of(selector)` and the two `match`es `run_enter_trigger`, `run_touch_trigger` (R-hook). `D_801259B0` is `core::f32::consts::SQRT_2`.

Specification `verification/specs/bt_game_core/world/triggers.toml` (one file: all entries run in the primary image; the overlay `gspropctrl` is a further overlay, `overlays` without `overlay`, so the overlay sweep does not run it), adapter `port_tests/src/world_triggers.rs`, oracle test `port_tests/tests/world_triggers.rs`. No helper module. Unit tests: 29 in `world/triggers.rs` (tables, diamond, area, the marker table, the set, the dispatch with a log world, the walk, the collection, the panics).

| Original | Rust | Cases | Traps | Mismatches | Traps and notes |
|---|---|---|---|---|---|
| `func_800CE1A8` | `in_diamond` | 5 x 6001 (radius 0, 1, 2, 100, 511), 6009 (any radius) | 2213 (any radius) | 0 | positions on and beside the four sides, one entry per radius; the conversion of the radius times the root of two stops out of range on both sides |
| `func_800CE21C` | `Triggers::trigger_kind_of` | 6009 | 0 | 0 | random table (see deviations); -1 for `None`; kinds beyond a halfword never match |
| `func_800CE2DC` | `Triggers::init_kinds` | 6000 | 0 | 0 | the original's buffer is static; the port resizes its one word (not seen by the oracle, unit test) |
| `func_800CE308` | `collect_trigger_kinds` | 6000 | 0 | 0 | the grid's cube array and `func_800BE5C4` run for real; nodes pass-on bit and trigger byte 0 to 31 |
| `func_800D5318` | `dispatch_trigger` | 4 x 6000 (enter, touch, map exit, other kinds) | 0 | 0 | stamp at frame - 1, frame, 0 and the wrap; every selector of both tables; the map exit's map compared in 16 bits (stub argument `u16`) |
| `func_800D5300`, `func_800D530C` | `*TriggerHandler::Nothing` | 6004 each | 0 | 0 | no call, no state |
| `func_800D5424`, `func_800D542C` | `camera_path_of_selector`, `camera_path_node_id` | 6008 each | 0 | 0 | wrapping |
| `func_800CDFD0` | `touch_triggers` | 6000 | 0 | 0 | marker kinds 0 to 3, table 0 to 4, small coordinates: the walk reaches the dispatch in many cases |

Oracle and gate runs: the oracle test was built 8 times (two build errors of the adapter, the missing `allow` of `func_800DAA8C`, the keyed `func_800BE5C4` the harness cannot take, then green); the whole-suite gate: see the final answer.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| F3 to F10, `TriggerDispatch` [fixed names, bounds from the stand-in] | The bounds are `TriggerState + ActorWorld + TriggerClock + TriggerGrid + TriggerCallees`, four query traits only this unit uses, in `triggers.rs`, each with a blanket `impl` over the service traits (`EngineWorld`; `GridWorld`; `TransitWorld + CameraWorld + CheatWorld + MinigameWorld + EnvironmentsWorld + PlayerWorld`) | a test world implements 17 methods instead of about 250; the game's world satisfies the bounds through its service traits, unchanged | the macros of the stub files define `frame_counter`, `find_cubes_with_nodes_around`, `grid_layout`, `nearby_node_cube`, `enter_camera_path`, `leave_camera_path` and `unreached_player_world` defines `interrupt_58_at`: the adapter could not override them |
| T3 `code_chamber_hit(hit: i32)` (stand-in `CodeChamber`) | `CheatWorld::code_chamber_hit(hit: MarkerId)`; the stand-in trait is not declared | the original's second argument is the marker (the chamber reads its position with `func_800EC398`); O2 | `overlays/ch/coderoombits.c` `chcoderoombits_entrypoint_1(s32 unused, s32 hit)` |
| plan 5, `EnvironmentsWorld` (stand-in in `manager.md`) | declared in `world/triggers.rs` (only this unit uses it) | the owner is wave 5; no other plan names it | grep of the plans |
| 5 "NodeKind::ENTER_TRIGGER, ... NodeLinks::is_diamond ... are added by the triggers' porter where the type lives" | the plan's extension traits `TriggerNodeKinds`, `TriggerNodeShape` in `triggers.rs`, as its compiled declarations have them; `props/node.rs` is not touched | the shared-file rule; the declarations of §5 are the plan's compiled form | – |
| §9 `D_8011AA10` as `rom` | `state` words (seven pairs of halfwords, random, marker kinds 0 to 4, trigger kinds 0 to 7) | the functions are generic over the table; the real rows are 7 of 1024 marker kinds, so a `rom` table would reach the walk rarely; ROM content stays out of the repository | `triggers.toml` |
| §9 "the list of cubes as the stub's object, nodes through the readers of `gs/propctrl`" | as planned for `func_800BDD24` (stub, a list of up to three cube objects, NULL-ended); the node pool, `func_800E9D68`, `func_800E9D90`, `func_800BE52C` (and, for the collection, `func_800BE5C4`) and `gspropctrl:*` run for real | – | – |

### Narrowed domains and glitch candidates

- A selector without a function panics: "triggers: an enter trigger's selector names no handler" (80 and above), "triggers: a touch trigger's selector names no handler" (78 and above). DEVIATIONS row in `integration/deviations.md`; glitch candidate; unit tests.
- A trigger kind of 32 or more (a node's byte in `collect_trigger_kinds`, the marker table's column in `touch_triggers`) panics: "triggers: a trigger kind of 32 or more lies beside the map's set of kinds"; glitch candidate; unit tests; the specification keeps the nodes' bytes at 0 to 31 and the set's bit count at 0 to 32.
- A marker table row above 255 panics: "triggers: the marker table names a trigger kind above 255" (`TriggerKind` is a byte; the game's rows are 0 to 6). Narrowed domain, unit test.
- The cubes' node count is at least the plain count in every case of the oracle (the cube grid keeps the plain nodes first): the port takes the plain nodes as the first `plain` elements of the range, the original walks `plain` nodes from the first element even past the range. \[A\] (unreachable invariant).
- The map exit's map is the node's id plus 0xA0 kept in 16 bits (`MapId`); the original passes the sum as an `int`. The stub's argument is declared `u16` in the specification, so the oracle compares the 16 bits (ids 0xFF60 and above are special values). The callee's behaviour on the part above 16 bits is 4d's.

### C lookups

None for the bodies. The assembly of the whole of `func_800CDFD0`, `func_800CE308`, `func_800D5318` and the small ones (`mips-linux-gnu-objdump` of the oracle build, plan unclear/confirm) was read once to confirm: the order of the stub calls (`func_800E9D68` first, then the plain count, then the nodes), the signed comparisons, the stamp's 32-bit compare (`addiu`, `beql`), the `lbu` of the node's byte +0x0B, the diamond bit as the sign bit of the byte +0x13. It showed nothing the plan lacks. The C of `chcoderoombits_entrypoint_1` was read for the type of `hit` (the marker): see the deviations.

### Changes to code on main and declarations added (D-4b-5)

- `PlayerWorld::interrupt_58_at(&mut self, position: &ShortVec3, marker: MarkerId)` (`func_80090038`, 4c's `interrupt_58_at`), in `actors/framework/world.rs`; stub macro `unreached_player_triggers` (port repo `test_stubs.rs`, runner `framework_stubs.rs`), added to `unreached_player_world` and after each `unreached_player_gates!` of the worlds that list the macros one by one; explicit bodies in four hand-written worlds of the runner.
- `MinigameWorld::pot_o_gold_lamp_touched(node, marker)` (`_chpotogoldgame_entrypoint_2`), same file; explicit bodies in the three worlds that implement it (population, auto_spawn, the spawn_respawn adapter).
- `CheatWorld::code_chamber_hit(hit: MarkerId)` (`_chcoderoombits_entrypoint_1`), `subsystems/cheats.rs`; added to `k0d_cheat_world_stubs` in both stub files and to the hand-written `CheatWorld` of the physics steps adapter.
- `EnvironmentsWorld::start_prison_dialog(node, marker)` (`_chprisonbits_entrypoint_5`), new trait in `world/triggers.rs`, with `TriggerGrid`, `TriggerClock`, `TriggerCallees`.
- The four warp methods and `use_map_exit` of `TransitWorld`, `enter_camera_path`/`leave_camera_path` of `CameraWorld` were on main and are reused.
- Nothing else on main changed. `Triggers::init_kinds` makes sure the set's one word exists (K0-D's default has none).

### Notes for reviewers

- `lib_rs.txt`: `pub mod world_triggers;` (an adapter with `SPEC` and `candidate`); no helper module.
- The oracle does not see: the resize in `init_kinds` (unit test), the order of the walk across cubes beyond the list's three entries, the 16-bit cut beyond the stub's `u16`. A node's `code_chamber_hit` and `interrupt_58_at` calls are logged with the case's one node (dispatch entries only); the walk's nodes keep these two selectors (8 and 43) out, the dispatch entries have them.
- Mutation check: 92 mutants in `scripts/mutants.toml`. First job w11-0001: 68 caught, 22 caught-unit, 2 survived (a table row of 255 and kind 32 for `note_kind`: gaps of the unit tests, closed). Of the caught-unit ones the area boundaries of `trigger_holds` were an oracle gap (marker and node coordinates too far apart): the walk's coordinates were narrowed (nodes -1 to 1, radii 1 to 3, marker -5 to 5), the nodes' trigger bytes and the table's trigger kinds to 0 to 3 (specials 7 and 31 stay), and the cases raised to 6000 per entry, because the walk reached the dispatch in about 1 case of 1000 before. `code_chamber_hit`'s and `interrupt_58_at`'s marker and the interrupt's position cannot differ in the adapter (one marker, which is marker 0; the stub logs the node's pointer): equivalent in the oracle, covered by the unit tests. The last job (survivors only, on the final tree) is in the final answer.
