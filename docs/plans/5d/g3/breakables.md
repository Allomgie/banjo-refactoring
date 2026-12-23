# Plan 5d-3 U4: `bt_game_content::world::environments::jolly_rogers_lagoon::breakables`, `bt_game_content::world::environments::jolly_rogers_lagoon::jollys_inn` (from `ch/lagoon/bits.c`, `ch/lagoon/billdrillcover.c`, `ch/jollyroger.c` (the room door), `ch/jrinnlight.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5d-3 (2026-12-23):** heading and originals named in full
> (tool 33 = plan 33); §2.1 (new) gives main's items, `ufo_interior.md`
> §0.4 the group's. Corrected against the original: lifecycle bit 16 is
> main's `visible`, not "collidable" (C4, C11, C17, C20); C5 asks whether
> the jinjo is collected; the order in C12; the calls in C13, C19, C22,
> C24, C26. Record: `claude-workspace/wave5/coord/plancheck/PC_5d-3.md`.

Group conventions and group-wide questions: `ufo_interior.md` §0, §11.

## 1. Summary

The lagoon's breakables, members of 5a-3's library (5-0 N-16): a rock
wall (0x366), two twin walls (0x367, 0x368), a rock that only a drilling
attack breaks (0x369), the gate wall that releases two actors (0x36C), the
rock over the sunken ship's Jinjo (0x36D: one of four spots, drawn once
per game; only the drawn spot exists), and the Bill Drill covers (0x36B:
their content by variant). Each sets its flag when broken and is gone (or
rubble) after. `jollys_inn`: the room door at Jolly's (a 5a-1 yaw door on
`ROOM_RENTED` that eggs can blow open: Jolly complains, flag 0x41) and the
light of the room behind the secret wall (a point light while 0x3A9 is
set).

## 2. Contract (ids C…)

