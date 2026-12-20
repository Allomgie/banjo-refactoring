# Plan: `kickball::{kicker, mayan::kicker, colosseum::kicker}` (from `ch/stoneballcontrol.c`, `ch/collballcontrol.c`: the kickers; decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `BIND_CONTROLLER` → `Message::POSSESSED` (1). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5c-7, unit 4 of 4. The group's conventions, flag views, messages,
the twins' comparison and the demand are §0 of `kickball.md`.

## 1. Summary

The computer kickers of both games (and, in the multiplayer match, the
kickers a second controller drives): a kicker chases the nearest ball,
picks an aim when it holds one (its own goal, another team's goal, a
slot), turns and kicks, waits, wanders, is knocked into a spin by a
burst, slides when it runs into another, and is kept inside the pitch.
40 originals of this unit: 30 are rows of the 19 functions of the shared
`kickball::kicker` (§0.2; with the 8 Colosseum rows of
`kickball_controllers.md` they are 38 originals), 8 are each game's own
(4 + 4), 2 descriptors. The update is two short functions over four
shared steps (Q-5c7-2). The draw is `kickball::draw_kicker`
(`kickball.md`).

## 2. Contract table

Shared (`kickball::kicker`, R-param over `&KickballGame` where a
literal differs). "Turn n" is `80102B2C` (stage F's turn step towards
`target_yaw` by n degrees), "facing n" `facing_target(n)`; `yaw_towards`
is 4a's [D] row (`80102D78`).

