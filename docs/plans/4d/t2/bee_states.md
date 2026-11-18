# Plan: `actors::transformations::bee::states`, `::fly`, `::ground` (from `bs/bee.c`, `bs/beefly.c`, `bs/beemain.c`, decomp `dd255b2`)

Group decisions G1 to G7 and the questions Q-4dT2-…: `clockwork_kazooie.md` §0, §11.

## 1. Summary

The bee's fourteen states: on the ground idle, walk, jump, fall, two knock-backs, die,
rest and drone; in the air take-off, fly, the rest in the air and two hits. The family
session (`bs/bee.c`) wraps every hook; the flight states share a second session (the
`BEE_FLYING` trait) that pushes the flying sting and runs the buzz. This is the
interface's worked example (4d §4.1 case 2), planned as the original (Q-4dT2-11).

## 2. Contract (ids C)

Stop points: none (no float-to-int conversion). Draws: C4 (three per wing puff). Raw
values: C2, C5, C10 (float literals passed as raw bits; the bits arrive unchanged, D).
Wraps: none.

| C | Original | Reads / writes | Calls | Stop points | Raw values | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|
| C1 | `bsbee` ep1 / ep0 / ep2 | `BeeForm`, flags 3, 4 | enter unless previous of class 1: `reset_sting`, turn and roll rates, spheres, flags `DAMAGE_FLOOR_SAFE`, `SLIPPERY_FLOOR_SAFE`, stick zones (two maxima), hit sizes, scale 1.1; leave unless next of class: undone, `end_sting`, scale 1.0; update: `BeeForm::update(frame_time)` | – | literals as bits (ep1) | – | – | ep2 K&R, `int` without a result (D) |
| C2 | `808002E4` / `8080039C` (flight session) | – | enter unless previous has `BEE_FLYING`: 4c-4 `start_flight`, `push_sting`, `set_sting(6000, 0.2, 12000)`, pitch limit 65, yaw mode 3, roll rate, wing sound, gravity −300, terminal, boost on, `start_buzz`, first person on; leave unless next has it: pitch, roll, camera, gravity, terminal, boost off, `stop_buzz`, `pop_sting`, wing sound off, first person off, spheres | – | literals as bits | – | – | – |
| C3 | `80800480` (steer) | – | camera fly mode update (`_ncbafly_entrypoint_4`); held button 3 → yaw rate 30, turn 6, roll 85, else 2, 3, 65; roll and yaw from the stick's x, × look scale | – | – | – | – | – |
| C4 | `80800000`, `808000A4` | – | wing puff: x, y, z offsets drawn in order; dive trail: emitter 0x22 45 above | – | – | – | – | – |
| C5 | take-off 0x8B | phase | enter: session, animation, modes, yaw from stick, gravity −1200, phase 0; update: at 0.266 → rise 1600, voice, phase 1; 1: puffs, loop animation, falling → `BEE_FLY`; exit: session [D] | – | – | – | – | – |
| C6 | fly 0x8C | phase | enter: session, animation, speed 0 (flag 9) or 600, flight session, previous ≠ take-off → boost, phase 0, else 1; update: session, flight updates (4c-4), steer, B → boost under 27500 height, water → boost; animation duration by boost level (ROM table, O14), buzz pitch from it, the dive's speed adjust, held 9 → +0.12; phases: boost started → 1; 1: pitch, climb (boost × 400), puffs, back to 0; dive (held 9) → trail, speed × 3.5; held 1 → `sting`; landed and dry → `BEE_IDLE`; boost update; interrupt `BOOST` → boost, `ACCEPTED`, else 4c-3 answer; exit: flight leave [D], session | – | – | boost level 0–3 | the table: ROM | – |
| C7 | fly rest 0x8D | – | session, flight session, S1 `enter_rest`, gravity 0, speed 0; update: S1 `update_rest` → `BEE_FLY`; exit: S1 `leave_rest` [D], flight leave, session | – | – | – | – | – |
| C8 | fly ow 0xC0, fly bonk 0x18C | – | 4c-4 `take_off(0x1E0, 1.0)` / `landing_next_state(BEE_FLY, BEE_IDLE)` / `end_launch` [D]; `crash_launch(1, 0xD3, 1.2)` / `flight_next_state(BEE_FLY, BEE_IDLE)` / `leave_flight` [D]; interrupt 4c-3 later-answer | – | literals as bits | – | – | – |
| C9 | idle 0x85, walk 0x86 | – | session, animation, modes, speed (C11 for walk), 4c-5; updates: session, 4c-5 step, sting on held 1, fall, first person, zone, A → jump, water → `BEE_FLY` (the last that holds); idle's result through 4c `func_800A02DC` | – | – | – | – | – |
| C10 | jump 0x87, fall 0x88 | phase | animation by hand (index 0x1E2, ranges), modes, yaw from stick, C11; A released while rising → gravity reset; phases by fall distance (0x82) and stability; landing sound C12 | – | literals as bits | – | – | – |
| C11 | `80800058`, `80800000`, `8080002C` | – | stick speed: zone 0 → 0, else lerp(position, 30, 375); landing sound 0x41F (1.4, 8000); hop sound window (1.35, 1.45) | – | – | – | – | – |
| C12 | ow 0x89, bump 0xA3 | – | knock-back mode 1 / 2, animation 0x1E0 to 0.7518; done → `BEE_IDLE`; exit 4c-4 `end_knockback` [D]; interrupt 4c-3 later-answer | – | – | – | – | – |
| C13 | die 0x8A | phase, +0x160, +0x16C | enter: +0x160 := `map_has(DEATHMATCH)`; set → track 0x19; else S1 `announce_death`, 4c steps, death camera; animation; update: speed from +0x16C, phases with landing sounds and a bounce 400; exit: gravity reset [D], camera, 4c, session; interrupt `REVIVE` → health, flag, `BEE_IDLE`, `ACCEPTED`, else S1 `answer_death_interrupt` | – | – | – | – | – |
| C14 | rest 0x6B, drone 0x9D | – | S1 rest / drone wrapped by the session; the drone in mode 2 (4c-3 `Drone::mode`): first person on, spheres, and in update a sting on held 1; exit undoes; interrupt S1's drone answer | – | – | – | – | – |

