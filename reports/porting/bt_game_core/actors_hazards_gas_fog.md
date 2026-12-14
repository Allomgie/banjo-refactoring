## Findings: bt_game_core::actors::hazards::gas_fog (from overlays/ch/fog.c; wave 4d, unit l9/gas_fog)

Specifications `verification/specs/bt_game_core/actors/hazards_gas_fog.toml` (five entry lines, 1,000 cases each) and `hazards_gas_fog_descriptor.toml` (the descriptor getter, 20 cases); both list the overlay under `overlays` (plural: the getter returns the descriptor's address and the draw's companion lookup passes object references). The unit ports the gas fog actor kind (`chfog`, 6 functions, about 2,700 bytes): the first update records the camera and pushes the air-drain type of the map, the update drifts the fog's two screen offsets randomly against the camera's motion and fades it, the draw puts the fog model under a fixed view, and the removal hook and the dismiss message pop the drain.

### Functions ported and compared

Final oracle run (`w4-o0002`): 6 entry lines, 5,020 cases, 0 mismatches.

| Original | Rust | Cases | Mismatches | Notes |
|---|---|---|---|---|
| `chfog_entrypoint_0` | `gas_fog_info` | 20 | 0 | the descriptor getter; the adapter checks that the five hooks are set (the unit test checks each pointer) |
| `func_80800000_chfog` | `fog_on_remove` | 1000 | 0 | pops the drain; the K&R parameter is not read |
| `func_80800020_chfog` | `fog_first_update` | 1000 | 0 | camera recorded, position and speed cleared, directions 1; per map: Quality Control (flag 0x1BD, else deletion; resident bit and present player: timer 0 and drain 4; latch and cleared word), 0x138 drain 6, 0x162 animation, fade in, drain 7, 0x19A the same with drain 8 and the snapshot bit cleared, others drain 2 |
| `func_80800174_chfog` | `fog_draw` (with `draw_companion`) | 1000 | 0 | the companion first on two maps, the part selector by map, the model under a fixed view, the view restored |
| `func_8080032C_chfog` | `fog_update` (with `drift`, `camera_sway`, `follow_camera`) | 1000 | 0 | two draws first, the drift, the camera's sway by yaw sector or by angle change, the push, the fade in state 1 |
| `func_808009F0_chfog` | `fog_on_message` | 1000 | 0 | the dismiss message fades out and pops (answers 1); every other message answers 0 |

All 6 originals are ported (each carries its name as an alias; the descriptor getter also `_chfog_entrypoint_0`).

### Helpers

