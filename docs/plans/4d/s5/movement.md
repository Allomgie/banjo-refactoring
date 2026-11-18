# Plan: `player::states::first_person::movement` (from `overlays/bs/firstp.c`, decomp `dd255b2`)

Group S5, unit 5 of 6. Progress note, group decisions and group questions:
`first_person.md`. Declarations: `workers/p4d/s5/src/first_person/movement.rs`.

## 1. Summary

The first-person mover: four modes (plain, held, strafe, orbit) set the
gravity and the physics type (0, 0x10, 0x11); E27 (called by 4c-4's
physics for the types 0x10 and 0x11) steps the strafe or the orbit and
the velocity relative to the facing; the walk targets come from the
trends and the profile; integrators (a ramp, a braking and an
accelerating arc segment, a spring travel, a carry halving) serve the
pitch, the yaw and the strafe; three walk zones choose and pace the walk
loop and the footsteps. E25 paces both animations from a speed. 30
functions, 599 lines of C.

## 2. Contract (ids C) [fixed]

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `_24B0`, `_2534`, `_2560`, `_2594` | ROM rows | – | none | – | none | character 1..6 (0: G-2) | O14 | – |
| C2 | E25 (4c-3, through the profile's hook) | – | `controller`, `secondary`, `set_duration` | none | – | none | – | – | – |
| C3 | `_52A4`, `_52C8`, `_549C`, `_5644`, `_57C8` | – (pure) | acos-, asin-, sine-, cosine-type `bt_core` math | `_52C8`: division by the rate (rate 0 gives ±∞, no trap); `_549C`, `_5644`: `time / scale` with scale 0 and time 0 is 0/0 (invalid operation) [D, data: the rate comes from the profile] | – | none | – | O6: the pointers' values returned in tuples | – |
| C4 | `_5F48`, `_5F68`, `_61AC`, `_633C`, `_6774` | rw `movement_mode`, `orbit_*`, `side`, `swing` | physics `set_gravity` (profile words), `set_type`, `set_target_speed`, `set_target_yaw`, 4c-4 `func_8009B7C0`, `func_8009B4FC`, `player_position_of`, `horizontal_speed`, the physics block's +0x40, sine, `remap`, `turn_ratio` | none | – | none | mode 0..3 (literals) | `_5F68`, `_6774` call 4c-4 without the player [D] | – |
| C5 | E27 (4c-4), `_6000`, `_6130`, `_613C`, `_6148`, `_6170`, `_649C`, `_6588` | rw `relative_*`, `side`, `swing`, `orbit_*`, the physics block's position, velocity and step (+0x04, +0x10, +0x28) | `float_40`, yaw, rotate, `length`, `max`, atan2, `ramp_toward`, `halve_into_carry`, `set_horizontal_direction`, `work_position`, `set_work_position`, `motion_profile_step`, `unclamped_delta`, vec3 ops, `yaw_towards` | `_6588`: `1 / delta` with delta 0 then `0 · ∞` (invalid operation) [D] | – | none | `_6000`: the divisor is `max(profile word, length)`, positive (ROM) | `_6588` writes the physics block's three vectors in place (4c-4 field access, demand D-3) | – |
| C6 | `_6BA0`, `_9540`, `_9684`, `_9740`, `_9900`, `_9938`, `_995C` | rw `walk_zone`, `walk_forward`, `walk_durations`, `walk_thresholds`, `turn_params`, `yaw_mode`, `yaw_rate` | the target speed, `play_loop_at_current_time`, `play_idle_loop`, `set_direction`, `set_duration`, `clamp_range`, `map_has(0x20)`, `step_at_frame`, `play_view_model_animation`, `hold_view_model_animation` | `_9938`: `1 / turn_params[0]` (ROM, non-zero) | – | none | zone 0..2 (`_9684` leaves the row unset otherwise: unreachable) | – | – |

## 3. State

Memory: `movement_mode`, `orbit_centre`, `orbit_point`,
`relative_velocity`, `relative_speed`, `relative_angle`, `side`,
`swing`, `walk_*`, `turn_params`, `yaw_mode`, `yaw_rate`; the trends
(read).

## 4. Types (ids T)

- **T1 `MovementTables`**, **T2 `ZoneAnimation`** [fixed ROM].
- `MovementMode` (T4 of `first_person.md`) [preferred, O2].

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | f/p |
|---|---|---|---|---|---|
| F1 | `func_808024B0`, `_2534` | `FirstPersonTables::walk_thresholds`, `stop_animation` | ported | C1 | preferred |
| F2 | `func_80802560`, `_2594` | `FirstPersonTables::zone_animation(zone, …)` | merged (two tables, one lookup) | C1 | preferred |
| F3 | `bsfirstp_entrypoint_25` | `pace_first_person_animation` | ported (new interface method, Q-4dS5-2, P2-121) | C2 | fixed |
| F4 | `func_808052A4`, `_52C8`, `_549C`, `_5644`, `_57C8` | `halve_into_carry`, `ramp_toward`, `brake_segment`, `accelerate_segment`, `spring_travel` | ported, O6 | C3 | preferred |
| F5 | `func_80805F48`, `_5F68` | `stop_movement`, `reset_physics` | ported | C4 | preferred |
| F6 | `func_808061AC`, `_633C`, `_6774` | `set_movement_mode`, `set_walk_targets`, `stop_walk` | ported | C4 | preferred |
| F7 | `bsfirstp_entrypoint_27` | `update_first_person_movement` | ported | C5 | fixed |
| F8 | `func_80806000`, `_6130`, `_613C`, `_6148`, `_6170` | `update_relative_velocity`, `relative_angle`, `relative_speed`, `relative_velocity`, `speed_fraction` | ported | C5 | preferred |
| F9 | `func_8080649C`, `_6588` | `strafe_step`, `orbit_step` | ported | C5 | preferred |
| F10 | `func_80806BA0`, `_9540`, `_9684`, `_9740` | `update_walk_animation`, `next_walk_zone`, `enter_walk_zone`, `pace_walk` | ported | C6 | preferred |
| F11 | `func_80809900`, `_9938`, `_995C` | `play_walk_stop`, `turn_ratio`, `init_turn` | ported | C6 | preferred |

30 originals: 30 planned; merged 2 into 1 (F2); split 0; deferred 0;
dropped 0.

## 6. The cut

One file `movement.rs`. No function over 80 lines (`_9740` 57, `_6588`
49).

## 7. Idioms

The integrators are pure functions over values (O6); their callers store
the results in the original's order (O7: value first, then the carry).

## 8. Names (ids N)

N1 strafe (sideways speed toward a target); N2 orbit (the swing around a
centre); N3 walk zone (0 still, 1 walk, 2 run); N4 relative velocity.

## 9. For the specification and the adapter

Level-1 tests for F4. [D]: C3's 0/0, C5's `0 · ∞`, C4's argumentless
calls.

## 10. Considered and rejected

- In-place `&mut f32` integrators: rejected by O6 (no stop point between
  the stores; the values come back).

## 11. Open questions

- **Q-4dS5-2** (group, `first_person.md`).
  **Answered (2026-11-18, P2-121):** `pace_first_person_animation(player, speed)` gets its interface row.

## 12. Checks

- [x] Every original planned once.
- [x] Declarations compile.
- [ ] Not checked: [D] items; 4c-4's field access for the physics block
  (demand D-3).