## 3. State

| Original | Becomes |
|---|---|
| +0x15C | phase of take-off, fly, jump, fall, die (`bee_phase_mut`) |
| +0x160, +0x16C (die) | `deathmatch_death_mut`, `bee_slide_speed_mut` [O3] |
| the 14 getter tables | the getters' `match` |
| the boost duration table (ROM) | a typed reference (O14); compared by index, not address (C6) |

## 4. Types

Declared in `bee/states.rs`: `BeeBounds`, `BEE_CLASS`, the scratch views; no new type
(the phases stay `u32` words: each has two to three literals and one reader; O2 is met by
the hook's own constants in the port, P).

## 5. Functions

| F | Originals | Rust | Kind | C |
|---|---|---|---|---|
| F1 | `bsbee_entrypoint_1`, `_0`, `_2` | `enter_bee_session`, `leave_bee_session`, `update_bee_session` [D] | session | C1 |
| F2 | `func_808002E4_bsbeefly`, `_8080039C`, `_80800480` | `leave_bee_flight` [D], `enter_bee_flight`, `steer_bee` | private | C2, C3 |
| F3 | `func_80800000_bsbeefly`, `_808000A4` | `spawn_wing_puff`, `spawn_dive_trail` | private | C4 |
| F4 | `_8080010C`, `_808001C4`, `_808002B0`, `bsbeefly_entrypoint_0` | `take_off_enter/update/exit` [D], `take_off_hook` | state 0x8B | C5 |
| F5 | `_80800600`, `_80800708`, `_80800B18`, `_808005B0`, `_entrypoint_1` | `fly_enter/update/exit`, `fly_interrupt`, `fly_hook` | state 0x8C | C6 |
| F6 | `_80800B54`, `_80800BA4`, `_80800BE8`, `_entrypoint_2` | `fly_rest_*`, `fly_rest_hook` | state 0x8D | C7 |
| F7 | `_80800C2C`, `_80800C5C`, `_80800C94`, `_entrypoint_3` | `fly_ow_*`, `fly_ow_hook` | state 0xC0 | C8 |
| F8 | `_80800CE0`, `_80800D10`, `_80800D50`, `_entrypoint_4` | `fly_bonk_*`, `fly_bonk_hook` | state 0x18C | C8 |
| F9 | `func_80800000_bsbeemain`, `_8080002C`, `_80800058` | `play_landing_sound`, `play_hop_sound`, `apply_bee_stick_speed` | private | C11 |
| F10 | `_808000C0`, `_80800128`, `_808001FC`, `bsbeemain_entrypoint_0` | `idle_*`, `idle_hook` | state 0x85 | C9 |
| F11 | `_80800238`, `_808002C0`, `_808003B4`, `_entrypoint_1` | `walk_*`, `walk_hook` | state 0x86 | C9 |
| F12 | `_808003F0`, `_80800548`, `_80800788`, `_entrypoint_2` | `jump_*`, `jump_hook` | state 0x87 | C10 |
| F13 | `_808007C4`, `_80800874`, `_80800A74`, `_entrypoint_3` | `fall_*` [D], `fall_hook` | state 0x88 | C10 |
| F14 | `bsbeemain_entrypoint_4` + `func_80800B68` | `ow_exit` | merged (identical, G4) | C12 |
| F15 | `_entrypoint_5`, `func_80800B90` | `ow_enter`, `bump_enter` over `ow_enter_with(mode)` | copies with a helper | C12 |
| F16 | `_entrypoint_6` + `func_80800BD0` | `ow_update` | merged (identical) | C12 |
| F17 | `_entrypoint_7`, `_8` | `ow_hook`, `bump_hook` | getters (0x89, 0xA3) | C12 |
| F18 | `_80800C28`, `_80800E0C`, `_80800FB8`, `_80800FF0`, `_entrypoint_9` | `die_enter/update/exit`, `die_interrupt`, `die_hook` | state 0x8A | C13 |
| F19 | `_80801080`, `_808010A8`, `_808010F4`, `_entrypoint_10` | `rest_*`, `rest_hook` | state 0x6B | C14 |
| F20 | `_80801130`, `_8080118C`, `_808011E8`, `_entrypoint_11` | `bee_drone_*`, `bee_drone_hook` (+ thin `bee_drone_interrupt`) | state 0x9D | C14 |
| – | – | `answer_hook`, `answer_later_hook` | thin hooks (G6) | – |

69 originals: 67 planned items, merged 2 pairs (F14, F16), split 0, deferred 0, dropped 0.
O6/O7: none.

## 6. The cut

`bee/states.rs` (session and the two inline modules `fly`, `ground`; about 600 lines);
the porter may move `fly` and `ground` to files.

## 7. Idioms

- C6's "boost entry is the table's first": `boost_level != 0` (the pointer compare
  becomes the index test; same table, same index).
