# Plan: `actors::player::input::conditions`, the move checks and the player's situation (from `core2/1E66990.c`, 60 functions `func_8008D0A0` to `func_8008E454`; decomp `dd255b2`)

Read `lifecycle.md` §0 first (the group's cut, the questions Q-4c2-…).

## 1. Summary

Sixty predicates. About half say whether a move may start now (an
ability learned, the pair together, a flag clear, the medium right); the
rest describe the player's situation (stable, in water, falling far,
about to land, on a hazard floor, in shoes, facing a target, in a map
section). The intents (input.md) and about 70 states call them.

Shape: free functions over the world (`fn f<W: ConditionBounds>(world,
player) -> bool`) where a check asks another block or the world; the
`Player<W>` methods the interface fixes (§5.4.1) for the ones that read
the player's blocks only. The interface's `PlayerInputWorld::{move_ready,
can_rejoin, may_move, faces_away_from, aims_at}` are items of this unit.

## 2. Contract (ids C…)

No stop point. Wraps: C12 (the angle conversions, `as u16`, wrapping
subtraction). No random draw. Every row: the tests in the original's
order with C's short-circuit; the result `bool` unless said.

| Id | Original(s), callers | Calls (in order) | Raw values | Domain, specials |
|---|---|---|---|---|
| C1 | `func_8008D0A0` (barge), `D14C` (buster), `D694` (roll), `D8E4` (trot), `D924` (no caller), `D964` (wonderwing) | `ability_learned(id)`, then `pair_together` | the ids 0, 2, 0xC, 0x10, 0x10, 0x12 | learned or not; party mode 1 and 2 |
| C2 | `func_8008D1B0` (4), `D370` (8), `D544` (0xA), `D6D4` (0xD, no caller) | `ability_learned` | – | – |
| C3 | `func_8008D750` | ability 0xE, then together | – | – |
| C4 | `func_8008D18C`, `D1F0` (no caller) | `ability_learned(3)`, `(5)`; the answer dropped | **D**: `void` | – |
| C5 | `func_8008D0E0` (beak bomb) | ability 1, flag 0x39 clear, together or the transformation 0xB | – | each |
| C6 | `func_8008D214` (dive) | ability 0xF, 4c-4's water surface minus the floor > 100 | the difference as the original | 100 exactly, ±1 ulp |
| C7 | `func_8008D280` (eggs) | ability 6, game flag 0x6B6 clear, not (transformation 1 or 0xA and party mode not 1) | – | each |
| C8 | `func_8008D304` (air flap) | flags 0x12 and 5 clear, ability 7, together | – | each |
| C9 | `func_8008D3B0` (take-off) | flag 1, ability 9, `has_transformation_in(0x401)` | – | each |
| C10 | `func_8008D40C` (`can_rejoin`; 2 callers) | party mode 2 and both apart (`_plsu_entrypoint_2`); then C30 (busy) → false; swap running → false; the state 0xB9 or 0xBA → false; the duo's partner; stable and the partner stable (api `func_800F6C5C`); api `func_800F6774(main)`; the two positions; the squared distance (`func_800EEB40`) < 8100 | – | the squared distance 8100 ±1 ulp; each refusal |
| C11 | `func_8008D568` (pack whack), `D5C4` (rap) | ability 0x29 with flags 5 and 0x12 clear; flags 5 and 0x12 clear, ability 0xB, together | – | each |
| C12 | `func_8008DAE8` (`faces_away_from`; api, 4c-6, T-rex ×2) | the position, the yaw to the target (`func_800F1E6C`), the player's yaw (`func_80090010`) | each yaw times 65536/360 converted to `u16` (float → int → low 16 bits), the difference wrapping in `u16`, `abs(0x8000 - difference)` as a float compared with `tolerance × 65536/360` | yaw 0, 180, 359.99, 360; the tolerance 60 and 90 at the band's edge |
| C13 | `func_8008DC90` (`aims_at`; 4c-6) | the position, the main camera's angles (api `func_8008FF40`), the angles to the target (`func_800F18FC`), `func_800F20BC` twice (pitch, yaw) | the tolerance arrives in a2 as the bits of a float (the caller passes 90.0; `func_800F20BC`'s third float argument is in a2 under o32): it is an `f32` (Q-4c2-3) | the band ±1 ulp |
| C14 | `func_8008D630` (`Player::may_be_squashed`; group 3) | flags 0x14, 0x19 clear, state ≠ 0x56 | – | – |
| C15 | `func_8008D714` | the duo's byte 1 (`_baduo_entrypoint_3`), together | – | – |
| C16 | `func_8008D790` (`ba/duo` and the states of the pair) | the duo's byte 2, not in shoes, stable, no screen effect (`func_800C954C`), no cutscene, not `input_frozen`, not locked, flag 0x34 clear | – | each refusal |
| C17 | `func_8008D850` (talon torpedo) | ability 0x1E, together, not the first person's control mode 5 (`_bafpctrl_entrypoint_5`); map 0x117 with the position's z < -6130 → false | – | z at the bound ±1 ulp |
| C18 | `func_8008D9A4` (enter first person) | `first_person_camera_mode` ≠ 3, `first_person_allowed`, stable or in water | – | each |
| C19 | `func_8008DA24` (grip grab) | ability 0x14, the vertical velocity < 100, 4c-4's contact 0 (`func_800A0FCC`), 4c-4's `func_800976DC` | – | 100 ±1 ulp |
| C20 | `func_8008DAA8` (`is_controlled`; 11 callers) | party `is_controlled(slot)` (`func_800F65D0`) | **D**: `void`; the assembly hands v0 through | – |
| C21 | `func_8008DAC8` (no caller) | `cutscene_playing` | **D**: as C20 | – |
| C22 | `func_8008DD04` (`Player::is_falling_far`; 44 callers) | the height, 4c-4's floor height; above by more than 60: not stable | **D**: no `return` when not above; the assembly gives false | 60 ±1 ulp |
| C23 | `func_8008DD70` (`Player::in_first_person_class`), `DE74` (`in_trait_4000_state`) | `StateMachine::current_is(5)`; `state_has(current, 0x4000)` (K&R: the player passes through) | **D**: `void`, the callee's v0 (matched C: no other instruction) | – |
| C24 | `func_8008DD90` (`Player::ignores_hits`) | the trait 0x10 → true; the trait 8 → the drone's mode answer (`_badrone_entrypoint_1`, `Drone::mode_property` read through the `&FormData` argument; Q-4c3-2) is 0 | – | each |
| C25 | `func_8008DDEC` (`Player::within`) | the position, `func_800F0064(point, position, radius)` | **D**: `void`; hands the callee's v0 through | – |
| C26 | `func_8008DE24` | 4c-4's `floor_material_is(0xE00)` | **D**: `void`, the callee's v0 | – |
| C27 | `func_8008DE44` | – | returns 0 | – |
| C28 | `func_8008DE50` (K&R), `E1A0` | 4c-4's `surface_kind` = 3, = 0x18 | the K&R call passes the player in a0 | – |
| C29 | `func_8008DEA4` (`Player::at_height_of`) | the position | `point.y - t <= y && y <= point.y + t` | both edges ±1 ulp |
| C30 | `func_8008E0C8` (busy backpack, K&R) | `_bapackctrl_entrypoint_1` (4c-5) | **D**: `void`, the callee's v0 | – |
| C31 | `func_8008DF18` | state timer 6 running, or `slip() == 1.0` and the floor flag 0x40 | – | slip 1.0 and just below |
| C32 | `func_8008DF8C` (`Player::about_to_land`) | stable → true; the floor normal's y in [0, 0.35) → false; falling (velocity < 0) and height above the floor < `max_height as f32` | – | 0.35, 0 ±1 ulp; the height at the bound |
| C33 | `player_isStable` (`Player::is_stable`; ~150 callers) | 4c-4's contact, the vertical velocity < 0 | – | velocity 0, -0.0 |
| C34 | `func_8008E0E8` | party mode 2 and not C30 | – | – |
| C35 | `func_8008E124` (`Player::is_locked`) | `ControlLocks` not empty (`func_8009CC68`) | – | – |
| C36 | `func_8008E148` (`Player::slip_requested`, the interface's `first_person_requested` renamed: P1-07) | state timer 5 running or `slip() == 1.0` | – | – |
| C37 | `func_8008E1C4` (`Player::on_hazard_floor`) | (floor 0x10 and flag 3 clear) or (floor 0x40 and flag 4 clear), both computed | – | each |
| C38 | `func_8008E23C` (`pair_apart`) | party mode 2 | the player unused | – |
| C39 | `func_8008E260` | `is_stable` (K&R: the player passes through) → false; else the fall damage (vitals) not 0 | the damage's kind output is overwritten by the damage (one local in the C); only the damage counts | – |
| C40 | `func_8008E2AC` (no caller) | the state (K&R) in {0x2B, 0x2C, 0x2D, 0x2E, 0x30, 0x39, 0x4C} | – | – |
| C41 | `func_8008E300` | `abs(func_800F1DCC(ideal yaw, yaw)) > 135` | – | 135 ±1 ulp |
| C42 | `player_inWater`, `func_8008E37C` (`Player::in_water`, `water_byte_1`) | 4c-4's water bytes (`func_800A0FD8`, `func_800A0FE4`) | `E37C` **D**: `void`, the byte through v0; both hand the byte out | – |
| C43 | `func_8008E39C` (`Player::wears_shoes`), `E3E8`, `E40C` (K&R), `E430` (K&R) | the shoes' mode (`_bashoes_entrypoint_1`) not 0, 1, 2; = 3, 4, 5 | – | modes 0 to 5 |
| C44 | `func_8008E454` | a cutscene and the scene streaming sections: the map section at the position + 1 ≠ 0; else true | – | section -1 and 0 |

Exceptions: none to O6 or O7. Every "D" row is planned returning the
callee's answer (PORTING_GUIDE §6.5); the assembly was read for C20, C21,
C22, C25 and C23's `DE74`; the others are matched C whose last
instruction is the call.

## 3. State (ids T…)

None of its own.

## 4. Types (ids T…)

- **T1 [preferred]** `ConditionBounds`. `MoveCheck` (`traits.rs`, the
  interface's enum completed: `StandingPeck`, `FlapFlip`, `TakeOff`,
  `PackWhack`, `Roll`) [O2].

## 5. Functions (ids F…)

| Id | Original(s) | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `func_8008D0A0`, `D14C`, `D694`, `D8E4`, `D924`, `D964` | `learned_and_together(world, player, ability)` | merged (6) | C1 | preferred |
| F2 | `func_8008D1B0`, `D370`, `D544`, `D6D4` | `learned(world, ability)` | merged (4) | C2 | preferred |
| F3 | `func_8008D750` | `learned_and_together(.., WADING_BOOTS)` | merged | C3 | preferred |
| F4 | `func_8008D18C`, `D1F0` | `ask_ability_unused(world, ability)` | merged (2) | C4 | fixed |
| F5 | `func_8008D0E0` | `can_beak_bomb` | ported | C5 | fixed |
| F6 | `func_8008D214` | `can_dive` | ported | C6 | fixed |
| F7 | `func_8008D280` | `can_use_eggs` | ported | C7 | fixed |
| F8 | `func_8008D304` | `can_air_flap` | ported | C8 | fixed |
| F9 | `func_8008D3B0` | `can_take_off` | ported | C9 | fixed |
| F10 | `func_8008D40C` | `can_rejoin` | ported | C10 | fixed |
| F11 | `func_8008D568`, `D5C4` | `can_pack_whack`, `can_rat_a_tat_rap` | ported | C11 | fixed |
| F12 | `func_8008DAE8` | `faces_away_from` | ported | C12 | fixed |
| F13 | `func_8008DC90` | `aims_at(world, player, target, tolerance: f32)`; the interface's `PlayerInputWorld::aims_at(.., tolerance: f32)` is this item (P2-63; the callers pass the float, the stub logs its bits) | ported | C13 | fixed |
| F14 | `func_8008D630` | `Player::may_be_squashed` | ported | C14 | fixed |
| F15 | `func_8008D714` | `duo_meeting_and_together` | ported | C15 | fixed |
| F16 | `func_8008D790` | `ready_for_duo` | ported | C16 | fixed |
| F17 | `func_8008D850` | `can_talon_torpedo` | ported | C17 | fixed |
| F18 | `func_8008D9A4` | `can_enter_first_person` | ported | C18 | fixed |
| F19 | `func_8008DA24` | `can_grip_grab` | ported | C19 | fixed |
| F20 | `func_8008DAA8` | `is_controlled` | ported | C20 | fixed |
| F21 | `func_8008DAC8` | `in_cutscene` | ported | C21 | fixed |
| F22 | `func_8008DD04` | `Player::is_falling_far` | ported | C22 | fixed |
| F23 | `func_8008DD70`, `DE74` | `Player::in_first_person_class`, `in_trait_4000_state` | ported | C23 | fixed |
| F24 | `func_8008DD90` | `Player::ignores_hits(&self, table: &[StateRow], data: &FormData) -> bool` (the parameter `data` for the drone's mode table: Q-4c3-2, APPLY_DECISIONS #3) | ported | C24 | fixed |
| F25 | `func_8008DDEC` | `Player::within` | ported | C25 | fixed |
| F26 | `func_8008DE24` | `on_material_e00` | ported | C26 | fixed |
| F27 | `func_8008DE44` | `never(player)` | ported | C27 | fixed |
| F28 | `func_8008DE50`, `E1A0` | `on_surface_kind(world, player, kind)` | merged (2) | C28 | preferred |
| F29 | `func_8008DEA4` | `Player::at_height_of` | ported | C29 | fixed |
| F30 | `func_8008E0C8` | `backpack_busy` | ported | C30 | fixed |
| F31 | `func_8008DF18` | `sliding_on_steep` | ported | C31 | fixed |
| F32 | `func_8008DF8C` | `Player::about_to_land` | ported | C32 | fixed |
| F33 | `player_isStable` | `Player::is_stable` | ported | C33 | fixed |
| F34 | `func_8008E0E8` | `apart_and_backpack_free` | ported | C34 | fixed |
| F35 | `func_8008E124`, `E148`, `E1C4` | `Player::{is_locked, slip_requested, on_hazard_floor}` (P1-07: S1, S2, S3 take a slide request on `E148`) | ported | C35–C37 | fixed |
| F36 | `func_8008E23C` | `pair_apart` | ported | C38 | fixed |
| F37 | `func_8008E260` | `will_take_fall_damage` | ported | C39 | fixed |
| F38 | `func_8008E2AC` | `in_hold_state` | ported | C40 | fixed |
| F39 | `func_8008E300` | `turning_round` | ported | C41 | fixed |
| F40 | `player_inWater`, `func_8008E37C` | `Player::{in_water, water_byte_1}` | ported | C42 | fixed |
| F41 | `func_8008E39C` | `Player::wears_shoes` | ported | C43 | fixed |
| F42 | `func_8008E3E8`, `E40C`, `E430` | `shoes_mode_is(world, player, mode)` | merged (3) | C43 | preferred |
| F43 | `func_8008E454` | `may_move` (the interface's name and **D**: every path returns, checked) | ported | C44 | fixed |
| F44 | (the interface's dispatch) | `move_ready(world, player, MoveCheck)` | new (the trait's door) | – | fixed |

F1–F43 cover the 60 originals once each (checked against the mapping's
list); F44 is the interface's dispatch.

The merges F1–F4, F28, F42 keep each original's name as a doc alias; the
stub of a merged function's callers is unchanged (they call the callee's
items, not the merged predicate) (preferred: the porter may keep one
function per original instead).

## 6. The cut

One file `input/conditions.rs`. Nothing long.

## 7. Idioms

- C12: the yaw arithmetic is in 16-bit angles with wrapping: `as i32 as
  u16` and `wrapping_sub`; the comparison is between floats.
- C39: the C passes the address of the result as the kind's output and
  then overwrites it with the damage; the Rust takes the damage of the
  pair (vitals' `fall_damage` returns both).
- C33: "stable" is the contact byte and a falling (negative) vertical
  velocity, as the original; not a "standing still" test.

## 8. Names (ids N…)

- **N1** the move checks by their move (`can_*`); the interface's names
  for `may_move`, `can_rejoin`, `faces_away_from`, `aims_at` and the
  `Player` methods.
- **N2** `learned_and_together`, `learned`, `pair_apart`, `pair_together`
  (common), `backpack_busy`, `apart_and_backpack_free`, `sliding_on_steep`,
  `turning_round`, `in_hold_state`, `on_material_e00`, `on_surface_kind`,
  `ready_for_duo`, `will_take_fall_damage` (P where the states' planners
  may know better: `in_hold_state`, `on_material_e00`,
  `duo_meeting_and_together`).

## 9. For the specification and the adapter

- Each row's refusals one by one (the stubs' answers fixed per case);
  the float bands of C6, C10, C12, C13, C17, C19, C22, C29, C31, C32, C41.
- C12: target yaws giving `u16` differences 0, 0x7FFF, 0x8000, 0xFFFF.
- C13: the stub log of `func_800F20BC` shows the tolerance as a float.

## 10. Considered and rejected

- One function per original for the 17 ability checks: kept possible
  (preferred decision), not required.
- `aims_at(.., tolerance: i32)` as the interface: the bits of a float
  travel; an `i32` would be the bit pattern (Q-4c2-3; the interface now
  says `f32`, P2-63).
- `first_person_requested` for `func_8008E148`: the readers take it as a
  slide request (P1-07).

## 11. Open questions (ids Q…)

Q-4c2-3 (§0.4). Q-4c2-12 (names N2). Answered (2026-11-18): Q-4c2-3 by
P2-63 (`tolerance: f32`), Q-4c2-12 by P2-82 (the names stay (P)).

## 12. Checks

- [x] C read in full; the 60 functions appear once.
- [x] Stop points (none), wraps (C12) filled.
- [x] Specials in §9.
- [x] O2 cited; no output pointer (O6) left.
- [x] No duplicate type.
- [x] Declarations compile.
- [ ] Not checked: the assembly of `E37C`, `DE24`, `DD70`, `E0C8`
  (matched C; their last instruction is the call by the C).
