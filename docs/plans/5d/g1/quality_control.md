# Plan: world::environments::grunty_industries::{quality_control, quality_control_sparks} (from ch/toxicroombits.c, ch/toxicroomprops.c, ch/factory/sparkroom.c, decomp FORK)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group sections: `tannoy.md` §0, §11.

## 1. Summary

The Quality Control room and its neighbours. **Belt** (0x3EB) spawns
products (0x3EA, models 0x884 / 0x885) at a pace read from a ROM table by
the products still to break (a 3-bit counter flag 0x6DF), moves them,
pushes the player along z; the **product** answers the player's attack:
the right one counts down to the Jiggy (0x38, 1), the wrong one powers
the lamps (`SET_POWER` to 0x3A7) and stops the run. **Fan** (0x3EC)
vents the gas (0x178) once flag 0x1BD is set; **rotor** (0x47C) spins
down and goes; **piston** (0x416) bobs. **Spark room** (0x413): sparks
run along up to 16 wire props (0x299), the electrified floor (bit
0x8000000) zaps the player and flashes four room lights; its **light
switch** (0x3ED) answers presses without the switch library. Two
modules: `quality_control` (toxicroombits + toxicroomprops, 24 functions),
`quality_control_sparks` (sparkroom, 15).

## 2. Contract (ids C…)

Stop points are float-to-int conversions; "none" means the function has
none (explicit or implicit stores checked in the C).