None. The adapter `actors_hazards_gas_fog.rs` has a `pub const SPEC: ` and `candidate`; its `populate` is in the test file. The test uses `Rng` of `actors_framework_g3_support` and the stub helpers of `subsystems_effects_ambient_driver`.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| §4 `FogEnv` (a bound alias of seven wide traits) | one narrow trait `FogServices` (32 methods, one per original callee) and a blanket `FogWorld: ActorWorld + FogServices` | the callees are other units' functions; the adapter cannot implement seven wide traits; the family pattern of `lens_flare` | the oracle (6 entries, 0 mismatches) |
| §5 F1 `gas_fog_entry`, Q-4dL9-26 `hazard_kinds` | only `gas_fog_info` | no `KindEntry` and no kind list exist on main to bind to; the descriptor builder is the unit's entry point | grep of `crates/` |
| F5 `camera_sway(world, actor) -> (FogSway, f32)` | `camera_sway(world, actor) -> (FogSway, f32, Vec3)`; it asks the angles first, then the camera's position, as the original | the original calls the angles, then the position, then the player queries; the position is the next frame's last position, so the update stores it | the oracle's stub log |
| F5 `drift` | `drift` over two axes calls the private `drift_axis` | the axes touch only their own values, so the original's order (both reversals, both speeds, both offsets) equals the per-axis order; clippy's range-loop lint | the oracle |
| Q-4dL9-24 (display-list variant of `ReplyRef`) | the services `set_message_pointer` (`func_80101074`) and `send_to_marker` (`func_8010114C`) | `ReplyRef` has no display-list variant on main; the world binds the two when stage F adds it | module doc |
| §3 the state at +0x74 `instance_number` | `territory.kind_state()` (+0x70, bits 15 to 10) | see C lookups | the oracle: the populate step draws the state in the +0x70 word |
| §4 `FogLocal::unused_20` | left out | never read or written | the C |
| §9 `current_map`, the random draws, the timer step | `current_map` is a stub; `next_unit` and `step_timer_or_expire` are services that the adapter runs for real on the case's seed and time step | the stub answers every call alike; the two draws must differ | the spec's header |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_8080032C_chfog` | layout | `FogState.state` is the halfword at +0x72, i.e. bits 15 to 10 of the word at +0x70 (stage F's territory word), not of the word at +0x74 as the plan's §3 says; `state` is read as `kind_state` |
| `func_8080032C_chfog` | order | the camera's angles (`func_800E3B50`: pitch, yaw, roll) are asked before the position (`func_800E3980`), then `func_800F54E4` and `func_800F690C` |
| `func_80800020_chfog` | order | the camera's position is stored through the actor's own pointer (+0x44) before the map is asked; the Quality Control asks the player only when the resident bit is set |
| `func_80800174_chfog` | arguments | the model draw's fourth argument is the literal 0 and its fifth the (constant 0) result of `func_8010347C`; the companion lookup's second argument is 0 |

### Glitch candidates

None new. The plan's G21 (the damping test "above 0.15 or below 0.15", true unless the speed is exactly 0.15), G22 (the vertical fallback damps the horizontal speed again) and G23 (the drain popped without a push, and twice after the dismiss message) are reproduced as the original does them (`off_the_limit`, `follow_camera`, the hooks); none of them panics, so no DEVIATIONS row.

### Declarations

`FogLocal` (T34), `FogSway` (T35), the traits `FogServices` and `FogWorld`, the map constants `QUALITY_CONTROL`, `CANARY_CAVE`, `CHEESE_WEDGE`, `CLINKERS_CAVERN` (and `HAG_1`, the existing `CK_CAULDRON_KEEP_HAG_1`), the companions `QUALITY_CONTROL_COMPANION` and `CANARY_CAVE_COMPANION`, `QUALITY_CONTROL_FLAG`, `FOG_PART` and `DRIFT_BOUND`.

No root edit: `actors/hazards.rs` already had `pub mod gas_fog;`, `Message::DISMISS` (0x4F) is on main, and the companions' draw message is L5's `exploder::messages::DRAW_NOW`.

### Deferred entries

None added, none closed.

### Unit tests

`actors/hazards/gas_fog/tests.rs` (28 tests, a recording world with scripted answers; the values in them are the tests' own): the descriptor's five pointers (`fn_addr_eq`) and the two hooks it leaves to the framework; the local block's round trip and byte places; the removal and the dismiss message (and the messages around 0x4F); the first update per map (every map beside the five, the Quality Control's flag, resident bit and present player, the order of the calls, the latch and the cleared word, the snapshot bit on Hag 1); the companion and part per map and the draw's order of calls; the drift's reversals (the chance itself does not reverse), speed build-up at the limit, bounds (the reversal frame does not move); the camera's sectors with each border yaw, the distance border, the first-person branch with the angles kept; the pushes and the glitches G21 and G22; the update's order (two draws before the camera) and the fade (state, latch, expiry, alpha at 239, 31 and 0).

### Runs

Oracle runs: 2 (`w4-o0001`: a TOML error in the spec, no case ran; `w4-o0002`: 0 mismatches). Gate runs: 3 (the first red on a clippy lint of the adapter, `then_some`, fixed; the second green, then run again after the report was completed; the last `gate_full.sh 4 --no-stamp` is the final).

### Findings

- The state of the fog is the +0x70 word's bits 15 to 10 (the plan placed it at +0x74); the update's fade in state 1 is the only reader, and the populate step draws it there.
- The reversal draw `draw < 0.01` and its `<=` differ only in a draw of exactly 0.01, which the stream never produces (its draws are multiples of 2 to the power of -23, and 0.01 is not one); the unit test with the literal 0.01 separates the two.

### Decisions

- The narrow trait (see Deviations) instead of the plan's alias.
- The random unit and the timer step are services run for real in the adapter, so that the update's two draws differ and the seed and the time step are the case's state.

### Open questions

- Q-4dL9-24: the display-list reply variant of stage F is not on main; the two services stand in for it (see Deviations).

### Notes

- The populate step forces the update's seed through rejection sampling over the stream (draws below the chance in either, both or neither), and shapes the camera's displacement in whole units so that the distance and sector borders are exact.
- The spec's `allow` lists the vector maths, the remap, the random unit and the timer's step; every other callee is a stub.

### Mutation testing

334 mutants (`scripts/mutants.toml`; one oracle target per entry and one unit command `actors::hazards::gas_fog`): 305 in `gas_fog.rs` (operators, literals, deleted statements, hand-written order, argument, constant and hook-pointer mutants of every function; m305 is a fixed version of m287) and 29 in the adapter (the argument routing of the stubs). Every ported function has mutants. The file was generated once and kept; `m213` was marked equivalent after the first round.

| Ticket | Mutants | Result |
|---|---|---|
| `w4-0001` | m001 to m100 | 96 caught, 2 caught by a unit test, 2 build errors |
| `w4-0002` | m101 to a029 | cancelled while waiting (233 not run); resubmitted in two |
| `w4-0003` | m101 to m210 | 106 caught, 4 caught by a unit test |
| `w4-0004` | m211 to a029 | 121 caught, 1 survived (m213), 1 build error |
| `w4-0005` | m213 and m305 | the last round, submitted after the report was final |

- Build errors: m033 and m041 (`+` to `-` on the constant byte places `DIRECTION_AT + 4`, an overflow the compiler refuses) are not a behaviour change; m287 (the draws read after the actor is borrowed) does not compile, its fixed version is m305.
- Caught by a unit test (6): m025 (the local block's first word moved by a byte; the adapter reads and stores through the same functions, so only the byte-place test sees it), m098 (the reversal draw's `<=`; see Findings), m192 to m195 (the descriptor's hook pointers; the adapter only checks that they are set, and the unit test compares each pointer).
- Equivalent: m213 (the first update's store of the timer reset before the drain is overwritten by the branch's final store of the same block, and the real `enter_water` reads and writes only the air state, never the fog actor).
