# Plan: `player::states::rest` (from `bs/rest.c`, decomp `dd255b2`)

Group questions and shared types: `drone.md` §0. Callees: `CALLEES.md`.

## 1. Summary

The pair's three rest states (0x73 locked, 0x75 waiting, 0x74 listening: the player stands
still while a control lock holds it, playing the lock's animation, turned to the lock's target,
and for lock 4 with the first-person camera aimed at it) and the five helpers 30 families call
to wrap a rest state of their own (`enter_rest`, `enter_rest_pose`, `update_rest`,
`leave_rest`, `state_after_rest`; the ledge calls two of them with the turn off). The shape:
three getters over shared hooks; private helpers for the stop, the animation, the release test
and the first-person look.

## 2. Contract (C …)

| Id | Original (callers) | Reads / writes | Calls (in order) | Stop points | Raw | Wraps | Domain | Adapter | Not obs. |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `bsrest_entrypoint_0` (`_17`, `_19`, two statics) | yaw's ideal | `ControlLocks::top`; own position; `ControlLocks::target` (none: `set_override(camera, 0)` and return); `yaw_towards_point` → `Yaw::set_ideal` if `Some` | `yaw_towards_point`'s (atan2: NaN coordinates); no store of the unit before it in C1 | – | none | every lock 0 to 4 | – | – |
| C2 | `func_80800000` stop (statics) | physics | `set_target_speed(0)`; if stable `set_velocity(None)` | none | – | none | – | – | – |
| C3 | `func_8080003C` release look (`_11`, `_14`) | flag 0x18 | if set: clear, then `leave_first_person(camera)` (4b-3) | none | – | none | – | – | – |
| C4 | `func_80800080` aim (`_9`, `_17`) | flag 0x18 | lock 4: set flag, `enter_first_person(camera)`, anchor 5, `set_first_person_position(camera, …)` (L1) | none | – | none | locks 0 to 4 | – | – |
| C5 | `func_808000E4` look update (`_10`, `_19`) | – | lock 4 and flag set: anchor 5 twice, lock target, `look_rotation`, `set_first_person_position`, `set_first_person_angles` | `look_rotation`'s (NaN, huge) after the position's camera store | – | none | – | – | – |
| C6 | `func_8080020C` enter (`_1`, `_5`, `_9`) | animation, modes, physics, yaw | the rest-loop animation: `set_expression(1)` and by the controller's animation: loop / restart the settle animation (0.4 s, once) / play the settle animation (0.5 s); else plain loop; `set_modes(1,1,3,2)`; C2; C1 | as C1, after every store of C6 | the animation id compared with the rest loop's id (it comes from `ba/data`, ROM content: no narrowing) | none | any id | – | – |
| C7 | `func_8080032C` released → bool (`_2`, `_6`, `_10`) | – | C1; the controller's index: settle → once stopped: still running forward → loop the rest loop (11.4 s) else released if no lock; rest loop or other: released if no lock | as C1 | returns `s32` 0/1 [O13: `bool`] | none | – | – | – |
| C8 | `func_808003FC` (`_3`, `_7`, `_11`) | face | if an expression: `set_expression_after(0, 0.5)` | none | – | none | – | – | – |
| C9 | enters `_1`, `_5`, `_9`; updates `_2`, `_6`, `_10`; exits `_3`, `_7`, `_11`; getters `_4`, `_8`, `_12` | state's | updates: in water → 0x77; released → C10's state; `set_state` once at the end. `_9` adds C4, `_10` C5 first, `_11` C3 | as C1 | getters: the index as `s32` (any int) | none | getter: scripts 0 to 3 (4d §4.1, Q-4d-3: the getter's typed form is decided) | – | – |
| C10 | `_13` `state_after_rest` (17 families) | – | `FirstPerson::mode` = 3 → `drone_state(Mode(LOOK))` [P: 4c-3's variant]; else `resting_state` | none | – | none | – | – | – |
| C11 | `_14` `leave_rest` (30) | pitch, roll ideals | `Pitch::set_ideal(0)`, `Roll::set_ideal(0)`, C3 | none | – | none | – | – | – |
| C12 | `_15`, `_16`; `_17`, `_18` | animation, as C6 | `_15`: the animation by the lock (1 locked, 3 waiting, 2 and every other listening), played if its id ≠ 0 [O4: one test], then `_17`; `_17`: `set_modes`, C2, C4, C1 if `face_target` | as C1 | `face_target` tested ≠ 0 [O1: `bool` parameter] | none | callers pass 0 and 1 literals | – | – |
| C13 | `_19`, `_20` | – | `face_target`: C1, then `turns_in_rest` ≠ 0 → `align_to_floor(0)`; else `set_override(camera, 0)`; C5; result: no lock | as C1, C5 | `s32` 0/1 [O13] | none | as C12 | – | – |

## 3. State

No globals. The three tables `D_80800910`/`920`/`930_bsrest` (function-pointer tables) become the
three getters' `match` (R-4.3, 4d §4.1). Flag 0x18 is the player's (T5).

## 4. Types

None of the unit's own. Constants (private): `REST_LOOP_ANIMATION`, `REST_SETTLE_ANIMATION`
(the code's two animation ids, not data). `PlayerStateId` 0x77 is S3's swim state:
`SWIM_SURFACE` (P), S3 names it.

## 5. Functions (F …)

| Id | Original(s) | Rust item | Kind | C | f/p |
|---|---|---|---|---|---|
| F1 | `bsrest_entrypoint_0` | `face_lock_target(world, player)` | ported | C1 | fixed |
| F2 | `func_80800000_bsrest` | `come_to_rest` (private) | ported | C2 | preferred |
| F3 | `func_8080003C_bsrest` | `release_first_person_look` (private) | ported | C3 | preferred |
| F4 | `func_80800080_bsrest` | `aim_first_person_at_lock` (private) | ported | C4 | preferred |
| F5 | `func_808000E4_bsrest` | `follow_lock_in_first_person` (private) | ported | C5 | preferred |
| F6 | `func_8080020C_bsrest` | `start_rest_animation(world, player, animation: i16, duration: f32)` | ported | C6 | preferred |
| F7 | `func_8080032C_bsrest` | `rest_released(world, player) -> bool` | ported | C7 | preferred |
| F8 | `func_808003FC_bsrest` | `relax_expression` (private) | ported | C8 | preferred |
| F9 | `_1`, `_5`, `_9` | `rest_locked_enter`, `rest_waiting_enter`, `rest_listening_enter` | ported | C9 | fixed |
| F10 | `_2`, `_6` | `rest_update` | merged (identical) | C9 | preferred |
| F11 | `_10` | `rest_listening_update` | ported; shares F7 and the end with F10 through `rest_next_state(world, player) -> PlayerStateId` | C9 | preferred |
| F12 | `_3`, `_7` | `rest_exit` | merged (identical) | C9 | preferred |
| F13 | `_11` | `rest_listening_exit` | ported | C9 | fixed |
| F14 | `_4`, `_8`, `_12` | `rest_locked_hook`, `rest_waiting_hook`, `rest_listening_hook` | ported getters | C9 | fixed |
| F15 | `_13` | `state_after_rest` | ported; `PlayerStatesWorld::state_after_rest` forwards | C10 | fixed |
| F16 | `_14` | `leave_rest` | ported; PSW forwards | C11 | fixed |
| F17 | `_15`, `_16` | `enter_rest_with(world, player, face_target: bool)`; `enter_rest` = with `true` | ported; PSW `enter_rest_with` (new, T10), `enter_rest` forward | C12 | fixed |
| F18 | `_17`, `_18` | `enter_rest_pose_with(…, face_target: bool)`; `enter_rest_pose` | ported; PSW `enter_rest_pose` forwards; `_17` has only rest's callers | C12 | fixed |
| F19 | `_19`, `_20` | `update_rest_with(…, face_target: bool) -> bool`; `update_rest` | ported; PSW `update_rest_with` (new), `update_rest` forward | C13 | fixed |

28 functions: 24 items (two merges of two), none deferred or dropped. Signatures:
`fn <name><W: RestBounds>(world: &mut W, player: PlayerSlot)` for hooks and helpers;
`RestBounds = PlayersState + StateMachineWorld + PlayerWorld + AppearanceWorld + CameraWorld`.
The interrupt entry of all three tables is 4c's `func_80099B94`: a thin hook
`rest_answer_interrupt` (4d §4.1).

## 6. The cut

One file `states/rest.rs`. No function over 33 lines. The three updates' tail (in water, released,
one `set_state`) is the private `rest_next_state` (O7: it reads, then the caller stores once).

## 7. Idioms

- C6's three-way choice is a `match` on the controller's animation: the rest loop, the settle
  animation, any other.
- `face_target: bool` is the original's `s32` only tested; `enter_rest` and friends pass `true`.

## 8. Names (N …)

N1 the three states: **locked**, **waiting**, **listening** (4c-3's `ControlLock` names);
N2 **settle animation** / **rest loop** for the two ids; N3 **lock target** for
`ControlLocks::target`; the helpers as F2 to F8.

## 9. For the specification and the adapter

- Getters: `Call::address_of` with the overlay `bsrest` named; the original's getter index
  0 to 3 only (4d §4.1); the entries `_1` … are non-static symbols; the interrupt entry is the
  resident `func_80099B94`.
- Specials: every lock 0 to 4 and 5; lock target present and absent; the controller's index the
  settle animation (stopped, running forward and back), the rest loop, another; the form-data
  animation id the rest loop, another, 0 (C12); flag 0x18 set and clear; in water and not;
  `turns_in_rest` 0 and 1; first-person mode 3 and 2.
- Stubs: `set_state`, `drone_state`, the camera's (`set_override`, `enter_first_person`,
  `leave_first_person`, L1's two), the face's; levels 1 to 3 run (Q-4dS1-1, P1-01: the callee overlays named in the
  specification's `overlays`, runner I20, allowed by `"<overlay>:*"`).
- The seven static helpers (`func_80800000`, `003C`, `0080`, `00E4`, `020C`, `032C`, `03FC`)
  have no ELF symbol: tested through their callers only (VERIFICATION "static").

## 10. Considered and rejected

- One getter with a parameter for the three states: the state table names three functions.
- `face_target: i32`: the function only tests it (O1 parameter rule).
- Merging `_10` into `rest_update` with a flag: it calls C5 first; the helper keeps O7.

## 11. Open questions

None of its own. Q-4dS1-1 (the calls into `ba/data`, `ba/fpctrl`, `ba/drone`), answered by
P1-01 (`drone.md` §0.3): the specification loads those overlays (runner I20).

## 12. Checks

Brief §10: every function once (28); stop points and wraps filled; bands in §9; O1, O4, O13
cited; no table pointer; no duplicate type; no values of the tables. Declarations compile
(`src/rest.rs`). Not checked: static helpers through the oracle (no symbol).