| Id | Original (callers) | Reads / writes | Calls (in order) | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `80800000_chtoxicroombits` product message | flags 0x1BD, 0x6DF, the product's model | `SHOT` (0x40) by attack: model 0x884 → set 0x1BD, `defer_message(0)`, `SET_POWER` 1 to 0x3A7, `PRODUCT_RESULT` 0 to 0x3EB; else C6(C7 − 1); C7 = 0 → `play_jingle`… `start_track_if_free(0x10)`, `spawn_jiggy(0x38, 1)`, `PRODUCT_RESULT` 1; else track 0xE; then explode / mark the marker; `REMOVE` → `mark_marker_for_deletion`; `AFTER_LOOP` → spawn gas 0x178, its local word 7 := 8 (R-other on 4e's gas kind) | none | – | none | attack kinds as the C tests; models 0x884, 0x885 | – | – |
| C2 | `808001D4_…` product draw | – | bob offset by the timer, `standard_draw`; model 0x885 → highlight tint | none | – | none | – | – | – |
| C3 | `chtoxicroombits_entrypoint_0` | – | product descriptor | – | – | – | – | – | – |
| C4 | `80800410_…` (C10, C11) | – | C7 → row (0 → the last row) → interval | none | the row's byte | none | C7 0..6 | – | – |
| C5 | `80800458_…` (C10: 4 calls) | – | as C4 → speed byte / 10 | none (int to float) | – | none | as C4 | – | – |
| C6 | `808004C8_…` (C1, C9) | flag counter 0x6DF (3 bits) | `store_flag_counter(0x6DF, count, 3)` | none | – | the 3-bit store keeps the low bits | 0..6 | – | [D] declared `s32` with no return: callers ignore it; Rust returns `()` |
| C7 | `808004F0_…` (C1, C4, C5, C11) | flags | jiggy (0x38, 1) collected or cutscene 0x41 running → 6; else the counter | none | – | none | – | – | – |
| C8 | `80800540_…` belt first update | timer, counter, local | `kind_value` := 0, C6 when the counter is 0 and the Jiggy is not collected, the shot timers, `presentation_nibble` := C4, speed := C5 | none | – | `presentation_nibble` 4-bit store of the interval byte [A: the table's bytes fit; checked by a debug assert] | – | – | – |
| C9 | `80800630_…` belt update | local (shot timers, speed), `kind_value`, `presentation_nibble`, timer, flags 0x1BD, 0x9F3 | speed approaches C5 by 0.05 per frame; C12 (in the zone → shot timers, pod shots); the run loop (`update_loop`, pitch, volume by speed); spawn countdown −− in `presentation_nibble` → 0: C10, reload by C4; products (kit cursor on 0x3EA) moved −z by speed, below −2000 deleted; `deflect_from_box`; `dialog_camera_busy` gate | none | – | `presentation_nibble` −1 at 0 is not reached (reloaded first) | speeds at the pace ± 0.05; the products' z at −2000 ± ulp | products as objects of the case | – |
| C10 | `80800960_…` (C9) | `kind_value` (products made) | cutscene 0x41 running → the mask test on `kind_value`; `send_to_actor_id` `AFTER_LOOP` to self with arg (≥ 100 for the highlighted product) | none | – | `kind_value` +1 (9-bit) [A: < 512 products a visit] | – | – | – |
| C11 | `80800A2C_…` belt draw | – | `standard_draw`; up to 16 product models along the belt | none | – | none | – | – | – |
| C12 | `80800BE4_…` (C9) | the player | x in [−600, −200] → stable → push z by 4000 / speed; returns in the zone | none | – | none | x at both edges ± ulp; speed 0 [A: never 0 after C8] | – | – |
| C13 | `80800CB0_…` belt message | flags 0x6AB, pod | `PRODUCT_RESULT` → 0x6AB, `announce`, `say(0x133E…)` by the result; `POD_NODE_REACHED` (0x0E, P1-03) 5 → `set_pod_target`; `DIALOG_ENDED` 0x133E → `release_dialog_hold(4)`; `AFTER_LOOP` → spawn the product (model by arg ≥ 100) at the belt's start; other 0 | none | – | none | – | – | – |
| C14 | `chtoxicroombits_entrypoint_1` | – | belt descriptor | – | – | – | – | – | – |
| C15 | `80800000_chtoxicroomprops` fan update | state, behaviour bit 30, local word 3 | VENTING: once (bit 30) `announce`; the gas actors (0x178) fade; particles with spins from the speed; set 0x1BC, shot; C17 | **the two spin conversions (remap × 10 to int)** | – | none | speeds 0, 45, 450 | – | – |
| C16 | `8080030C_…` fan message | flags 0xA04, 0x1BD | `SHOT_END` → clear 0xA04, 0x1BD, `stop_loops`, `end_cutscene`, 3; `MAP_LOADED` (0x49, P1-02) 0x41 → VENTING | none | – | none | – | – | – |
| C17 | `80800390_…` spin (C15) | local word 3, rotation | speed approaches its target by `delta`; yaw; the packed whirr sound (pitch and volume) | **the packed sound's two conversions** | the packed word | the pitch's shift into the packed word | speeds 45, 450 and between | – | – |
| C18 | `chtoxicroomprops_entrypoint_0` | – | fan descriptor | – | – | – | – | – | – |
| C19 | `80800650_…` rotor first update | local word 3, `target_yaw`, timer, +0x4C | writes the start spin | none | – | none | – | – | – |
| C20 | `80800670_…` rotor update | as C19 | spin decays; at 0 → `mark_marker_for_deletion` | none | – | none | – | – | – |
| C21 | `chtoxicroomprops_entrypoint_1` | – | rotor descriptor | – | – | – | – | – | – |
| C22 | `80800700_…` piston first update | local word 6 | base y := position.y | none | – | none | – | – | – |
| C23 | `80800758_…` piston update | state, timer, position.y | RAISED → FALLING → LOWERED → RISING by timers; landing: camera shake, sound | none | – | none | – | – | – |
| C24 | `chtoxicroomprops_entrypoint_2` | – | piston descriptor | – | – | – | – | – | – |
| C25 | `80800000_chfactorysparkroom` first update | `kind_value` (wire count), block 0, `target_pitch` top byte | `props_with_id(0x299, 16)`; per wire: spans from the prop's parameter, `spline_at` its point; the buzz loop (`update_loop`) | none | – | none | 0..16 wires | wires as stub props | – |
| C26 | `8080013C_…` update | block 0, local word 7 (running count, an integer, T26), `target_yaw` (zap timer), the buzz loop | per spark: resting and timer done and running < 4 → C31; running and timer done → C30; else position on the spline by remap, the nearest to the player kept, light colour (**random** blend), light position; the buzz loop at the nearest; zap: timer 0 and the player on the floor bit 0x8000000 and stable → `hit(3)`, `electric_zap`, `rumble(5, variant / 10)`, timer := variant / 10, flash centre (T4) and C27; timer done → C29, `stop_loops`; else the zap loop and C28 below 30 % | none (the variant's division is int to float) | – | none | variants 0, 10, 0x1FF; `running` 3, 4 | – | – |
| C27 | `808005E0_…` (C26) | block 0 room lights, T4 | four `new_light` at the centre, colours (ROM), radii | none | – | none | – | – | – |
| C28 | `808006D0_…` (C26) | room lights | `blend` → colours between the two ROM colours | none | – | none | blend in [0, 1] | – | – |
| C29 | `808007E0_…` (C26) | room lights | four `free_light`, set to none | none | – | none | – | – | – |
| C30 | `80800838_…` draw | `rotation.y`, `scale` (writes, O8: the actor's own fields) | per running spark: arcs to 10 bones (`bone_position`), particle sprites; restores rotation and scale | none | – | none | – | – | the draw writes the actor (kept) |
| C31 | `80800B60_…` end spark (C26) | spark i, local word 7 | `free_light`, **random** rest time, running −1 | none | – | none | – | – | – |
| C32 | `80800BE0_…` start spark (C26) | spark i, local word 7 | **random** direction (from / to), active time from the spans, `new_light`, running +1 | none | – | none | – | – | – |
| C33 | `80800D30_…` on remove | the buzz loop byte | `kind_value` times: `stop_loop` of the byte, the byte := 0 (the first call stops it, the rest stop handle 0) | none | – | none | `kind_value` 0, 1, 16 | – | – |
| C34 | `80800D90_…` message | – | `ACTIVATED` → C35, 1; else 0 | none | – | none | – | – | – |
| C35 | `80800DC8_…` reset | block 0, local word 7, `target_yaw` | running := 0, zap timer 0, each spark: light none, **random** rest, active 0; room lights none | none | – | none | – | – | – |
| C36 | `chfactorysparkroom_entrypoint_0` | – | controller descriptor | – | – | – | – | – | – |
| C37 | `80800E94_…` light switch first update | – | `enable_fade`, `set_prop_flag`, `switch::bind_flag(0xA2F)` | none | – | none | – | – | [D] returns `s32` without a value: the framework ignores it |
| C38 | `80800EC8_…` light switch message | flags 0x1BD, 0x1BC, 0xA04, behaviour bit 30 | `SWITCH_PRESSED` (no library: an N-2 member with hooks of its own, P1-16): 0x1BD set and 0x1BC clear → set 0xA04, `start_cutscene(0x10D, 0x41)`; 0x1BD set → `announce`, `say(0x1365, options 7)`, clear 0x1BD, `defer_message(0)`; else bit 30 clear → set it, `announce`, `say(0x133C)`; `AFTER_LOOP` → spawn the rotor 0x47C at a ROM point; other → `switch::on_message` | none | – | none | the flags' four cases | – | – |
| C39 | `chfactorysparkroom_entrypoint_1` | – | switch descriptor (library update) | – | – | – | – | – | – |

Exceptions: O6 none (C4/C5/C7 return; C27's centre is an input);
O7: none.

## 3. State

| Original | What | Rust |
|---|---|---|
| belt local words 0, 1, 7 | shot timers, speed | T1 `QcBeltLocal` |
| belt `presentation_nibble` (+0x79 bits 7..4) | spawn countdown | the neutral view (group §0.2, L1) |
| belt `kind_value` | products made | neutral view |
| fan local word 3 | spin speed | T3 `QcFanLocal` |
| piston local word 6 | base height | T4 `PistonLocal` |
| spark room block 0 | 16 sparks + 4 room lights | T1/T2 `Spark`, `SparkPool` |
| spark room local word 7 | running sparks (integer) | T3 `SparkRoomLocal::running` (T26) |
| spark room `target_pitch` top byte, `target_yaw` | buzz loop, zap timer | views F-v1, F-v2 (T26) |
| `D_808010D8` (written) | flash centre | T4 `FlashCentre` (K6 content state) |
| initialised data | paces, colours, scripts, point | `QualityControlData`, `SparksData` |

## 4. Types

In `quality_control.rs` and `quality_control_sparks.rs` (compiled):
`QcBeltLocal`, `BeltPace { interval: u8, speed_tenths: u8 }`,
`QcFanLocal`, `PistonLocal`, `QualityControlData { paces: Vec<BeltPace>, … }`,
`ProductModel { Plain, Highlighted }`; `Spark`, `SparkPool { sparks: [Spark; 16],
room_lights: [Option<LightRef>; 4] }`, `SplineRef`, `SparkRoomLocal`,
`FlashCentre`, `SparksData`; state modules `belt_state`, `fan_state`,
`piston_state`, `spark_room_state`.

- `paces` is indexed from the end (C4): the porter keeps the ROM order
  and indexes `len − 1 − (count − 1)`, the table's row for count 0 being
  the last [A: checked against the symbol's size].
- `SplineRef` is the stored spline pointer (`spline_at` returns it); a
  stand-in until 4a names it (DEMAND).

## 5. Functions

| Id | Original | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `80800000_chtoxicroombits` | `product_on_message` | message hook | C1 | fixed |
| F2 | `808001D4_…` | `product_draw` | draw hook | C2 | fixed |
| F3 | `chtoxicroombits_entrypoint_0` | `product_entry` / `_info` | pub | C3 | fixed |
| F4 | `80800410_…` | `fn spawn_interval(world) -> u8` | private | C4 | preferred |
| F5 | `80800458_…` | `fn belt_speed(world) -> f32` | private | C5 | preferred |
| F6 | `808004C8_…` | `fn set_remaining(world, count: u32)` | private | C6 | preferred |
| F7 | `808004F0_…` | `fn remaining(world) -> u32` | private | C7 | preferred |
| F8 | `80800540_…` | `belt_first_update` | hook | C8 | fixed |
| F9 | `80800630_…` | `belt_update` | hook | C9 | fixed |
| F10 | `80800960_…` | `fn spawn_next_product(world, actor)` | private | C10 | preferred |
| F11 | `80800A2C_…` | `belt_draw` | draw hook | C11 | fixed |
| F12 | `80800BE4_…` | `fn push_player_along(world, actor) -> bool` | private | C12 | preferred |
| F13 | `80800CB0_…` | `belt_on_message` | message hook | C13 | fixed |
| F14 | `chtoxicroombits_entrypoint_1` | `belt_entry` / `_info` | pub | C14 | fixed |
| F15 | `80800000_chtoxicroomprops` | `fan_update` | hook | C15 | fixed |
| F16 | `8080030C_…` | `fan_on_message` | message hook | C16 | fixed |
| F17 | `80800390_…` | `fn spin(world, actor, delta: f32)` | private | C17 | preferred |
| F18 | `chtoxicroomprops_entrypoint_0` | `fan_entry` / `_info` | pub | C18 | fixed |
| F19 | `80800650_…` | `rotor_first_update` | hook | C19 | fixed |
| F20 | `80800670_…` | `rotor_update` | hook | C20 | fixed |
| F21 | `chtoxicroomprops_entrypoint_1` | `rotor_entry` / `_info` | pub | C21 | fixed |
| F22 | `80800700_…` | `piston_first_update` | hook | C22 | fixed |
| F23 | `80800758_…` | `piston_update` | hook | C23 | fixed |
| F24 | `chtoxicroomprops_entrypoint_2` | `piston_entry` / `_info` | pub | C24 | fixed |
| F25 | `80800000_chfactorysparkroom` | `spark_room_first_update` | hook | C25 | fixed |
| F26 | `8080013C_…` | `spark_room_update` | hook | C26 | fixed |
| F27 | `808005E0_…` | `fn update_room_lights(world, actor, centre: &Vec3)` | private | C27 | preferred |
| F28 | `808006D0_…` | `fn flicker_room_lights(world, actor, blend: f32)` | private | C28 | preferred |
| F29 | `808007E0_…` | `fn free_room_lights(world, actor)` | private | C29 | preferred |
| F30 | `80800838_…` | `spark_room_draw` | draw hook | C30 | fixed |
| F31 | `80800B60_…` | `fn end_spark(world, actor, index: usize)` | private | C31 | preferred |
| F32 | `80800BE0_…` | `fn start_spark(world, actor, index: usize)` | private | C32 | preferred |
| F33 | `80800D30_…` | `spark_room_on_remove` | hook | C33 | fixed |
| F34 | `80800D90_…` | `spark_room_on_message` | message hook | C34 | fixed |
| F35 | `80800DC8_…` | `fn reset_sparks(world, actor)` | private | C35 | preferred |
| F36 | `chfactorysparkroom_entrypoint_0` | `spark_room_entry` / `_info` | pub | C36 | fixed |
| F37 | `80800E94_…` | `light_switch_first_update` | hook | C37 | fixed |
| F38 | `80800EC8_…` | `light_switch_on_message` | message hook | C38 | fixed |
| F39 | `chfactorysparkroom_entrypoint_1` | `light_switch_entry` / `_info` | pub | C39 | fixed |
| F-v1, F-v2 | – | `fn buzz_loop(world, actor) -> LoopHandle`, `fn zap_timer(world, actor) -> f32` | private views | C25, C26, C33 | fixed (Q-5-4) |

39 functions. Services: kit (finds, cursor, markers, defer), framework
(spawn), `PlayerWorld` (`hit`, `is_stable`, `place`, `floor_flags`,
`state_flags`, `bone_position`), `CollectiblesWorld` (Jiggy), the flag
counter (`ProgressWorld`), `PodWorld`, `LightingWorld(+Plus)`, audio kit,
`TalkWorld::say`, `tannoy::announce`, the electric fence's zap (5c,
`electric_zap`, DEMAND), the switch library (5a-2).

## 6. The cut

Two files as §1. The belt update (C9, about 80 lines) is one hook with
C12 and C10 as helpers and the product loop inline (one kit cursor
walk). The spark room update (C26, about 80 lines) splits into the spark
loop and the zap arm: a private `fn update_zap(world, actor)` (new
helper, preferred) holding the floor test and the timer.

## 7. Idioms

- C26: the nearest spark is a running minimum with its point; Rust keeps
  an `Option<(f32, Vec3)>` (the C's sentinel 1e7 is the "none" test,
  [O4]: one test, `None` ⇔ no running spark nearer than the sentinel).
- C33: the loop over `kind_value` that stops the same byte each time:
  kept as written (one real stop, then stops of handle 0: the audio kit
  logs each; R-4.7).
- C38: the switch library's reply on other messages is returned as is.

## 8. Names

N1 `product`, `belt` (Quality Control's conveyor); N2 `pace` (a ROM row);
N3 `running` (sparks running); N4 `zap_timer`, `buzz_loop`; N5
`light_switch` (0x3ED); N6 `rotor`, `piston`.

## 9. For the specification and the adapter

- C4/C5/C7: counter 0..6; the Jiggy collected; cutscene 0x41 running.
- C12: x = −600, −200 (± ulp).
- C26: running 3 and 4; the floor bit set, stable or not; variant
  divisions at 0 and 0x1FF.
- Random: C26's colour blend, C31, C32, C35 (draw order as the C).
- The products and the gas are objects of the case (kit stubs).

## 10. Considered and rejected

- **The fan's spin shared with 5d-1 U5's fans**: different storage, a
  delta parameter, different sounds (copies that differ).
- **`running` as `f32`**: the code compares it as an integer and writes
  integers (T26: an integer view of the word).

## 11. Open questions

None of its own. Uses Q-5d1-2 (`PRODUCT_RESULT`, `POD_NODE_REACHED`,
`SET_POWER`) and Q-5d1-3 (the light switch is an N-2 member with hooks
of its own; the switch library's reply on other messages); both
answered in `tannoy.md` §11 (2026-12-12): P1-03, P1-16.

## 12. Checks

- [x] 39 functions, each once; stop points (C15, C17) and wraps (C8, C10, C17) filled.
- [x] No type duplicated (`LoopHandle`, `LightRef` from the stand-ins).
- [x] Declarations compile.
- [ ] Not checked: implicit float-to-int stores beyond the explicit casts
      (the porter confirms against the assembly); `paces`' row count.