| C | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `80800040` (both TUs) | r skill | the speed table's row (`GameTables::kicker_speeds`, by `Game`) | none | – | – | skill 0 to 4 [O5: the code sets it, E rule outside the table] | – | – |
| C2 to C5 | `80800070`, `8080009C`, `808000C8`, `808000F4` (both) | – | C1 times the code's fraction (carry, slow, step; the brake step is the step) | none | – | – | – | – | – |
| C6 | `80800B4C` / `8080324C` (state) | w state, timer, `target_pitch` | `play_animation(state)`; then by the new state: `CHASE` and `controlled()` → the state number `CONTROLLED` written raw (no animation), timer 0; `KICK` → the kick phase (`target_pitch`) 0 | none | the state bits | – | states 1 to 12 | – | – |
| C7 | `80800D20` / `80800B5C` (knock) | w speed, turn | speed := slow; turn := `random_in(0.9, 1.1)` × 45, negated when `random_unit` below one half; C6(`SPIN`); kick request on | none | – | – | – | – | – |
| C8 | `808012E0` / `808010B8` | w the ids value, bit 24 | slot; `third_slot` when the slot is 2 | none | the ids value (9 bits) | – | slot 0 to 3 | – | – |
| C9 | `80801320` / `808010F8` | r the ids value | – | none | – | – | – | – | – |
| C10 | `808036C0` / `80803420` (message) | r/w history, bits 28..27 | `BIND_CONTROLLER` (0x01; sender: Bottles' revenge (`ch/evilspirit.c`, wave 6, 6-3); names settled with 6-3 (P4-09)) → `history.set_controller(controller_index())` (`func_800BD268`), reply 1; others 0 | none | – | – | – | – | – |
| C11 | `80803FF4` / `80803D54` [K&R] (goal pick) | – | stages 0 to 2: `chance(the game's chance of the stage)` → 0; then `random_int_in(1, 4)` until it differs from the current | none | – | – | – | – | – |
| C12 | `8080419C` / `80803EF4` [K&R] (aim at slot) | w target | a player slot → `player_position_of(slot)`; else the slot's kicker's position (`kicker_of`, `actor_of`) | none | – | – | non-player slots hold a kicker [O5: set by the controller] | – | – |
| C13 | `80804218` / `80803F70` (aim or wait) | r holding; w target, `target_yaw`, timer | holding the game's own-goal ball → `goal_point(slot)`; `target_yaw := yaw_towards(target)` [D]; not facing 16 → turn 16; else not facing 4 → turn 4; else timer := `random_in(10, 16)`, kick request on, C6(`CHASE`) | none | – | – | – | – | – |
| C14 | `80804810` / `8080451C` [K&R] (find ball) | r balls; w target, `target_yaw` | `find_nearest` of the game's three ball ids in the code's order, any state; the first kind's ball when `CARRIED` and not `within(100)`, or `OUT`, `SINKING`, `ROLLING` → `find_nearest(first id, that state)`, taken when `LOOSE` or `ROLLING`; a `CARRIED` ball: the difference of its yaw and the yaw towards its point (`normalize_degrees`): below 90 or above 270 → ±65 and its speed over the code's 150; else over 350 when above 10; at least 25; below 30 → `target_yaw := yaw_towards` [D], not facing 45 but facing 90 and `random_unit` below 0.8 → C6(`KICK`); target := ball + `set_xz_direction_keep_y(angle, speed)`; else target := ball | none | – | – | – | – | – |
| C15 | `80804B60` / `8080486C` (steer) | r/w yaw, speed, step, position | not `CONTROLLED`: `target_yaw := yaw_towards(target)` [D]; not facing 240 → C17 else C16; turn 16 or 4 by facing; `CONTROLLED`: turn 32, 16 or 4; holding and the carry speed below the speed → the carry speed; step := `set_xz_direction_keep_y(yaw, speed × frame time)`; position + step; the game's push; yaw `normalize_degrees` | none | – | – | – | the push as `fn` (I1) | the sum into a third vector (§0.2 (c)) |
| C16 | `80804D40` / `80804A48` [K&R] | r/w speed | below top → + step, else top | none | – | – | – | – | – |
| C17 | `80804DA0` / `80804AA8` [K&R] | r/w speed | above slow → − brake step | none | – | – | – | – | – |
| C18 | `808047E8` / `808044F4` (on-remove) | w history | the history taken out of the block and dropped (`ButtonHistory::free`, `func_800BD09C`) | none | – | – | – | – | – |
| C19 | `80800BCC` / `808032CC` (wander) | w target, speed, turn | the angle: yaw (or `yaw_towards(point)` [D]) + `random_in(110, 250)`; target := position + `set_xz_direction_keep_y(angle, 500)` from the code's zero vector; speed slow; target x and z clamped to ±720; turn := `random_in(0.25, 1)`; C6(`WANDER`) | none | – | – | – | – | – |

The update's steps (no originals of their own; the statements of both
updates): K-S1 `begin_update` (`history.update(world.input())`
(`func_800BD2D0`; the input state is `EngineWorld::input`), the footstep
cooldown −= frame time); K-S2 `state_step` (the arms below but `CHASE`'s head);
K-S3 `chase_rest`; K-S4 `end_update` (`keep_inside(previous)` moved the
kicker → in `KICK` C6(`CHASE`), else not controlled → C19(none); not
moved → previous := position).

The arms of K-S2 (each arm's calls in the C's order):

- `CONTROLLED`: step y 0; speed := `stick_speed`, then
  `remap_clamped(speed, 0, 1, 0, carry or top by holding)`; holding and
  `history.just_released(ControllerButton::Z)` (`func_800BCFC4`, button
  1) → timer := `remap_clamped(history.state_duration(Z, 1)`
  (`func_800BCD78`) `× frame time, 0, 1, 450, 900)`, kick request on;
  C15; `animate_walk(slow, top)`; `history.just_pressed(ControllerButton::B)`
  (`func_800BD030`, button 9) → C6(`KICK`).
- `KICK`: phase 0: `has_passed(0.3077)` → the animation's playback
  "once" (stage F), phase 1, speed 1050, `spawn_dust_cloud` (ROM script);
  else phase += frame time, past 2.5 or speed below 150 → C6(`CHASE`),
  speed slow, else speed × 0.9; step y 0; step along the yaw; position +
  step; controlled → `stick_speed` (result unused), not facing 8 → turn 8;
  the game's push.
- `SLIDE`: as `KICK`'s second half along `target_yaw`, without the push.
- `CHASE` (K-S3 after the game's head): C14 none → C6(`RETURN`); holding
  → `random_unit` below 0.95: C6(`AIM`), else turn := `random_in(0,
  2.5)`, C6(`WAIT`); C15; `animate_walk`.
- `RETURN`: `start_point(slot)`; C15; `animate_walk`; C14 → C6(`CHASE`);
  `is_point_in_sphere(position, 50, target)` → C6(`FACE`).
- `FACE`: C14 → C6(`CHASE`); `face_target`; `animate_walk`.
- `WAIT`: turn > 0 → −= frame time, else C6(`AIM`); not holding →
  C6(`RETURN`); target := start point + `set_xz_direction_keep_y(start_yaw,
  250)`; `within(100)` or holding `BURSTING` → C6(`AIM`); C15;
  `animate_walk`.
- `AIM`: the game's pick-aim, C13, C6(`TURN_AND_KICK`).
- `TURN_AND_KICK`: holding → C13, else C6(`CHASE`).
- `WANDER`: turn > 0 → −= frame time, else C6(`CHASE`); C15;
  `animate_walk`.
- `SPIN`: timer 0; yaw += turn; kick request off; |turn| > 1 → turn ×
  0.95, else C6(`CHASE`), turn 0.
- Every other state: nothing (Q-5-9).

Mayan (`kickball::mayan::kicker`) and Colosseum
(`kickball::colosseum::kicker`):

| C | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C20 | `80803724` / `80803484` (update) | everything of the kicker | K-S1; `CHASE`'s head: controlled → Mayan: the state number `CONTROLLED` written raw, Colosseum: C6(`CONTROLLED`); timer 0; then K-S3; other states K-S2; K-S4 | none | the Mayan's state bits | – | – | – | – |
| C21 | `808040B8` / `80803E18` (pick aim) | r holding, stage | by the held kind: the own-goal kind → `goal_point(slot)`; `BURSTING` → C12(C11(slot, stage)); the other → `goal_point(C11(slot, stage))`; none → nothing. Mayan: stage of the controller's block, own goal `SCORING`; Colosseum: the kicker's skill (its stage), own goal `PENALTY` [Mayan D: declared `int`, returns nothing; no caller reads it] | none | – | – | – | – | – |
| C22 | `80804304` / `8080405C` (push others) | r/w both positions, speeds, states | per other slot below the team count: its position (kicker or `player_position_of`); `is_point_in_sphere(own, 90, other)`: own speed = `length(step)`, the other's step = frame time × `length` of `velocity_of` or its step; Mayan below, Colosseum at most the own speed → player: `separate(own, copy, 60)`, `place(player, copy)`, own `KICK` → `push_from(player, 3, own)`; kicker: `separate(own, its position, 60)`, own `KICK` → its timer 1.5, its kick request on, its C6(`SLIDE`), its speed own × 0.75, its `target_yaw` towards it [D], own speed × 0.5; else `separate(copy, own, 60)`, `random_unit` below one half and holding nothing → C19(copy); a player whose `attack_on(player, own marker)` is 2 → `target_yaw := lower::yaw_towards(player, own)`, C6(`SLIDE`), speed := the other's step × 0.75 / frame time; own timer 1.5, kick request on | none | – | – | slot 0 to 3 | – | the impulse vector both compute before `push_from` (unused) |
| C23 | `808046C4` / `80804420` (first update) | w bits 31, 29, 28..27, scale, block 0 | `started` on; scale 0.5; `set_collidable(true)`; skill: Mayan by `current_map` (five maps → 0 to 4, other maps leave 0), Colosseum `stage_of_map`; the multiplayer map (Mayan) or stage (Colosseum) and slot below `player_count` → `controlled` on, `controller_index` := slot; then (every kicker) history := `ButtonHistory::new(2)` (`func_800BD0DC`), `set_controller(slot)` (`func_800BD268`, the ids value), `set_mode(HistoryMode::Live)` (`func_800BD28C`, mode 2) (P2-30) | none | – | – | – | – | – |
| C24 | `entrypoint_5` (both) | – | descriptor (K2): update C20, draw `draw_kicker`, on-remove C18's hook, first update C23, message C10's hook | – | – | – | – | registry row | – |

## 3. State

Data block 0 is `KickerState` (T-K1 [fixed, R-block]: the input
history as a value, `Option<ButtonHistory>` (4c's `bt_input::mapping`,
P2-30): `None` in the zeroed block, `Some` from C23 on; the C's word
holds a heap pointer, so a use before C23 is a null read and panics
`"kicker: input history used before the first update"`; the footstep
cooldown, the previous position, the skill); the
local block is `Motion` (`kickball.md` T8: target, speed, step, turn);
`timer` (T25) is the kick strength, `target_pitch` the kick phase,
`target_yaw` the steering yaw. No `Content` state.

## 4. Types

`kicker::states` (T-K2 [fixed, Q-5-9]: `RETURN` 1 to `SLIDE` 12 as
`AnimationIndex` constants); `KickerState`; `KickerSteps<W>` (T-K3
[preferred, Q-5c7-2]: the game's pick-aim and push); the views
`started`, `controlled`, `controller_index`, `kick_requested`,
`third_slot` (Q-5c6-7 (a) over Q-5c7-4's accessors and `kind_latch`).

## 5. Functions

| F | Original | Rust | Status | C | Decision |
|---|---|---|---|---|---|
| K-F1 to K-F5 | `func_80800040…808000F4` of both TUs | `kicker::{top_speed, carry_speed, slow_speed, speed_step, brake_step}` | merged | C1 to C5 | fixed |
| K-F6 | `func_80800B4C_chstoneballcontrol`, `func_8080324C_chcollballcontrol` | `kicker::set_state` | merged | C6 | fixed |
| K-F7 | `func_80800D20_…`, `func_80800B5C_…` | `kicker::knock` | merged | C7 | fixed |
| K-F8 | `func_808012E0_…`, `func_808010B8_…` | `kicker::set_slot` | merged | C8 | fixed |
| K-F9 | `func_80801320_…`, `func_808010F8_…` | `kicker::slot_of` | merged | C9 | fixed |
| K-F10 | `func_808036C0_…`, `func_80803420_…` | `kicker::on_message` | merged | C10 | fixed |
| K-F11 | `func_80803FF4_…`, `func_80803D54_…` | `kicker::pick_goal` | merged (R-param: the chances) | C11 | preferred (Q-5c7-1) |
| K-F12 | `func_8080419C_…`, `func_80803EF4_…` | `kicker::aim_at_slot` | merged | C12 | fixed |
| K-F13 | `func_80804218_…`, `func_80803F70_…` | `kicker::aim_or_wait` | merged (R-param: the own-goal kind) | C13 | preferred |
| K-F14 | `func_80804810_…`, `func_8080451C_…` | `kicker::find_ball -> bool` | merged (R-param: the ids) | C14 | preferred |
| K-F15 | `func_80804B60_…`, `func_8080486C_…` | `kicker::steer` | merged | C15 | fixed |
| K-F16 | `func_80804D40_…`, `func_80804A48_…` | `kicker::accelerate` | merged | C16 | fixed |
| K-F17 | `func_80804DA0_…`, `func_80804AA8_…` | `kicker::brake` | merged | C17 | fixed |
| K-F18 | `func_808047E8_…`, `func_808044F4_…` | `kicker::on_remove` | merged | C18 | fixed |
| K-F19 | `func_80800BCC_…`, `func_808032CC_…` | `kicker::wander` | merged (§0.2 (c)) | C19 | fixed |
| K-S1 to K-S4 | – | `kicker::{begin_update, state_step, chase_rest, end_update}` | steps (R-lib) | C20 | preferred (Q-5c7-2) |
| MK-F1, CK-F1 | `func_80803724_…`, `func_80803484_…` | `{mayan,colosseum}::kicker::update` | ported | C20 | fixed |
| MK-F2, CK-F2 | `func_808040B8_…`, `func_80803E18_…` | `…::pick_aim` | ported | C21 | fixed |
| MK-F3, CK-F3 | `func_80804304_…`, `func_8080405C_…` | `…::push_others` | ported | C22 | fixed |
| MK-F4, CK-F4 | `func_808046C4_…`, `func_80804420_…` | `…::first_update` | ported | C23 | fixed |
| MK-F5, CK-F5 | `chstoneballcontrol_entrypoint_5`, `chcollballcontrol_entrypoint_5` | `…::kicker_entry`, `kicker_info` | ported | C24 | fixed |

(`…` as in `kickball_balls.md`.) Rows of this unit: Mayan 24 (K-F1 to
K-F19, MK-F1 to MK-F5), Colosseum 16 (K-F6, K-F10 to K-F19, CK-F1 to
CK-F5); the Colosseum's K-F1 to K-F5, K-F7 to K-F9 are rows of
`kickball_controllers.md`. Bundle: `KickerWorld` = `ControllerWorld`
(the history's input from `EngineWorld::input`; no `ReaderWorld`, P2-30).

## 6. Cut

`kickball/kicker.rs` (K-F1 to K-F19, K-S1 to K-S4, `states`,
`KickerState`, views; about 260 lines), `kickball/mayan/kicker.rs` and
`kickball/colosseum/kicker.rs` (four functions and the descriptor; about
110 each).

## 7. Idioms

- I1 [preferred, Q-5c7-1]: the game's push (`steer`) and the pick-aim
  and push of `KickerSteps` are `fn` arguments; the thin hooks pass
  `&mayan::GAME` or `&colosseum::GAME`.
- I2 [fixed]: the controller is `actor_of(partner)`, read once in K-S1's
  caller and looked up again after a call that can change the world
  (D-27).
- I3 [fixed]: `separate` on two positions of the world reads both,
  calls, writes both back (K5); on a local copy only the own one is
  written back (C22's second branch).
- I4 [fixed]: the Mayan's raw write of `CONTROLLED` stays a raw write
  (no animation): the update's head is per game.

## 8. Names

`kicker`, `skill`, `slot`, `chase`, `aim`, `wander`, `knock`, `steer`,
`push_others`, `kick_requested` (bit 20), `controlled`,
`controller_index`; the states as in §4.

## 9. Spec / adapter

- Each arm of K-S2 with a kicker, its controller (team count, slots,
  holding), a ball actor for C14, the history in the block (the adapter
  maps the C's heap object to `ButtonHistory`), the random
  calls (sequences), `find_nearest`, the player calls.
- C22 with a kicker slot and a player slot, both speed orders, both games
  (the compare differs).
- DEVIATIONS rows: none beyond the speed table's E-rule panic.

## 10. Rejected

- The two updates as one function with the game's flag (Q-5c7-2 (c)).
- `pick_aim` and `push_others` merged: the held kinds swap and the
  compare differs (copies that differ).
- `find_ball` returning the ball (`Option<ActorIndex>`): no caller reads
  more than found or not.
- A `ReaderWorld` with a `ButtonReader` handle in the block (Q-5c7-10
  (a), the planner's choice): rejected by P2-30; the block holds 4c's
  `ButtonHistory` value.

## 11. Open questions

- **Q-5c7-10 (DEMAND on 4c, D5).** The kickers keep an input reader
  (`func_800BD0DC` and its seven siblings) in their block: 4c's
  `ButtonHistory` (D-20) is a value. Options: (a) a `ReaderWorld` with a
  `ButtonReader` handle the block keeps (the C's form; 4c adds the
  allocation); (b) the block holds a `ButtonHistory` value and the calls
  are its methods (no handle; the block's layout is the port's). Planned
  (a), recommended (a) provisionally: the reader's mode and depth
  (`new_reader(2)`, `set_reader_mode(2)`) are 4c's to model.
  **Answered (2026-12-12, P2-30):** against the planner, (b): the block
  holds a `ButtonHistory` value (`ButtonHistory::new(2)`), the calls are
  its methods, no `ReaderWorld` handle.

## 12. Checks

- [x] 40 rows (24 + 16) plus the 8 Colosseum rows planned here; every
      alias on its function (`cargo check`: `src/kickball/kicker.rs`,
      `mayan/kicker.rs`, `colosseum/kicker.rs`).
- [x] No stop points (no float-to-integer conversion in the unit).
- [x] [D] marks: C13, C14, C15, C19, C22 (`yaw_towards`), C21 (the Mayan's
      missing return value).
