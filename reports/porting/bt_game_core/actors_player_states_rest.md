## Findings: bt_game_core::actors::player::states::rest (wave 4d, s1/rest, TU `overlays/bs/rest.c`)

The 28 functions (2320 bytes, overlay `bsrest`) of the pair's "held by an external control lock" states: the locked (0x73), waiting (0x75) and listening (0x74) states, each with an enter, an update, an exit and a getter over a four-pointer state table, and the five helpers about thirty families call to wrap a rest state of their own (`enter_rest`, `enter_rest_pose`, `update_rest`, `leave_rest`, `state_after_rest`). Seven functions are statics without an ELF symbol; they are private in Rust and tested through their callers.

### Functions

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `bsrest_entrypoint_0` | `face_lock_target` | 3000 | 0 | 0 |
| `func_80800000_bsrest` (stop) | `come_to_rest` (private) | through callers | | |
| `func_8080003C_bsrest` (release the first-person look) | `release_first_person_look` (private) | through callers | | |
| `func_80800080_bsrest` (aim) | `aim_first_person_at_lock` (private) | through callers | | |
| `func_808000E4_bsrest` (follow) | `follow_lock_in_first_person` (private) | through callers | | |
| `func_8080020C_bsrest` (start the animation) | `start_rest_animation` (private) | through callers | | |
| `func_8080032C_bsrest` (released) | `rest_released` (private) | through callers | | |
| `func_808003FC_bsrest` (relax the expression) | `relax_expression` (private) | through callers | | |
| `bsrest_entrypoint_1` / `_5` / `_9` | `rest_locked_enter` / `rest_waiting_enter` / `rest_listening_enter` | 3000 each | 0 | 0 |
| `bsrest_entrypoint_2` = `_6` | `rest_update` | 3000 each | 0 | 0 |
| `bsrest_entrypoint_10` | `rest_listening_update` | 3000 | 0 | 0 |
| `bsrest_entrypoint_3` = `_7` | `rest_exit` | 3000 each | 0 | 0 |
| `bsrest_entrypoint_11` | `rest_listening_exit` | 3000 | 0 | 0 |
| `bsrest_entrypoint_4` / `_8` / `_12` (the three state tables) | `rest_locked_hook` / `rest_waiting_hook` / `rest_listening_hook` | 20 each | 0 | 0 |
| `func_80099B94` as the tables' interrupt entry | `rest_answer_interrupt` (thin hook, resident callee) | through the tables | | |
| `bsrest_entrypoint_13` | `state_after_rest` | 3000 | 0 | 0 |
| `bsrest_entrypoint_14` | `leave_rest` | 3000 | 0 | 0 |
| `bsrest_entrypoint_15` / `_16` | `enter_rest_with` / `enter_rest` | 3000 each | 0 | 0 |
| `bsrest_entrypoint_17` / `_18` | `enter_rest_pose_with` / `enter_rest_pose` | 3000 each | 0 | 0 |
| `bsrest_entrypoint_19` / `_20` | `update_rest_with` / `update_rest` | 3000 each | 0 | 0 |

### Design

Free functions over `RestBounds` (`PlayersState + AttackServices + WalkServices + RestServices`, blanket impl). The state tables are getters through `kazooie::hook_of`; the three states share one update (`rest_update`, `_2` = `_6`) and one exit (`rest_exit`, `_3` = `_7`), the listening state has its own update and exit, and all three tables share the resident interrupt answer. The three updates end in the same tail (`rest_next_state`: water first, then the release). `_16`, `_18` and `_20` are `_15`, `_17` and `_19` with the turn on; the `face_target` word, only ever tested for not 0, is a `bool`.

`RestServices` has one method per original callee that no other trait in use already offers: the control lock and its target, the player's dynamic camera and its five camera calls, the head anchor, the form's three rest animations, its resting state and turn flag, the first-person control's mode, the face's expression, the pitch and roll ideals and the alignment to the floor. The stand, the modes, the expression setter, the water and stability tests, the state change, the drone's look and the resident interrupt answer reuse `AttackServices` and `WalkServices`. The yaw, the physics, the animation controllers and the player's flags are data and run in the port. `func_800A4CA8` is modelled as its own call (`dynamic_camera`), because the original asks for the camera in the aim and the follow before the lock test, and in `face_lock_target` only on the no-target path; the stub log is compared in that order.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| `RestBounds = PlayersState + StateMachineWorld + PlayerWorld + AppearanceWorld + CameraWorld` | the narrow trait `RestServices` plus the attack and walk services | the same recipe as the climb and ledge units: one method per original callee, no widely implemented trait grows | `rest.rs`, adapter impl on `AtkWorld` |
| callees of `ba/data`, `ba/fpctrl`, `ba/drone` run real (plan section 9) | they are stubs of their original callees | their owners are ported behind the form-data and first-person services; the stub log compares the arguments and the order | specs `rest_*.toml` |
| a null camera | panics "rest: the player has no dynamic camera" | the original calls through the null pointer; every player in a rest has a camera | unit tests `should_panic` |
| the follow with no lock target | panics "rest: the first-person look has no lock target" | see the narrowed domains | unit test `should_panic` |

