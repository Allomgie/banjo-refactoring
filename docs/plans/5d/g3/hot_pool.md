# Plan 5d-3 U8: `world::environments::hailfire_peaks::{hot_pool, icy_wind, boggy_fish}` (from `ch/hot/waterpoolbits.c`, `ch/hot/watersteam.c`, `ch/icywind.c`, `ch/boggy/fish.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group conventions and group-wide questions: `ufo_interior.md` §0, §11.

## 1. Summary

`hot_pool`: the hot pool on the fire side. Its drain switch (0x427, flag
`DRAINED` 0x167) says "too hot" until the water is cooled (0x31B);
pressed then, it tells the drain door (0x428) and the surface (0x439) and
is spent. The door (5a-1 sliding door) opens with its shot, whose end
starts the drain cutscene and removes it. The surface (0x439) is a mesh
visitor's state: hot colour; cooling (4 s, colour blend); cooled;
draining (10 s, sinking 800 and fading); drained (gone). The hot water
(0x43A) burns a player standing in it who is not a fire-proof form
(`burn`, also called by the player's control and the fire effects,
Q-5d3-7) and keeps the last safe point. The steam vents (0x46F) puff
while in view (variant 0x33 only while hot). `icy_wind` (0x3AF): a cold
wind pushing the player back between 1000 and 1800 units until its jinjo
is out. `boggy_fish` (0x4BA): the fish item for Boggy, taken by touch.

## 2. Contract (ids C…)