Random draws: C5 (`next_int_in(0, 4)` once, only when the spot is not
yet drawn). Stop points: none. Wraps: none.

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chlagoonbits_entrypoint_0`, `chlagoonbits_entrypoint_1`, `chlagoonbits_entrypoint_2`, `chlagoonbits_entrypoint_3`, `chlagoonbits_entrypoint_4`, `chlagoonbits_entrypoint_5` (six getters) | – | – | none | – | none | – | – | – |
| C2 | `func_80800048_chlagoonbits`, `func_808000A4_chlagoonbits` (empty first updates) | – | – | none | – | none | – | – | – |
| C3 | `func_80800050_chlagoonbits` | – | the kind's flag (0x368: 0xCB, else 0xCC) set → `mark_for_deletion` | none | – | none | 0x367, 0x368 | – | – |
| C4 | `func_808000AC_chlagoonbits` | local word 4 (+0x28) the section; `visible` | `section_of`; 0xCF set → `defer_message(0)`, `start_animation(BROKEN)`, `set_visible(false)` | none | – | none | – | – | – |
| C5 | `func_80800108_chlagoonbits` | section; scale | `section_of`; `set_scale(0.6)`; `replace_progress_flag(0xD0, true)` was clear → `set_progress_counter(0xD1, next_int_in(0, 4), 2 bits)`; spot = counter; flag 0x45 set (K&R extra argument dropped) or another spot: this spot drawn (so broken) and `collected_state(jinjo 0x14, category 0)` is 0 → `spawn_collectible(0x14, 0, position, 3, None)`; then delete; else `probe_section_floor(section, true)` | none | – | none | variants 0x32..0x35 | – | – |
| C6 | `func_808001F4_chlagoonbits` | state | `DRILLED` and `shake_if_drilled(11)` → C7 | none | – | none | – | – | – |
| C7 | `func_8080023C_chlagoonbits` | – | by actor id → C8..C12 | none | – | none | the six ids | – | – |
| C8 | `func_808002CC_chlagoonbits` | flag 0xCE | point 100 behind (yaw); `explode`(14); particles position → point (0.8, 5); sound; flag | none | – | none | – | – | – |
| C9 | `func_80800360_chlagoonbits` | 0xCB / 0xCC | point; sound; particles; `explode`; flag (O7: not C8's order) | none | – | none | – | – | – |
| C10 | `func_8080041C_chlagoonbits` | 0xCD | point 100 below; sound; particles (0.8, 5); `explode`(14) at the point; flag | none | – | none | – | – | – |
| C11 | `func_808004B0_chlagoonbits` | 0xCF; `visible` | `explode`(7) at the position; sound; particles (2.0, 6); `defer_message(0)`; `start_animation(BROKEN)`; `set_visible(false)`; flag | none | – | none | – | – | – |
| C12 | `func_80800548_chlagoonbits` | 0x45 | `spawn_collectible(20, 0, position, 1, None)`; `explode`(7) at the position; particles (0.8, 5); flag; delete | none | – | none | – | – | – |
| C13 | `func_808005D0_chlagoonbits` | – | `BROKEN` → delete (called without its argument: [D], the actor); argument 0 → `spawn_at_point` of 0x156 and 0x157 at the ROM points (yaw 0), `set_scale(0.9)` each | none | a failed spawn: the C writes through it | none | 0 or the deferred value | – | – |
| C14 | `func_80800658_chlagoonbits` | – | `SHOT` → C15; `AFTER_LOOP` → C13; `EXPLODED` → the exploder (`destroyed_exploder`): 0x761 → `set_exploder_speed(500, 600)`, `set_exploder_gravity(−500, −400)`; 0x786 → `set_exploder_radius(50)`; reply 0 for others, else 1 | none | – | none | the debris model in the argument | – | – |
| C15 | `func_80800730_chlagoonbits` | state | 0x369 and `is_drilled_by(own, the message's marker)` → `set_active(true)`, `start_animation(DRILLED)`; else C7 | none | – | none | – | – | – |
| C16 | `chlagoonbilldrillcover_entrypoint_0` | – | – | none | – | none | – | – | – |
| C17 | `func_8080000C_chlagoonbilldrillcover` (cover first update) | the marker's collidable bit, prop flag, `visible` | flag 0x3C2 + placement value set: value ≥ 0x35 → `set_collidable(false)`, `clear_prop_flag`, `set_visible(false)`, `defer_message(0)`; else delete | none | – | none | variants 0x32..0x36 | – | – |
| C18 | `func_80800094_chlagoonbilldrillcover` | state | `DRILLED` and `shake_if_drilled(11)` → C20 | none | – | none | – | – | – |
| C19 | `func_808000DC_chlagoonbilldrillcover` | – | `SHOT`: `is_drilled_by(own, the message's marker)` → `set_active(true)`, `start_animation(DRILLED)`; else C20. `EXPLODED` → `set_exploder_radius(40)`. `AFTER_LOOP`: the point 100 below; delete; by value − 0x32: 0..2 `spawn_collectible_now(value − 0x32 + 0x13, 7, point, 3, None)`, 3 `spawn_at_point(SHOCK_JUMP_PAD, point, 0x10E)`, 4 the same with 0; other messages 0 | none | – | none | variants 0x32..0x36 | – | – |
| C20 | `func_8080024C_chlagoonbilldrillcover` | prop flag; `visible`; flag | point 200 below; `explode`(5) at it; particles position → point (1.0, 3); sound; `clear_prop_flag`; `set_visible(false)`; `defer_message(0)`; flag 0x3C2 + value | none | – | none | – | – | – |
| C21 | `chjollyroger_entrypoint_2` | – | – | none | – | none | – | – | – |
| C22 | `func_8080103C_chjollyroger` (door first update) | door | `make_yaw(−120.0, DOOR_OPTION_8000, Some(ROOM_RENTED))` started → `use_sound_preset(1)`, `set_move_time(3.5)`; then always `set_draw_layer(0)`, `set_prop_flag` | none | – | none | – | – | – |
| C23 | `func_808010A0_chjollyroger` | – | `EXPLODED` → C24; `SHOT`: Jolly (`first_of_id(0x360)`, no none test: panic §9); point beside (yaw − 90, 100, +25); `explode`(40) at it; Jolly: `start_dialog` 0x1044 (options 0x4C), `play_animation(Jolly, 2)`; both 1; else the door's `on_message` | none | – | none | – | – | – |
| C24 | `func_80801194_chjollyroger` (K&R, an unused parameter) | flag 0x41 | `destroyed_exploder`, `set_exploder_radius(0x3C)`; set 0x41 | none | – | none | – | – | – |
| C25 | `func_80800000_chjrinnlight` (on remove) | the actor's timer word | a light → `free_light`, 0 | none | the word as a handle (O3) | none | – | the timer's bits | – |
| C26 | `func_80800038_chjrinnlight` (message) | the timer word | `ACTIVATED`: 0x3A9 → `allocate_light`, position, radii 500 / 700, colour 255 × 3, flags 0xB; else 0; 1; others 0 | none | – | none | – | – | – |
| C27 | `chjrinnlight_entrypoint_0` | – | – | none | – | none | – | – | – |

### 2.1 Main items of the calls (plan check 5d-3, 2026-12-23)

The breakables are bound by 5a-3's `BreakServices` (`interactables::
breakables`) through a trait `LagoonBreakablesServices: BreakServices +
ContentWorld`; the inn by `JollysInnServices: BreakServices +
LightServices` (the door hooks add `DoorWorld`). The rest is
`ufo_interior.md` §0.4.

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| `drill_attack`, `drilled_through` (C6, C15, C18, C19) | `_subaddieDll_entrypoint_5`, `_6` | `kit::util::{is_drilled_by(actor, other: MarkerId) -> bool, shake_if_drilled(actor, amount: i32) -> bool}` (names as `BillDrillServices`) | S |
| the collectibles (C5, C12, C19) | `func_800D0B68`, `func_800D1000`, `func_800D10D4` | `collected_state`, `spawn_collectible`, `spawn_collectible_now(item, Option<&Vec3>, mode, parent) -> Option<MarkerId>` | S |
| the exploder (C14, C19, C24) | `func_80101080`, `_chexploder_entrypoint_3`, `_6`, `_7`, `_12` | `breakables::destroyed_exploder(world) -> ActorIndex`; `exploder::api::{explode, set_exploder_speed, set_exploder_gravity, set_exploder_radius}` | S |
| 0x210 (C19) | – | `actor_ids::SHOCK_JUMP_PAD` (D-W5-100): not on main; the first lander adds it | – |
| `set_target_class` (C22) | `func_8010A800` | `markers::set_draw_layer(framework, actor, DrawLayer)` | D |
| the light (C25, C26) | `func_800C8A98`, `func_800C8CB8`, `func_800C8E54`, `func_800C8FB0`, `func_800C8F64`, `func_800C8B84` | `LightServices::{allocate_light, set_light_position, set_light_radii, set_light_colour(light, &IntRgb), set_light_flags, free_light}` | S |

## 3. State

Members: local word 4 (gate wall and Jinjo rock: the section), state,
lifecycle bit 16 (`visible`), the marker's collidable bit, prop flags;
flags 0xCB..0xCF, 0x45, 0xD0, 0xD1 (2 bits), 0x3C2 + variant. Door: 5a-1's
door state; flag 0x41. Light: the timer word (Q-5d3-8).

## 4. Types (ids T…)

- **T1** `LagoonBreakablesData { released_points: [Vec3; 2] }` (K6).
- **T2** `flags`, `kinds`, `SUNKEN_SHIP_JINJO`, `WIDE_DEBRIS_MODEL`,
  `SMALL_DEBRIS_MODEL`, `states::{DRILLED, BROKEN}`.
- **T3** `jollys_inn::{ROOM_RENTED, DOOR_BLOWN, SECRET_WALL_DESTROYED,
  JOLLY, DOOR_OPTION_8000}`; the light view `light() -> Option<LightId>`
  over the timer's bits (O3, O4: 0 is none).

## 5. Functions (ids F…)

Declarations: `src/jolly_rogers_lagoon/breakables.rs`, `jollys_inn.rs`.

| Id | Original | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1–F6 | `chlagoonbits_entrypoint_0`, `chlagoonbits_entrypoint_1`, `chlagoonbits_entrypoint_2`, `chlagoonbits_entrypoint_3`, `chlagoonbits_entrypoint_4`, `chlagoonbits_entrypoint_5` | `rock_wall_info`, `twin_wall_367_info`, `twin_wall_368_info`, `drill_rock_info`, `gate_wall_info`, `jinjo_rock_info` | pub fn | C1 | fixed |
| F7 | `func_80800048_chlagoonbits`, `func_808000A4_chlagoonbits` | `first_update_nothing` (duplicates merged) | hook | C2 | fixed |
| F8 | `func_80800050_chlagoonbits` | `twin_wall_first_update` | hook | C3 | fixed |
| F9 | `func_808000AC_chlagoonbits` | `gate_wall_first_update` | hook | C4 | fixed |
| F10 | `func_80800108_chlagoonbits` | `jinjo_rock_first_update` | hook | C5 | fixed |
| F11 | `func_808001F4_chlagoonbits` | `drill_rock_update` | hook | C6 | fixed |
| F12 | `func_8080023C_chlagoonbits` | `break_wall` | fn | C7 | fixed |
| F13–F17 | `func_808002CC_chlagoonbits`, `func_80800360_chlagoonbits`, `func_8080041C_chlagoonbits`, `func_808004B0_chlagoonbits`, `func_80800548_chlagoonbits` | `break_rock_wall`, `break_twin_wall`, `break_drill_rock`, `break_gate_wall`, `break_jinjo_rock` | fn | C8–C12 | fixed |
| F18 | `func_808005D0_chlagoonbits` | `after_loop` | fn | C13 | fixed |
| F19 | `func_80800658_chlagoonbits` | `on_message` | hook | C14 | fixed |
| F20 | `func_80800730_chlagoonbits` | `on_shot` | fn | C15 | fixed |
| F21 | – (helper) | `start_drilling -> bool` (the drill rock's and the covers' shared test; O7: both test, activate, animate in this order) | fn | C15, C19 | preferred |
| F22 | – (helper) | `drilling_done -> bool` (C6, C18) | fn | C6, C18 | preferred |
| F23 | `chlagoonbilldrillcover_entrypoint_0` | `cover_info` | pub fn | C16 | fixed |
| F24 | `func_8080000C_chlagoonbilldrillcover` | `cover_first_update` | hook | C17 | fixed |
| F25 | `func_80800094_chlagoonbilldrillcover` | `cover_update` | hook | C18 | fixed |
| F26 | `func_808000DC_chlagoonbilldrillcover` | `cover_on_message` | hook | C19 | fixed |
| F27 | `func_8080024C_chlagoonbilldrillcover` | `break_cover` | fn | C20 | fixed |
| F28 | `chjollyroger_entrypoint_2` | `door_info` | pub fn | C21 | fixed |
| F29 | `func_8080103C_chjollyroger` | `door_first_update` | hook | C22 | fixed |
| F30 | `func_808010A0_chjollyroger` | `door_on_message` | hook | C23 | fixed |
| F31 | `func_80801194_chjollyroger` | `door_exploded(world)` (the unused parameter dropped, category D) | fn | C24 | fixed |
| F32 | `func_80800000_chjrinnlight` | `light_on_remove` | hook | C25 | fixed |
| F33 | `func_80800038_chjrinnlight` | `light_on_message` | hook | C26 | fixed |
| F34 | `chjrinnlight_entrypoint_0` | `light_info` | pub fn | C27 | fixed |

33 originals (F7 holds two; F21, F22 are new helpers).

## 6. The cut

Two files. `breakables.rs` holds both TUs (one library family);
`jollys_inn.rs` the door and the light (the mapping's module). The
library: `destroyed_exploder` for every `EXPLODED` set-up (C14, C19, C24);
`explode_ahead` only where the C explodes along the yaw (C8);
the others call 4a's explosion and particles directly (5a-3 N-16: a member
whose order differs calls 4a, O7). The five break functions stay separate
(their orders differ, O7 checked: C8 explode-particles-sound, C9
sound-particles-explode, C10 sound-particles-explode below, C11 explode
first, C12 the jinjo first).

## 7. Idioms

- **The Jinjo spot is drawn once per game**: `replace_progress_flag`
  answers whether it was set; the two-bit counter keeps the spot.
- **A broken cover with variant 0x35 or more stays as rubble**; the
  others are deleted.

## 8. Names (ids N…)

- **N7** `ROCK_WALL`, `TWIN_WALL_367`, `TWIN_WALL_368`, `DRILL_ROCK`,
  `GATE_WALL`, `JINJO_ROCK`, `COVER`, `DRILLED`, `BROKEN`, `break_*`,
  `start_drilling`, `drilling_done`, `door_exploded`, `light`.

## 9. For the specification and the adapter

- C5: spot drawn / not; flag 0x45 set / clear; the spot equal / not; the
  jinjo collected / not.
- C14: `EXPLODED` with 0x761, 0x786 and another model.
- C19: variants 0x32..0x36 and one beyond (no content).
- C23: Jolly absent → panic (the C reads through it).
- The adapter maps the light's handle to the timer word's bits.

## 10. Considered and rejected

- One `break_with(point, order)` interpreter for C8..C12: five short
  sequences with different orders read better as five functions.
- Keeping the K&R parameter of F31: unused, category D drops it.

## 11. Open questions (ids Q-5d3-…)

- Q-5d3-3 (U1): door option 0x8000. Q-5d3-8 (U1): the light handle.
  Both answered in U1 (P2-13, P2-08).
- **Q-5d3-14 (against 5a-3 N-16).** The library's `explode_ahead` takes a
  distance along the yaw; C10 and C20 explode below the position (−100,
  −200 in y). Planned as direct 4a calls; recommended: no new library
  function.
  **Answered (2026-12-12, P2-03):** as planned: direct 4a calls, no
  `explode_below` beside 5a-3's `explode_ahead`.

## 12. Checks

- [x] All 33 functions read; each once.
- [x] Contract complete; stop points and wraps "none" checked.
- [x] Declarations compile.
- [x] `subaddieDll_entrypoint_5` / `_6` are main's
      `kit::util::{is_drilled_by, shake_if_drilled}` (plan check).