- C9's chains: each later test overrides `next`; the idle's result passes through 4c's
  filter last.
- The interface's drone example names stand (`bee_drone_enter`, …,
  `bee_drone_interrupt`); its `enter_bee_session` body is replaced by C1.

## 8. Names

| N | Original | Name |
|---|---|---|
| N1 | 0x85–0x8D, 0x6B, 0x9D, 0xA3, 0xC0, 0x18C | `BEE_IDLE`, `_WALK`, `_JUMP`, `_FALL`, `_OW`, `_DIE`, `_TAKE_OFF`, `_FLY`, `_FLY_REST`, `BEE_REST`, `BEE_DRONE`, `BEE_BUMP`, `BEE_FLY_OW`, `BEE_FLY_BONK` (P) |
| N2 | 0x18, 0x83 | `InterruptId::BOOST`, `REVIVE` (P) |
| N3 | 0x40 | `MapOptions::DEATHMATCH` (Q-4dT2-2) |

## 9. For the specification and the adapter

- Three specs (`bsbee`, `bsbeefly`, `bsbeemain`); `bsbee` called across overlays (stubs).
- Bands: boost levels 0–3; height 27500 ±; vertical speed around 0; fall distance 0x82;
  dive speeds; the stick zones.
- Draws: C4 three per puff.

## 10. Considered and rejected

- A shared `BeeFlight` memory (4d §4.3): the flight keeps no record of its own; the
  session's work is calls.
- Merging take-off's and fly's enter: they differ in more than one call.

## 11. Open questions

Q-4dT2-11, -13, -16 (in `clockwork_kazooie.md` §11); all answered 2026-11-18 there.

## 12. Checks

- [x] The C of all 69 functions read; each once in §5; alias check passes.
- [x] No stop point; draws C4; raw bits C1, C2, C8, C10.
- [x] Pointer compare (C6) replaced by the index test.
- [x] Types: none new.