### C lookups

Read from the decomp `bs/rest.c` (the C text of all 28 functions); the animation ids 0x50 (the rest loop) and 0x5B (the settle animation) and the durations 0.4, 0.5 and 11.4 are code immediates, not table data. The three hook tables are data (`D_80800910_bsrest`, `D_80800920_bsrest`, `D_80800930_bsrest`, four words each); their values are not copied: the adapter compares the address the port's getter picks with the address of the original's function by symbol.

### Glitch candidates and narrowed domains

- The follow of the first-person look (`func_808000E4_bsrest`) ignores the return of `func_8009CC18` and reads its local: with the facing lock (4) and no target the original reads an unwritten stack slot. The lock of a facing hold always has a target; the test's `populate` answers the target query with yes whenever the lock is 4, and the port panics for the case.
- The control lock's kind is drawn from 0 to 5 (the callers meet 0 to 4); a kind above 255 would truncate in the port's `ControlLock(u8)`.
- The form's animation id is drawn below 400 (the port's `i16` field of `StateAnimation`).

### Helpers

None beyond the adapter's own (`pub const SPEC`, `SPECS`, `candidate`; the specs `rest_{helpers,states,hooks}.toml`).

### Declarations

`integration/mapping.toml`: `overlays/bs/rest.c` set to ported (all 28 functions have an alias), old `rust_notes` kept plus one sentence. `integration/lib_rs.txt`: `pub mod actors_player_states_rest;`. No new shared types, so no `types.toml`; no `deferred.toml`. No other family's file or trait was edited: the families' existing seams (`PlayerStatesWorld`, `LedgeServices`, the carry unit's declarations) bind to the free functions.

### Deferred (what other units replace)

None. `RestServices`' methods that repeat a callee of another family (the camera calls, the control lock) fold into the owners' traits when those are written.

### Unit tests

58 under `states::rest::tests` (probe `AttackProbe` plus the services' answers): the turn to the target (yaw towards it, none above, the no-target camera override), the stand on stable and unstable ground, the aim and the follow (lock 4 and the flag, the logs' order), the release, the animation's three-way choice and the table of each lock, the release test with the settle animation running, stopped forward and stopped backward, the three updates' tail (water, release, order), the exits, the interrupt, the five helpers, the panics, and the three state tables with their difference tests (`fn_addr_eq`).

### Oracle and gate runs

3 oracle tickets (`w4-o0001` to `w4-o0003`). `o0001`: the hooks failed (the table's function symbols carry a leading underscore), the others failed on the arcsine table (installed in the test as in the climb unit) and on `func_800F18FC` (a real callee of `func_800A516C`, allowed). `o0002`: the follow without a target (above). `o0003` green: 28 functions, 0 mismatches. Gate runs: see the final message.

### Mutation check

`scratch/gen_mutants.py` generated 134 mutants once (`r000` to `r133`): the literal mutations of `rest.rs` (comparisons and logic, the lock, direction and flag tests, the constants and ids, every statement of the private helpers and public functions dropped or its argument changed, the tables of the three enters, the nine hook-row pointer swaps) and 17 adapter mutants (the stubs' argument routing, the callee of each form-data table, the hook tables' symbol names). Mutants `r134` and `r135` were appended: `r132` and `r133` (the exit symbol names in the hook tables) were first aimed at the states and helpers targets, which never run the getters, so they survived; the two new ones carry the hooks target and are caught.

Rounds (chunks of 67): `w4-0001` (`r000` to `r066`): 66 caught, 1 survivor. `w4-0002` (`r067` to `r133`): 59 caught, 8 survivors, of which 6 equivalent below, `r132` and `r133` the mistargeted pair. The final round over the final tree is in the final message (two chunks of 68).

Survivors that are equivalent, each with `expect = "equivalent"` and a reason in the job file:
- `r044` (`set_velocity(None)` to `Some(&Vec3::ZERO)`): both write 0.0 to the velocity, as `func_8009BA9C(self, NULL)` does.
- `r100` (`play_once_smooth` to `play_loop_smooth` in the settle start; its anchor text was shortened to `this.animation.play_once_smooth(` after `cargo fmt` broke the call over several lines, the mutation itself is unchanged): the two restart the controller identically and differ only in the playback type, which the next call sets to Once; `anctrl_start` does not read it.
- `r117`, `r124`, `r126`, `r127`, `r128` (the adapter routes the constant 0 instead of the argument of `set_camera_override`, `set_expression_after`, `set_pitch_ideal`, `set_roll_ideal`, `align_to_floor`): every caller in the unit passes exactly that constant.

Survivors that are not equivalent: `r132` and `r133` (see above; `r134`, `r135` are the same edits on the right target).

Not needed: none of the trait-bound line. The hook rows and descriptors have pointer-swap mutants (`r0xx` of the nine rows) and a `fn_addr_eq` unit test per hook.
