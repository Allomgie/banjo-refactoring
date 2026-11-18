# Plan: `state_machine::drone` and `state_machine::state_memory` (from `overlays/ba/drone.c`, `ba/dronemem.c`, `ba/statemem.c`; decomp `dd255b2`)

Read `machine.md` §0 first.

## 1. Summary

The drone block: what the game asks of a player it drives. A **request**
stores the wanted mode (and what the mode needs: a target and a pace, a
destination, who caught the player) and hands out the drone state of the
player's transformation, which the caller passes to `set_state`; the drone
state's enter hook (4d) then takes the request. The walk requests change
the state themselves. The two memories are the blocks a state family and
the transform mode keep for a session (4d declares what is in them).

Shape: `Drone<W>` is a block with level-1 accessors; `Player` methods for
what touches a second block; two world functions make the requests:
`walk_to` with a `WalkPace` and `request_drone` with a `DroneRequest`
(thirteen originals, one per variant).

## 2. Contract (ids C…)

No wrap and no random draw in any row; one stop point (C8).

| Id | Original, callers | Reads / writes | Calls, in order | Raw values; stop points | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `_badrone_entrypoint_3` (14 callers), `_31` (2), `_7`, `_9`, `_2` (no caller in the game), `_8` (the walk mode) | `mode`; `mode == WALK`; `pass_through`; `rest_on_arrival`; `look_point`; the target, the duration and the speed | – | the bytes as they are; `_8` writes its three results with no stop between | – |
| C2 | `_badrone_entrypoint_1`; group 2's `Player::ignores_hits` (which takes `&FormData` for it, Q-4c3-2) | `mode`, the mode table | – | the table's byte for the running mode, as it is; a mode beyond the table's sixteen rows reads beside it (the port panics, Q-4c3-6) | modes 0 to 15 |
| C3 | `_badrone_entrypoint_4`; 4d's drone state on entry | `mode := requested` | – | – | – |
| C4 | `_badrone_entrypoint_5`; the `api` | `pass_through := 0`, `rest_on_arrival := 1`, the duration := 1, the target := zero, the speed := 1, the hook := none, in this order | – | `on_arrival_argument` keeps its bytes (Q-4c3-9 (a)) | – |
| C5 | `_badrone_entrypoint_10`, `_12`, `_33`, `_11`; the `api`, group 6 | one field each; `_11` the hook and its argument | – | `_10`, `_12`: the low byte of the argument; [D] `_33` takes the point from the register | bytes 0, 1, 2, 0x100 |
| C6 | `_badrone_entrypoint_6`; the walk mode on arrival | the hook, its argument, the slot | the hook, if there is one, with the argument and the slot | the hook is copied out before the call (4c §5.3 case 4); nothing is cleared | hook NULL / not (a callback field) |
| C7 | `_badrone_entrypoint_13`; the `api` | the target; `mode`; `Physics::mode` | `Physics::set_goto_target` only if the running mode is `WALK` and the physics' mode is the walk's (group 4's constant for 0xC) | the target is stored first, in every case; [D] the point comes in the register | the four combinations |
| C8 | `_badrone_entrypoint_14`, `_15`, `_16`; the `api` | the target, the speed, the duration, `requested := WALK` | `form_data::state_animation(Walk)` (its state), `set_state` | `_14`: the speed is the argument, the duration 0; `_15`: the duration is the argument, the speed 0; `_16`: the duration is the distance from the player to the target divided by the argument (`bt_core`'s `subtract`, `length`). **Stop (`_16`):** a speed of 0 with the player on the target divides 0 by 0, before any store | `_16`: a speed of 0 is outside the domain \[A: the port yields NaN where the console stops; the original's callers pass speeds of the code\] |
| C9 | `func_80800348_badrone`; ten of C10 | `requested := mode` | `form_data::state_animation(Walk)` | [D] no `return`: the result is the look-up's state | – |
| C10 | `_badrone_entrypoint_17` to `_29` (`answers`, `helpers`, 4d: 1 to 26 callers) | per request: `requested`, and for four of them a field | the look-up of the request's table | see the table below; [D] every one is declared `void` and leaves the look-up's state as its result, which all callers use; `_22`, `_23`: the point comes in the register | every request; the look-up's up-calls as `form_data.md` C1 |
| C11 | `_badrone_entrypoint_30` (4) | `mode`, the water state | – | `mode == LOOK` and not in water | – |
| C12 | `_badrone_entrypoint_32`; the lifecycle's init | `requested := NONE`, `mode := requested` | – | the other fields keep their bytes | – |
| C13 | `_bastatemem_entrypoint_0`, `_1`, `_3`; `_badronemem_entrypoint_0`, `_1`, `_3` (4d's families; the lifecycle's init) | the header's +0x188; +0x18C | – | `_0`: a new block of the size asked for, uninitialised, replaces the pointer without freeing an old one; `_1`: the block is freed and the pointer cleared; `_3`: the pointer is cleared without a free | Q-4c3-5 |

**The requests of C10** (the mode stored, what else is stored before it,
and the table whose state is handed out):

| Original | `DroneRequest` | Stores | State of |
|---|---|---|---|
| `_24` | `Look` | – | `Walk` |
| `_26` | `SuckedUnder` | – | `Bitten` |
| `_28` | `Transform` | first `PlayerFlags::clear` of flag 0x19 | `Walk` |
| `_27` | `Vanish` | – | `Walk` |
| `_17` | `Bitten` | – | `Bitten` |
| `_20` | `Dragged { to, kind }` | `drag_kind` (the low byte), then `destination` | `Walk` |
| `_25` | `Slide` | – | `Walk` |
| `_23` | `JumpTo(point)` | `destination` | `Walk` |
| `_22` | `FiredTo(point)` | `destination` | `Walk` |
| `_18` | `Bubbled { by }` | `captor` | `Walk` |
| `_19` | `BubbledAgain` | – | `Walk` |
| `_29` | `WaitForClockwork` | – | `Walk` |
| `_21` | `FallToDeath` | – | `form_data::fall_die_profile`'s state |

("`Walk`" is `state_animation(AnimationTable::Walk).state`: the drone
state of the transformation; the two other tables hold their own.)

Exceptions: none to O6 (C1's `_8` returns a tuple) or O7. O9 does not
apply (C8's stop lies before every store). O8: C6's hook gets the world
and may store a new hook; the block is not borrowed across it.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the block +0x54 (0x4C bytes) | game state | `Drone<W>` (T1) |
| `D_80800630_badrone` (a byte per mode) | initialised data | `FormData::drone_mode_takes_hits` (`form_data.md` T10) |
| the header's +0x188, +0x18C | game state: heap blocks | `Player::state_memory: Option<StateMemory>`, `drone_memory: Option<DroneMemory>` (4c §3.2); the heap goes (D-20) |

## 4. Types (ids T…)

```rust
/// T1. +0x54, 0x4C bytes. All fields `pub` [O11]. Padding at +0x02, +0x03,
/// +0x06, +0x07, +0x31 to +0x33 is written by nothing [O10].
pub struct Drone<W> {
    pub mode: DroneMode,          // +0x00: the request that runs
    pub requested: DroneMode,     // +0x01: the request that waits for the drone state
    pub pass_through: u8,         // +0x04 [O1: the setter stores a byte as it comes] (P)
    pub rest_on_arrival: u8,      // +0x05 [O1; the walk mode compares it with 1]
    pub duration: f32,            // +0x08: of a walk; 0 for "by speed"
    pub speed: f32,               // +0x0C
    pub target: Vec3,             // +0x10: of a walk
    /// +0x1C, +0x20: the hook called on arrival and its argument, two fields (4c §3.5;
    /// Q-4c3-9 (a), APPLY_DECISIONS #6): a `None` hook keeps the argument.
    pub on_arrival: Option<fn(&mut W, i32, PlayerSlot)>,
    pub on_arrival_argument: i32,
    pub look_point: Vec3,         // +0x24 (P): the first person stores it
    pub drag_kind: u8,            // +0x30 (P)
    pub destination: Vec3,        // +0x34: of `Dragged`, `JumpTo`, `FiredTo`
    pub unknown_40: [u8; 8],      // +0x40: the bubbled mode's own (4d group S1 names them, L1)
    pub captor: Option<MarkerId>, // +0x48 [O4: the bubbled mode tests it for 0]
}

/// T2. What a walk request is paced by.
pub enum WalkPace { Speed(f32), Duration(f32), SpeedAsDuration(f32) }

/// T3. A request other than a walk [a parameter, not storage: the block keeps its fields, O3].
pub enum DroneRequest<'a> {
    Look, SuckedUnder, Transform, Vanish, Bitten, Dragged { to: &'a Vec3, kind: u8 }, Slide,
    JumpTo(&'a Vec3), FiredTo(&'a Vec3), Bubbled { by: Option<MarkerId> }, BubbledAgain,
    WaitForClockwork, FallToDeath,
}
```

`DroneMode` (4c T21) gets its constants in `drone.rs`: `COUNT` 16 (the
mode table's rows), `NONE` 0, `WALK` 1, `LOOK` 2, `SUCKED_UNDER` 3,
`TRANSFORM` 4, `VANISH` 6, `BITTEN` 7, `DRAGGED` 8, `SLIDE` 9, `JUMP` 0xA,
`FIRED` 0xB, `BUBBLED` 0xC, `BUBBLED_AGAIN` 0xD, `WAIT_FOR_CLOCKWORK` 0xE,
`FALL_TO_DEATH` 0xF (the numbers are literals of `ba/drone.c`; the names
are those of the mode files of `bs/drone`, by the order of 4d's mode
table). No request stores 5.

`StateMemory` and `DroneMemory` with their four and one structs are
declared in `actors/player/states/memory.rs` **exactly as 4d §4.3 has
them** (T11 to T16 there; copied into `workers/p4c/g3/src/memory.rs` and
compiled), by this unit (Q-4d-5 (c), Q-4c3-5). Catalogue: `Drone` (origin:
the block; aliases `DroneTransition`, `DronePlayerView`, `Badrones`);
`BastateMem`, `BadRonemem` become aliases of `Player`.

## 5. Functions (ids F…)

All fixed; F3 to F9, F12 and F25 are 4c §5.4.1's (the placeholders named).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `_badrone_entrypoint_0` | – | dropped (size) | – |
| F2 | `_badrone_entrypoint_1` | `Drone::mode_property(&self, data: &FormData) -> u8` | ported | C2 |
| F3 | `_badrone_entrypoint_2`; `_33` | `Drone::look_point(&self) -> Vec3` (no caller in the game, decomp `dd255b2`); `set_look_point(&mut self, point: &Vec3)` (4c's `set_point_24`) | ported | C1, C5 |
| F4 | `_badrone_entrypoint_3` | `Drone::mode(&self) -> DroneMode` | ported | C1 |
| F5 | `_badrone_entrypoint_4` | `Drone::take_request(&mut self)` | ported | C3 |
| F6 | `_badrone_entrypoint_5` | `Drone::reset_walk(&mut self)` | ported | C4 |
| F7 | `_badrone_entrypoint_6` | `call_on_arrival<W: PlayersState>(world: &mut W, player: PlayerSlot)` | ported (level 4: a hook) | C6 |
| F8 | `_badrone_entrypoint_7`, `_10` | `Drone::pass_through(&self) -> u8`, `set_pass_through(&mut self, value: u8)` (4c's `set_byte_04`) | ported | C1, C5 |
| F9 | `_badrone_entrypoint_9`, `_12` | `Drone::rest_on_arrival(&self) -> u8`, `set_rest_on_arrival(&mut self, value: u8)` (4c's `set_byte_05`) | ported | C1, C5 |
| F10 | `_badrone_entrypoint_8` | `Drone::walk_request(&self) -> (Vec3, f32, f32)` (target, duration, speed) | ported [O6] | C1 |
| F11 | `_badrone_entrypoint_11` | `Drone::set_on_arrival(&mut self, hook: Option<fn(&mut W, i32, PlayerSlot)>, argument: i32)` | ported | C5 |
| F12 | `_badrone_entrypoint_13` | `Player::retarget_walk(&mut self, target: &Vec3)` (level 2; `StateMachineWorld::retarget_walk` for the outside) | ported | C7 |
| F13 | `_badrone_entrypoint_14`, `_15`, `_16` | `walk_to<W: DroneBounds>(world: &mut W, player: PlayerSlot, target: &Vec3, pace: WalkPace)` | merged: one item, a variant per original | C8 |
| F14 | `func_80800348_badrone`; `_badrone_entrypoint_17` to `_29` (thirteen) | `request_drone<W: DroneBounds>(world: &mut W, player: PlayerSlot, request: DroneRequest<'_>) -> PlayerStateId` | merged: one item, a variant per original; the helper is its common end | C9, C10 |
| F15 | `_badrone_entrypoint_30` | `Player::looks_on_land(&self) -> bool` (level 2) | ported | C11 |
| F16 | `_badrone_entrypoint_31` | `Drone::is_walking(&self) -> bool` | ported | C1 |
| F17 | `_badrone_entrypoint_32` | `Drone::reset(&mut self)` | ported (init step) | C12 |
| F18 | `_bastatemem_entrypoint_0` | `Player::hold_state_memory(&mut self, memory: StateMemory)` | ported: the size becomes the variant (D-20; 4d §4.3) | C13 |
| F19 | `_bastatemem_entrypoint_1`, `_3` | `Player::release_state_memory(&mut self)` | merged: with the heap gone, "free and clear" and "clear" are one assignment of `None` (`_3` is the init step) | C13 |
| F20 | `_bastatemem_entrypoint_2` | – | dropped (empty) | – |
| F21 | `_badronemem_entrypoint_0` | `Player::hold_drone_memory(&mut self, memory: DroneMemory)` | ported | C13 |
| F22 | `_badronemem_entrypoint_1`, `_3` | `Player::release_drone_memory(&mut self)` | merged, as F19 | C13 |
| F23 | `_badronemem_entrypoint_2` | – | dropped (empty) | – |

43 originals: 3 dropped; 17 merged into F13 and F14 and 4 into F19 and
F22; 19 ported one to one. New block methods for 4d's modes, which read
the fields directly in the original (the bitten, jump and bubbled modes):
`Drone::destination(&self) -> Vec3`, `drag_kind(&self) -> u8`,
`captor(&self) -> Option<MarkerId>`, `clear_captor(&mut self)`; they have
no original (R-outside's counterpart for a block: "new ones the owner
adds", 4c §3.2).

`DroneBounds` = `FormBounds + StateTableWorld` (the look-up; `set_state`
in F13). 4c §5.2.1's `walk_to` is F13; its `drone_state(player, request:
DroneRequest<'_>)` is F14 for all thirteen requests (the plan's row names
two of them; "the owner completes the enum").

## 6. The cut

- `state_machine/drone.rs`: T1 to T3, the constants, F1 to F17 and the
  two drone-memory methods (F21 to F23: the mapping's `drone` module).
- `state_machine/state_memory.rs`: F18 to F20.
- `actors/player/states/memory.rs`: the declarations of 4d §4.3 (no
  function of this unit; 4d's owners complete the structs).

`request_drone` is one `match` over the thirteen variants: each arm
stores what the table of §2 gives; the common end stores `requested` and
reads the state. Three arms do not end in the `Walk` table's state, so
the function is "the arm yields the mode and the table", then one end
(preferred: a private `enum StateSource { Walk, Bitten, FallDie }`). No
function is over 45 lines.

## 7. Idioms

- C10: every arm stores its extra field **before** `requested`, except
  that the original stores `requested` first in `_17`, `_26` and `_21`
  (nothing else is stored there, so the order is free).
- C8: one `match` on the pace gives `(duration, speed)`; for
  `SpeedAsDuration` the distance is computed first (`bt_core::math::vec3`'s
  `subtract`, target minus position, then `length`, then the division).
- C6: `let drone = &world.player(player).drone;` and the copies of
  `on_arrival` and `on_arrival_argument`, then the call with the argument
  and the slot (the original also passes the player's
  pointer: the slot stands for it).
- C13: `hold_…` is an assignment of `Some(memory)`; it does not test for
  an old block (the original overwrites the pointer).

## 8. Names (ids N…)

| Original | Name |
|---|---|
| the byte +0x00 / +0x01 | `mode` (the request that runs) / `requested` |
| +0x05 | `rest_on_arrival`: the walk mode puts the player into its resting state when it arrives, if the byte is 1 |
| +0x04 | `pass_through` (P): with it set the walk mode switches a part of the collision off (group 4's `func_800961A0`) |
| +0x1C, +0x20 | the **arrival hook** and its argument |
| +0x34 / +0x30 | `destination` / `drag_kind` (P: 1 and 2 in the answers) |
| +0x48 | `captor`: the marker of who bubbled the player |
| `func_80800348_badrone` | the common end of `request_drone` |
| `_badrone_entrypoint_14` to `_16` | a **walk** request (4c N18: a mode, set by a request) |

## 9. For the specification and the adapter

- State: the roster with one player; the block as the layout of T1 (the
  hook as a callback field `nullable`, its argument a word; `captor` a
  pointer to an object of the case or NULL; `unknown_40` as bytes).
- O1 fields: `pass_through`, `rest_on_arrival` with 0, 1, 2 and 0xFF.
- C2: the mode table as a global of sixteen bytes; modes 0 to 15.
- C8, C10: `bs_setState` and the look-ups under `allow` with
  `form_data.md` §9's state and stubs; the thirteen requests are
  thirteen entries of the specification with one candidate function (the
  adapter builds the variant). C8's `_16`: speeds away from 0.
- C6: the callback's stub logs the argument and the slot.
- C13: with Q-4c3-5 the adapter maps the size the original was called
  with to the variant (the five sizes of 4d §4.3's table); the block's
  contents are not compared (uninitialised in the original, default in
  the port): the pointer is compared as "set" or NULL. With Q-4c3-9 (a) the
  argument's bytes are compared in C4 and `_11` (a NULL hook with an
  argument included).
- Unit tests: `request_drone` for each variant (the mode stored);
  `release_…` after `hold_…`.

## 10. Considered and rejected

- **`enum DroneRequest` as the block's storage** (the mapping's note): a
  request leaves the other requests' fields in place and the modes read
  them later [O3]; the enum is the parameter.
- **Thirteen request functions:** thirteen bodies of one to three lines
  that differ in a literal and a store; one `match` shows the whole set
  (PORTING_GUIDE §6.7, thin wrappers).
- **A boxed closure for the arrival hook** (the mapping's note): R-hook
  (stage F's `fn` value and an argument).
- **`bool` for `rest_on_arrival` and `pass_through`:** the setters store
  the argument's low byte, and one reader compares with 1 [O1].
- **The memories as fields of a state's enum variant** (the mapping's
  note): Q-4c-6 (4d's `StateMemory`).
- **`hold_state_memory(size)`:** D-20; the family knows its variant.
- **`Option<(fn, i32)>` for the arrival hook** (4c §3.5's first form,
  assumed by this plan): it loses the argument's bytes when the hook is
  NULL; two fields (Q-4c3-9 (a), APPLY_DECISIONS #6).

## 11. Open questions

`machine.md` §11: Q-4c3-1 (the look-ups' bounds), Q-4c3-2
(`ignores_hits`), Q-4c3-5 (the memories), Q-4c3-6 (modes 0 to 15),
Q-4c3-7 ((P) names), Q-4c3-9 (the arrival hook's storage); all answered
(2026-11-16 and 2026-11-18).

## 12. Checks

- [x] All 43 functions read in full; each once in §5.
- [x] Stop points: C8 (`_16`), before the stores; the rest none. Wraps:
      none (C5 truncates to a byte, named).
- [x] Thresholds: none (C8's duration test is the walk mode's, 4d).
- [x] Pointers: the hook [R-hook], the captor [O4], the mode table by
      `DroneMode` [O14].
- [x] Flags and closed sets: O1 (two bytes), O2 (`DroneMode` is 4c's
      newtype; `DroneRequest`, `WalkPace` closed).
- [x] No `&mut` output.
- [x] Grep: `Drone`, `DroneRequest`, `WalkPace` (4c names the last two
      as the owner's to declare), `StateMemory` (4d's).
- [x] Declarations compile (`workers/p4c/g3/src/blocks.rs`, `decl.rs`,
      `memory.rs`).
- [ ] Not checked: the [D] results of C10 against the assembly (every
      caller uses them as a state); the layout of +0x40 to +0x47 (4d).
