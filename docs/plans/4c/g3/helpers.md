# Plan: `state_machine`, the states' shared helpers (from `core2/1E78BF0.c`, 23 functions; decomp `dd255b2`)

Read `machine.md` §0 first. The other nine functions of the TU are
`subsystems::collision`'s, `subsystems::effects`' and `world::transit`'s by
the mapping and not planned here.

## 1. Summary

What many states call: the state a button press or a pending flag asks
for, the state to fall in, the modes of animation, yaw, turn and physics
set at once, turning to a point or to the control lock's target, the
death's music, a fall's time. Nothing here keeps state of its own but one
word that only the init writes.

Shape: decision functions return a `PlayerStateId` and change no state
(except the flags and the drone's request they are documented to set);
the caller ends with `set_state`. Functions that touch only blocks are
`Player` methods; the rest are world functions.

## 2. Contract (ids C…)

No stop point, no wrap and no random draw unless a row says so.

| Id | Original, callers | Reads / writes | Calls, in order | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| C1 | `func_8009FE78`; the lifecycle's init | the block's word := 0 | – | – | – |
| C2 | `func_8009F308` (7: 4d) | the position | `CameraWorld::player_view_position(player)` (the view of the slot, then its position: two originals, one method), `bt_core`'s `yaw_towards_point` | the angle as the callee gives it | – |
| C3 | `func_8009FBE8` (no caller in the game) | the position | as C2, then `subtract`: the view's position minus the player's | [D] the output pointer is the second argument; no result | – |
| C4 | `func_8009F354` (`answers`) | flag `FALL_HANDLED` (0xF), the current state | nothing if the flag is set (result `NONE`); else the flag is set, then `form_data::falling_state` (its up-calls) | `NONE` also when the falling state is the current one; the flag is set before the look-up | flag 0 and 1; the look-up's state equal or not |
| C5 | `func_8009F3BC` (group 4's knockback) | – | – | a loop of fixed steps (the code's sixtieth): while the velocity is above 0 or the target is below the height, the time grows by a step, the height by velocity times step, the velocity by acceleration times step, in this order [R-4.5a]. **No stop, but the loop does not end** for an acceleration that never brings the height down (not negative) | accelerations below 0; heights at and one ulp around the target; a velocity of exactly 0 at the start |
| C6 | `func_8009FE58` (20: 4d) | – | `PlayerEffectsWorld::refresh_footsteps` | a wrapper | – |
| C7 | `bs_getTypeOfJump` (12) | flag 2 | `button_held` (the button 1), and only if held `move_ready` (`func_8008D370`); else/then flag 2; then `move_ready` (`func_8008D3B0`) | `FLAP_FLIP`; `JUMP` for flag 2; `TAKE_OFF`; else `JUMP` | each test on and off |
| C8 | `func_8009FF00` (the walk mode) | `Physics::horizontal_speed` | `form_data::speed_animation`; for `PairWalk` `PlayerStatesWorld::choose_walk_animation(player, speed)`, for `FirstPerson` `move_first_person(player, speed)` | the speed is read after the look-up, only if there is a function | the three answers |
| C9 | `func_8009FF44` (4d's walk chooser) | the animation block | – | the controller's animation is set and started only if it differs; then the update mode := 2, the duration range := two literals of the code, the speed range := the four arguments | the animation equal or not |
| C10 | `func_8009FFD8` (239) | animation, yaw, turn blocks | `PlayerAnimation::set_update_mode`, `Yaw::set_update_mode`, `TurnControl::set_mode`, then `MovementWorld::set_physics_mode` | this order; the animation's setter turns mode 1 into 4 while the block's +0x3C is not NULL (group 5's) | – |
| C11 | `func_800A0024` (4) | the control locks | `Player::face_point` only if a lock is on **and** it has a target | – | no lock; a lock without and with a target |
| C12 | `func_800A0064`; `func_800A00CC` (4d) | position; writes the ideal pitch, yaw, roll; the ideal yaw alone | `bt_core`'s `pitch_and_yaw_between_points(position, target)` | `A0064`: the ideal pitch := the negated pitch, the ideal yaw := the yaw, the ideal roll := 0, in this order; [D] K&R | – |
| C13 | `func_800A0110` (2: the talk and the timeout state) | the animation block's controller | `form_data::state_animation(Look)`; the controller's `set_index`, `set_duration` | both callers pass the player's own controller: the parameter goes [O5: narrowed, with the two callers as the evidence] | – |
| C14 | `func_800A0150` | – | `MusicWorld::fade_other_tracks` with two literals, `start_track(track)` | – | – |
| C15 | `func_800A0180` (10: the death states) | flag `DEATH_MUSIC_STARTED` (0x41) | `form_data::death_track`; `SessionWorld::in_replay_mode`; in the replay: `track_is_playing(track)`, and C14 if not. Else, only if the flag is clear: the flag is set, C14, `MusicWorld::stop_theme` | – | the four paths |
| C16 | `func_800A01F8` (2) | flag 0xF | nothing if the flag is set (the result is `state`). Else, each in turn and each overriding the result: `button_pressed` (button 8) → C7; `button_pressed` (9) → C18 on the ground; `button_held` (1) and then `wants(BeakBarge)` → `BEAK_BARGE`; `wants(EnterFirstPerson)` → `request_drone(Look)`; `Player::slip_requested` (P1-07) → `request_drone(Slide)` | every test runs whatever the earlier ones gave; a request stores the drone's `requested` also when a later test overrides the state | each test alone; the last two together |
| C17 | `func_800A02DC` (16) | the transformation; flags 0x19, 0x1A, 0xE, 0x10, 0x37, 0x38, 6, 7, 0x14; writes flag 0xF | `state` unchanged if not `Player::is_stable` (flag 0xF is then **not** cleared). Else in turn, each overriding: flag 0x19 → `request_drone(Transform)` (which clears the flag); 0x1A → `JIGGY_DANCE`; 0xE → `KAZOOIE_WADING_BOOTS` for Kazooie alone, else `WADING_BOOTS`; any of 0x10, 0x37, 0x38 (tested in this order, the first set ends the tests) → `TALON_TROT` unless Kazooie alone or the current state has `TALON_TROT`; 6 → `TIMEOUT`; 7 → `JIGGY_DANCE_HELD`; 0x14 → `TIMEOUT`. Then flag 0xF := 0 | – | each flag alone; Kazooie and another; stable or not |
| C18 | `func_800A055C` (5), `func_800A04F4` (1) | – | `PartyWorld::is_split_up`; split up: `move_ready` (`func_8008D568`) → `PACK_WHACK`, else `state`. Together, on the ground: `move_ready` (`func_8008D1B0`), and if ready `LifecycleWorld::is_dragon_kazooie` → `FLAMETHROWER` or `CLAW_SWIPE`; in the air: `move_ready` (`func_8008D694`) → `TWIRL`; else `state` | [D] `D1B0` and `D694` are called without arguments (the player is in the register) | each path |
| C19 | `func_800A042C` (8) | the ideal pitch := 0, applied; the ideal roll := 0, applied | – | this order | – |
| C20 | `func_800A046C` (10) | flags 7, 0xF, 6, 0x14 | nothing if flag 7 is clear. Else: flag 0xF is cleared if it is set and 6 and 0x14 are clear; flag 7 is cleared; `PlayerStatesWorld::jiggy_dance_cancel(player)`; `MusicWorld::start_track` with a literal | – | flag 7; the three others |

Exceptions: none to O6 (C3 returns the vector) or O7.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the block +0x12C (4 bytes) | unknown: the init clears it and no reader was found (a search of `src/` for the block's offset) | `StateHelpers { pub spare: u32 }` (T1): kept as a field because the init's store is all `func_8009FE78` does and the oracle compares it [O10 does not fit: the bytes follow from no other state] |
| `D_80119220` (48 bytes) | initialised data of the sparkle effect (`func_8009FC80`) | not this unit's (`subsystems::effects`) |

## 4. Types (ids T…)

```rust
/// T1. +0x12C, 4 bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StateHelpers { pub spare: u32 }
```

No other type. Constants the unit decides on (in group 2's `impl
PlayerFlagId` block, 4c §7; the full list with the answers' flags is
`answers.md` §8): `FALL_HANDLED` 0xF, `DEATH_MUSIC_STARTED` 0x41, and the
pending requests of C17. `MoveCheck`'s variants for `func_8008D370`,
`D3B0`, `D568`, `D694`, `D1B0` and the `Intent`s are group 2's (4c
§5.2.1); the buttons 1, 8 and 9 are `ControllerButton` values through
group 2's conversion from the layer's ids. Catalogue: `StateHelpers`
(origin: the block).

## 5. Functions (ids F…)

All fixed unless marked; world functions start `fn name<W: …>(world: &mut
W, player: PlayerSlot`.

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `func_8009F300` | – | dropped (size) | – |
| F2 | `func_8009FE78` | `StateHelpers::reset(&mut self)` | ported (init step) | C1 |
| F3 | `func_8009F308` | `yaw_to_view<W: PlayersState + CameraWorld>(…) -> f32` | ported | C2 |
| F4 | `func_8009FBE8` | `offset_from_view<W: PlayersState + CameraWorld>(…) -> Vec3`; no caller in the game (decomp `dd255b2`) | ported [O6] | C3 |
| F5 | `func_8009F354` | `fall_state<W: FormBounds>(…) -> PlayerStateId` | ported (4c's name) | C4 |
| F6 | `func_8009F3BC` | `fall_time(height: f32, target_height: f32, velocity: f32, acceleration: f32) -> f32` | ported (4c §5.4.1; the player is not read) | C5 |
| F7 | `func_8009FE58` | `PlayerEffectsWorld::refresh_footsteps` | merged with its callee (a wrapper; the alias is on group 5's function) | C6 |
| F8 | `bs_getTypeOfJump` | `jump_state<W: PlayersState + PlayerInputWorld>(…) -> PlayerStateId` | ported | C7 |
| F9 | `func_8009FF00` | `update_speed_animation<W: FormBounds + PlayerStatesWorld>(…)` | ported | C8 |
| F10 | `func_8009FF44` | `Player::start_walk_animation(&mut self, animation: i32, speed_low: f32, speed_high: f32, duration_slow: f32, duration_fast: f32)` (P for the four names) | ported (level 2) | C9 |
| F11 | `func_8009FFD8` | `set_modes<W: PlayersState + MovementWorld>(…, animation: PlayerAnimUpdateMode, yaw: YawUpdateMode, turn: TurnMode, physics: PlayerPhysicsMode)` | ported | C10 |
| F12 | `func_800A0024` | `Player::face_control_lock_target(&mut self)` | ported (level 2) | C11 |
| F13 | `func_800A0064` | `Player::face_point(&mut self, target: &Vec3)` | ported (level 2) | C12 |
| F14 | `func_800A00CC` | `Player::turn_to_point(&mut self, target: &Vec3)` | ported (level 2) | C12 |
| F15 | `func_800A0110` | `apply_look_animation<W: FormBounds>(…)` | ported | C13 |
| F16 | `func_800A0150` | `fn start_music_alone<W: MusicWorld>(world: &mut W, track: i32)` (private) | ported | C14 |
| F17 | `func_800A0180` | `play_death_music<W: PlayersState + SessionWorld + MusicWorld>(…)` | ported | C15 |
| F18 | `func_800A01F8` | `state_from_buttons<W: ButtonBounds>(…, state: PlayerStateId) -> PlayerStateId` | ported | C16 |
| F19 | `func_800A02DC` | `state_from_flags<W: DroneBounds>(…, state: PlayerStateId) -> PlayerStateId` | ported | C17 |
| F20 | `func_800A042C` | `Player::level_out(&mut self)` | ported (level 2) | C19 |
| F21 | `func_800A046C` | `cancel_held_jiggy_dance<W: PlayersState + PlayerStatesWorld + MusicWorld>(…)` | ported | C20 |
| F22 | `func_800A04F4`, `func_800A055C` | `attack_state<W: PlayersState + PartyWorld + PlayerInputWorld + LifecycleWorld>(…, state: PlayerStateId, in_air: bool) -> PlayerStateId` | merged: the two share the split-up branch and differ in the other, which `in_air` selects (4c's row) | C18 |

23 originals: 1 dropped, 1 merged with its callee, 2 merged into F22, 19
ported. `ButtonBounds` = `DroneBounds + PlayerInputWorld + PartyWorld`
(with `LifecycleWorld` from `FormBounds`). New in `StateMachineWorld` by
R-up, with the functions' names: `yaw_to_view`, `update_speed_animation`,
`apply_look_animation`, `play_death_music`, `cancel_held_jiggy_dance`
(`fall_state`, `jump_state`, `attack_state`, `state_from_buttons`,
`state_from_flags`, `set_modes` are 4c's). The level-2 items are called
directly.

`set_modes` is the one function of the group that every state family
calls (239 callers): four parameters of four types, so that no caller can
exchange two modes.

## 6. The cut

One file, `state_machine/helpers.rs`, in the order of §5: the block; the
view helpers; the decisions (F5, F8, F18, F19, F22); the modes and the
animation (F9 to F11, F15); the turning (F12 to F14, F20); the music
(F16, F17, F21). The `impl<W> Player<W>` block holds F10, F12 to F14 and
F20. No function is over 35 lines.

## 7. Idioms

- C16 and C17: a chain of `if` statements that each assign `state`, in
  the original's order; not an `else if` chain and not an early return:
  later tests must run (their up-calls are logged, and two of them store
  a request).
- C17's three flags: `flags.get(A) != 0 || flags.get(B) != 0 || …` reads
  as the original; they are block reads, so the short circuit is not
  observable.
- C5: `while 0.0 < velocity || target_height < height`, with the three
  updates in the original's order; no closed formula (R-4.5a).
- C4: read the flag, set it, then the look-up, then compare with
  `StateMachine::current`.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| flag 0xF | `FALL_HANDLED`: a decision of this frame has been taken; `state_from_flags` clears it |
| `func_800A02DC` / `func_800A01F8` | the state the **flags** / the **buttons** ask for (4c) |
| `func_800A0064` / `func_800A00CC` / `func_800A042C` | `face_point` (pitch, yaw, no roll) / `turn_to_point` (yaw alone) / `level_out` |
| `func_800A046C` | `cancel_held_jiggy_dance` (the pending request of flag 7 is dropped and the held jiggy's dance told) |
| `func_8009FF44`'s four floats | (P): they go to group 5's speed range; the names are that setter's |

## 9. For the specification and the adapter

- State: the roster with one player and the blocks each row reads; for
  F18, F19 and F5 also `form_data.md` §9's state.
- Stubs per row of §2, in that order; `"random_bool"` for `button_held`,
  `button_pressed`, `wants`, `move_ready`, `is_split_up`,
  `is_dragon_kazooie`, `in_replay_mode`, `track_is_playing`. Under
  `allow`: the block and player methods of other groups (`is_stable`,
  `slip_requested` (P1-07), the flags, the yaw's, pitch's and roll's
  setters, the animation's setters), `bt_core`, `request_drone` and the
  look-ups.
- C5: accelerations below 0 only (the loop's end); the specials of the
  row. C9: the controller of the animation block as a struct of the case.
- C10: `baphysics_set_type` is a stub (group 4's world function).
- C13: the candidate has no controller argument; the adapter checks that
  the case passes the player's own (the only form in the game).
- C2, C3: the view's position through one stub pair (the view object by
  I17, its position by an out-parameter) or, simpler, both originals as
  stubs in the order of the row.
- Unit tests: C16's "every test runs" with a fake world that counts the
  calls; C17 with flag 0xF kept when not stable.

## 10. Considered and rejected

- **`state_from_buttons` returning `Option<PlayerStateId>`:** the callers
  pass their own default in and take the result as it is (the original's
  shape is a fold over tests).
- **Two functions for `attack_state`:** 4c's row has one method with
  `in_air`; the bodies share half.
- **`set_modes` with a struct of four modes:** four typed parameters read
  better at 239 call sites than a struct literal.
- **A controller parameter for `apply_look_animation`:** it would be a
  borrow of the player beside the world (4c §5.1).
- **`fall_time` in closed form:** the loop's rounding is the behaviour
  (R-4.5a).

## 11. Open questions

`machine.md` §11: Q-4c3-1 (the bounds of F5, F18, F19, F15), Q-4c3-7
(the (P) names).

## 12. Checks

- [x] All 23 functions read in full (and the TU's other nine); each once
      in §5.
- [x] Stop points: none; C5's endless loop named. Wraps: none.
- [x] Thresholds: C5 (the two loop tests).
- [x] No pointer into a table. Flags: the player's flags stay bytes
      (4c T11).
- [x] No `&mut` output; F10 has five parameters.
- [x] Grep: `yaw_towards_point`, `pitch_and_yaw_between_points`,
      `subtract` (`bt_core::math`), `Music::fade_non_theme_tracks`,
      `is_track_playing`, `stop_theme` (`bt_audio::music`): used through
      `MusicWorld`.
- [x] Declarations compile (`workers/p4c/g3/src/decl.rs`).
- [ ] Not checked: the [D] rows C3, C12, C18 against the assembly; that
      no caller passes `fall_time` an acceleration that never ends the
      loop (one caller, group 4's).