Random draws: C18 (`random 0.3..0.4` per puff), C22 (`random 0.15..0.2`
per gust). Stop points (float-to-int, `truncate_to_i32`): C7 (the colour
blend in state 2, the alpha in state 4; the countdown's store lies before
them, O9: no stopping input, the remaps are finite), C10 (each vertex's
`s16` height plus the offset; no store before the first), C26 (the
texture frame; no store before). Wraps: none.

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chhotwaterpoolbits_entrypoint_0`..`_3` | – | – | none | – | none | – | – | – |
| C2 | `func_80800030` (switch first update) | the switch | `bind_flag(0x167)`; `set_pressers(0x200)`; bound and pressed → `deactivate_when_pressed` | none | – | none | – | – | – |
| C3 | `func_80800078` (switch message) | – | `SWITCH_PRESSED`: not cooled → say 0x12B0 (15); else `send_to_actor_id(0x428, 7)`, `send_to_actor_id(0x439, CHANGE, 0x427)`, inactive, deactivate; else the switch's | none | – | none | – | – | – |
| C4 | `func_80800124` (door first update) | the door | `make_sliding(0, 90, 300, 0x60, Some(0x167))` exists → move time 2, open delay 0.15, `set_event(0, 0xD, 0x10)`, sound preset 0xD | none | – | none | – | – | – |
| C5 | `func_808001A8` (door message) | – | `SHOT_END` 0xD → `end_shot`, cutscene (0x1A7, 0x29), delete, reply 4; else the door's | none | – | none | – | – | – |
| C6 | `func_80800204` (surface first update) | colour, offset, alpha | hot colour (ROM); 0; 127 | none | – | none | – | – | – |
| C7 | `func_8080024C` (surface update) | state, timer, block | 2: countdown → COOLED, inactive; colour blend hot → cooled; 3: cooled; 4: countdown, offset −800..0, alpha 100..127; 5: cooled, 100, −800, delete; then C9 | `truncate_to_i32` (blend, alpha) after the countdown's store | – | none | – | – | – |
| C8 | `func_808003E0` (surface message) | state, timer, block | `CHANGE` 0x3E7 → COOLING, active, 4 s; other `CHANGE` → sound, DRAINING, active, 10 s; `ACTIVATED`: drained → final values, delete; cooled → COOLED values; then C9, reply 1 | none | – | none | 0x3E7 and the switch's 0x427 | – | – |
| C9 | `func_80800528` | – | layer 1 groups → `visit_mesh(0xA, HotPoolSurface(own))` | none | – | none | – | – | – |
| C10 | `chhotwaterpoolbits_entrypoint_4` (visitor) | – | per vertex: colour × word >> 8, alpha byte, y + offset | `truncate_to_i32` of the height sum | colour bytes | none | – | the marker → block | – |
| C11 | `func_808006BC` (hot water first update) | words 0..2 | variant 0x33 and cooled → delete; else the position | none | – | none | – | – | – |
| C12 | `chhotwaterpoolbits_entrypoint_5` (`burn`; callers: banjoctrl 1.0, fire/fx 0.75) | – | `hurt_bounce(player, strength, 0.5, 0.4)`; the player's position; the particle direction; `run_particle_script`; one-shot | none | – | none | strength 0.75, 1.0 | – | sound |
| C13 | `func_80800718` (hot water update) | state, timer, words 0..2 | 1: `in_hot_water` and a form ≠ 0xC, 0xE and (`can_burn` or `on_ground_kind(2)`) and timer out → interrupt 0x52 at the safe point, BURNT, C12(1.0), timer 1; else the safe point from the floor (flag 0x08000000), timer 0.04; 2: timer out and health > 0 → WATCHING, timer 0.04 | none | – | none | – | – | – |
| C14 | `chhotwatersteam_entrypoint_0` | – | – | none | – | none | – | – | – |
| C15 | `func_8080000C` (steam first update) | – | C20 false → `mark_marker_for_deletion` | none | – | none | – | – | – |
| C16 | `func_8080003C` (steam update) | state, timer | C20 false → marker deleted; 1 → C17; 2: timer out → WAITING | none | – | none | – | – | – |
| C17 | `func_808000C4` (steam message) | – | 0 | none | – | none | – | – | – |
| C18 | `func_808000D8` | state, timer | the territory group's point (own y); C19 → PUFFING, random timer | none | – | none | – | – | – |
| C19 | `func_8080014C` | – | `sphere_in_view(point, 500)` → particles −20 → −400, 1; else 0 | none | – | none | – | – | – |
| C20 | `func_808001E8` | – | variant 0x33 → !cooled; else true | none | – | none | – | – | – |
| C21 | `func_8080000C_chicywind` | – | jinjo 0x21 spawned → delete | none | – | none | – | – | – |
| C22 | `func_80800044` (update) | state, timer | loop sound (state 2 or a handle); jinjo out → delete; 1: within 1000 → BLOWING, timer; 2: timer out → gust particles (yaw, −200), timer; C23; beyond 1800 → CALM | none | – | none | – | – | sound |
| C23 | `func_808001AC` | – | resistance by form (default 0.85; 11, 17: 0.65; 2: by health); strength remap(dist, 1000..1800 → 1200..300) / resistance; `push_player` along the yaw | none (the division by a resistance never 0) | – | none | forms; health | – | – |
| C24 | `chicywind_entrypoint_0` | – | – | none | – | none | – | – | – |
| C25 | `func_80800000_chboggyfish` | – | toucher kind 0 (a player): `pick_up(main, 0x4BA)`, `add_item(0x51)`, `start_track_if_free(0xE)`, set 0x438, marker deleted | none | – | none | toucher markers | – | – |
| C26 | `func_80800064` (message) | words 4, 5 | `TOUCHED` → C25; `PRE_DRAW` → standard pre-draw, texture frame (word 4); `ACTIVATED`: 0x438 and not the ending → delete, reply 0; else word 4 := 0, word 5 := 0.5 | `truncate_to_i32` of the frame | – | none | – | – | – |
| C27 | `func_8080018C` (update) | words 4, 5 | the frame's ping-pong 0..4 | none | – | none | – | – | – |
| C28 | `chboggyfish_entrypoint_0` | – | – | none | – | none | – | – | – |

## 3. State

Switch: 5a-2's `Switch`. Door: 5a-1's. Surface: local block (T3), state,
timer. Hot water: local block (T4), state, timer. Steam: state, timer.
Wind: state, timer, the loop handle. Boggy fish: local words 4, 5. Flags
0x167, 0x31B, 0x438; jinjo 0x21; item 0x51.

## 4. Types (ids T…)

- **T1** `HotPoolData { hot_colour, cooled_colour, burn_direction }` (K6);
  `literals`, `messages::{SWITCH_PRESSED, CHANGE, SHOT_END, ACTIVATED}`.
- **T2** `DrainSwitchState { switch }`.
- **T3** `SurfaceState { alpha: i32 [O1: the int as stored], offset,
  colour: [i32; 3] }`; `surface_states` 1..5.
- **T4** `HotWaterState { safe_point }`; `hot_water_states` 1, 2.
- **T5** `steam_states` 1, 2; `icy_wind::{WIND_JINJO, NEAR, FAR, states}`;
  `BoggyFishState { frame, step }`, `TAKEN`, `FISH_ITEM`.

## 5. Functions (ids F…)

Declarations: `src/hailfire_peaks/hot_pool.rs`, `icy_wind.rs`, `boggy_fish.rs`.

| Id | Original | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1–F4 | `chhotwaterpoolbits_entrypoint_0`..`_3` | `switch_info`, `door_info`, `surface_info`, `hot_water_info` | pub fn | C1 | fixed |
| F5 | `func_80800030` | `switch_first_update` (the undeclared return dropped, O6) | hook | C2 | fixed |
| F6 | `func_80800078` | `switch_on_message` | hook | C3 | fixed |
| F7 | `func_80800124` | `door_first_update` | hook | C4 | fixed |
| F8 | `func_808001A8` | `door_on_message` | hook | C5 | fixed |
| F9 | `func_80800204` | `surface_first_update` | hook | C6 | fixed |
| F10 | `func_8080024C` | `surface_update` | hook | C7 | fixed |
| F11 | `func_808003E0` | `surface_on_message` | hook | C8 | fixed |
| F12 | `func_80800528` | `surface_visit_mesh` | fn | C9 | fixed |
| F13 | `chhotwaterpoolbits_entrypoint_4` | `tint_surface(state, source, target)` (`MeshVisitor::HotPoolSurface`) | pub fn | C10 | preferred (Q-5d3-1) |
| F14 | `func_808006BC` | `hot_water_first_update` | hook | C11 | fixed |
| F15 | `chhotwaterpoolbits_entrypoint_5` | `pub fn burn(world, player, strength)` | pub fn | C12 | preferred (Q-5d3-7) |
| F16 | `func_80800718` | `hot_water_update` | hook | C13 | fixed |
| F17 | `chhotwatersteam_entrypoint_0` | `steam_info` | pub fn | C14 | fixed |
| F18 | `func_8080000C` | `steam_first_update` | hook | C15 | fixed |
| F19 | `func_8080003C` | `steam_update` | hook | C16 | fixed |
| F20 | `func_808000C4` | `steam_on_message` | hook | C17 | fixed |
| F21 | `func_808000D8` | `steam_try_puff` | fn | C18 | fixed |
| F22 | `func_8080014C` | `steam_puff -> bool` | fn | C19 | fixed |
| F23 | `func_808001E8` | `steam_wanted -> bool` | fn | C20 | fixed |
| F24–F27 | `icywind` `_0C`, `_44`, `_1AC`, ep0 | `icy_wind::{first_update, update, push (with resistance), info}` | hook / fn | C21–C24 | fixed |
| F28–F31 | `boggyfish` `_000`, `_064`, `_18C`, ep0 | `boggy_fish::{on_touch, on_message, update, info}` | fn / hook | C25–C28 | fixed |

## 6. The cut

Three files; `hot_pool.rs` holds both hot-pool TUs (the mapping's one
module). The burn's caller test in C13 and the export F15 stay separate
(C13 calls F15 with 1.0). The wind's resistance is a helper of F26 (O2 on
the forms: the default for all others).

## 7. Idioms

- **The surface's change argument**: 0x3E7 cools, anything else (the
  switch passes 0x427) drains.
- **The steam vents delete their marker**, not the actor, when unwanted
  (they never come back this visit).

## 8. Names (ids N…)

- **N11** `DRAINED`, `COOLED`, `CHANGE`, `tint_surface`, `burn`,
  `safe_point`, `steam_wanted`, `steam_puff`; `push`, `resistance`;
  `on_touch`, `TAKEN`.

## 9. For the specification and the adapter

- C3: cooled / not. C7: each state at the countdown's band. C8: 0x3E7
  and another; `ACTIVATED` with each flag combination.
- C13: in the water with each form class; timer at its band; the floor
  flag set / clear; health 0.
- C22, C23: distances around 1000 and 1800; forms 2, 11, 17 and another.
- C26: taken in / out of the ending.

## 10. Considered and rejected

- The surface as an `enum` carrying its colour: the state is the actor's
  field; the block is what the visitor reads.

## 11. Open questions (ids Q-5d3-…)

- Q-5d3-1 (U1): `HotPoolSurface`. Q-5d3-4 (U1): 0x167's names. Q-5d3-7
  (U1): `burn`'s callers in 4c. Q-5d3-10 (U1): the switch's steps. All
  answered in U1 (P1-21; P2-27: `DRAINED` re-exports the T8 constant;
  P2-28: `HotWaterWorld::burn`, R-up; P1-16).

## 12. Checks

- [x] All 31 functions read; each once.
- [x] Contract complete; the stop points named (C7, C10, C26).
- [x] Declarations compile.
- [ ] Not checked: 4c's interrupt 0x52 (the burn) and `func_800F7620`.
