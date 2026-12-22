# Plan: world::environments::grunty_industries::{quality_control, quality_control_sparks} (from ch/toxicroombits.c, ch/toxicroomprops.c, ch/factory/sparkroom.c, decomp FORK)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5d-1 (2026-12-22):** §2 compared with the C and with main;
> rows C1, C2, C4, C5, C7 to C13, C15, C17, C19, C20, C22, C23, C25 to C28,
> C30, C32, C37 corrected where they misread a callee, a caller, a flag or
> an order. §2 and §5 name the originals in full. Main's item and the reach
> (rule 19a) of every callee: `tannoy.md` §0.4; where a row's word differs,
> §0.4 wins. `kind_index` is main's `kind_index` (D-W5-8/-9), the
> stored spline a `PathId`, the gas's local word 7 `FogLocal::timer`. The
> bundles are the narrow `QualityControlServices` and
> `QualityControlSparksServices`. Record:
> `claude-workspace/wave5/coord/plancheck/PC_5d-1.md`.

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
| C1 | `func_80800000_chtoxicroombits` product message | flags 0x1BD, 0x6DF, the product's model | `SHOT` (0x40): `play_one_shot`, a ROM script by the model; model 0x884 with 0x1BD clear → set 0x1BD, `defer_message(0)`, `SET_POWER` 1 to 0x3A7, `PRODUCT_RESULT` 0 to 0x3EB; the other model with the Jiggy (0x38, 1) not spawned (`is_spawned`) → C6(C7 − 1); C7 = 0 → `start_track_if_free(0x10)`, `spawn_collectible((0x38, 1), position, 5, None)`, `PRODUCT_RESULT` 1; else track 0xE; then always `explode_skeleton_at`; 1; `SKELETON_EXPLODED` (0x0F, D-W5-12) → `mark_marker_for_deletion`, 1; `AFTER_LOOP` → spawn gas 0x178 at the ROM point, its local word 7 (`FogLocal::timer`) := 8, 1 (a missing spawn is a crash in the C, [D]: port panics) | none | – | none | models 0x884, 0x885 (the attack is not read) | – | – |
| C2 | `func_808001D4_chtoxicroombits` product draw | w position.y, rotation.x | position.y and rotation.x from the timer (a bob), `set_standard_draw`; model 0x885 in view → one sparkle billboard at a `drawn_point` (`set_sprite_combine_mode`, `draw_billboard`), no tint | none | – | none | – | – | the draw writes the position and rotation (kept) |
| C3 | `chtoxicroombits_entrypoint_0` | – | product descriptor | – | – | – | – | – | – |
| C4 | `func_80800410_chtoxicroombits` (C8, C10) | – | C7 → row (0 → the last row) → interval | none | the row's byte | none | C7 0..6 | – | – |
| C5 | `func_80800458_chtoxicroombits` (C8, C9) | – | as C4 → speed byte / 10 | none (int to float) | – | none | as C4 | – | – |
| C6 | `func_808004C8_chtoxicroombits` (C1, C9) | flag counter 0x6DF (3 bits) | `store_flag_counter(0x6DF, count, 3)` | none | – | the 3-bit store keeps the low bits | 0..6 | – | [D] declared `s32` with no return: callers ignore it; Rust returns `()` |
| C7 | `func_808004F0_chtoxicroombits` (C1, C4, C5, C9) | flags | Jiggy (0x38, 1) `is_spawned` or cutscene 0x41 running → 6; else the counter | none | – | none | – | – | – |
| C8 | `func_80800540_chtoxicroombits` belt first update | timer, counter, local | flag **0x6E2** clear → C6(6), set it; `kind_value` := 0 while a cutscene runs, else 8; the shot timer 0, the step timer speed / 16; speed := C5; `kind_index` := C4; 16 steps of the belt before the first frame, each spawning through C10 where the countdown ends | none | – | `kind_index` 4-bit store of the interval byte [A: the table's bytes fit; checked by a debug assert] | – | – | – |
| C9 | `func_80800630_chtoxicroombits` belt update | local (shot timers, speed), `kind_value`, `kind_index`, timer, flags 0x1BD, 0x1BE, 0xA04 | up to 20 products (`actors_of_id(0x3EA, 20)`); speed approaches C5 by 0.05 per frame; `set_loop_pitch` by C7, `set_loop_volume` by the view's x, 0xA04 and 0x1BD, `update_loop_sound`; per belt step (`count_up` against speed / 16): countdown −− in `kind_index` → 0: C10 (which reloads it); C12; the products moved −z by the speed, below −2000 deleted, the others, while C12 answered true, `keep_out_of_cylinder` by the scaled model; the shot timer (local word 0, `step_timer_or_expire`) runs out: lifecycle bit 19 → pod shot 5 and the Jiggy's y into local word 1; else 0x1BE clear → set it, pod shot 3 | none | – | `kind_index` −1 at 0 is not reached (reloaded first) | speeds at the pace ± 0.05; the products' z at −2000 ± ulp | products as objects of the case | – |
| C10 | `func_80800960_chtoxicroombits` (C9) | `kind_value` (countdown to the next highlighted product) | cutscene 0x41 running → highlighted when bit `kind_value` of the mask is set, `kind_value` +1; else `kind_value` −1, at 0 highlighted and back to 8; `defer_message(index, +100 when highlighted)` (it answers as `AFTER_LOOP`); `kind_index` := C4 | none | – | `kind_value` +1 (9-bit) in the cutscene [A: < 512 products a visit]; −1 else | – | – | – |
| C11 | `func_80800A2C_chtoxicroombits` belt draw | – | 16 product models along the belt with a bob from the timer: `set_render_mode`, `draw_model` each; no `standard_draw` | none | – | none | – | – | – |
| C12 | `func_80800BE4_chtoxicroombits` (C9) | the player | x in [−600, −200] → stable → `advance_by_velocity` along z by 4000 / speed; returns in the zone | none | – | none | x at both edges ± ulp; speed 0 [A: never 0 after C8] | – | – |
| C13 | `func_80800CB0_chtoxicroombits` belt message | flags 0x6AB, pod | `PRODUCT_RESULT`: the argument set → lifecycle bit 19, a shot timer; 0x6AB, `announce`, `start_dialog(0x133E…)` by the result; `POD_NODE_REACHED` (0x0E, P1-03) 5 → `main_set_node_camera_look_point`; `DIALOG_ENDED` 0x133E → `air::enter_water(WaterType 4)`; `AFTER_LOOP` → spawn the product at the belt's start (arg ≥ 100: `set_model(0x885)`), `ignore_hit_sources`; other 0 | none | – | none | – | – | – |
| C14 | `chtoxicroombits_entrypoint_1` | – | belt descriptor | – | – | – | – | – | – |
| C15 | `func_80800000_chtoxicroomprops` fan update | state, behaviour bit 30, local word 3 | HIDDEN: inactive; VENTING: the first gas actor (0x178, not tested for none, [D]); the main fan (told from its twin by its yaw) once (`talk_latched`, bit 30) `announce`, `start_dialog(0x133D)`; by a **random** gate and the gas's alpha one particle with two spins from the speed; main fan and 0x1BC clear → set it, pod shot; C17 with +2; at full speed the main fan takes 1 from the gas's alpha (`add_alpha(−1)`) | **the two spin conversions (`scalar::lerp` with the speed as its t, to int, then × 10)** | – | the first spin narrowed to 16 bits (wraps) | speeds 0, 45, 450 | – | – |
| C16 | `func_8080030C_chtoxicroomprops` fan message | flags 0xA04, 0x1BD | `SHOT_END` → clear 0xA04, 0x1BD, `stop_loops`, `end_cutscene`, 3; `MAP_LOADED` (0x49, P1-02) 0x41 → VENTING | none | – | none | – | – | – |
| C17 | `func_80800390_chtoxicroomprops` spin (C15) | local word 3, rotation | speed += `delta`, at most 450; the old roll kept in `target_yaw`; roll += speed · dt; above 45: at each quarter turn the packed whirr (`play_packed_positional_sound`) with a **random** part in the pitch; `set_loop_pitch`, `set_loop_volume`, `update_loop_sound` | **the packed sound's two conversions** and the loop volume's | the packed word | the pitch's shift into the packed word | speeds 45, 450 and between | – | – |
| C18 | `chtoxicroomprops_entrypoint_0` | – | fan descriptor | – | – | – | – | – | – |
| C19 | `func_80800650_chtoxicroomprops` rotor first update | local word 3, `target_yaw`, timer, +0x4C | local word 3, +0x4C and `target_yaw` := 0, timer := 10 | none | – | none | – | – | – |
| C20 | `func_80800670_chtoxicroomprops` rotor update | as C19 | while the timer runs C17 with +4; then C17 with −2; below 45 → `stop_loop_sound`, speed 0, `mark_marker_for_deletion` | none | – | none | – | – | – |
| C21 | `chtoxicroomprops_entrypoint_1` | – | rotor descriptor | – | – | – | – | – | – |
| C22 | `func_80800700_chtoxicroomprops` piston first update | local word 6 | base y := position.y; 0x1BD clear → `start_animation(RAISED 3)`, else LOWERED 1 | none | – | none | – | – | – |
| C23 | `func_80800758_chtoxicroomprops` piston update | state, local word 4 (the timer), position.y | LOWERED 1 → RISING 2 → RAISED 3 → FALLING 4 by the timer in local word 4; `play_one_shot`; landing: `start_shake_at`, `Shakes::set_range`, sound | none | – | none | – | – | – |
| C24 | `chtoxicroomprops_entrypoint_2` | – | piston descriptor | – | – | – | – | – | – |
| C25 | `func_80800000_chfactorysparkroom` first update | `kind_value` (wire count), block 0, `target_pitch` top byte | `props_with_id(0x299, 16)`; per wire: the light's radii from `NodeProp::radius`, `find_path_at_point` its point; the buzz loop (`update_source`) | none | – | none | 0..16 wires | wires as stub props | – |
| C26 | `func_8080013C_chfactorysparkroom` update | block 0, local word 7 (running count, an integer, T26), `target_yaw` (zap timer), the buzz loop | per spark: resting and timer done and running < 4 → C31; running and timer done → C30; else position on the spline by remap, the nearest to the player kept, light colour (**random** blend), light position; the buzz loop at the nearest; zap: timer 0 and `floor_contact` or `floor_flags` with bit 0x8000000 and `is_stable` → the actor moved to the player, `hit(3)`, `electric_zap`, `request_constant(5, …)`, timer := `placement_value` / 10, flash centre (T4) and C27; timer done → C29, `stop_loops`; else the zap loop and C28 below 30 % | none (the variant's division is int to float) | – | none | variants 0, 10, 0x1FF; `running` 3, 4 | – | – |
| C27 | `func_808005E0_chfactorysparkroom` (C26) | block 0 room lights, T4 | four `allocate_light` at **four ROM points** (the centre is only stored in T4), `set_light_radii`, `set_light_flags`, `set_light_lit`, `set_light_colour` (ROM) | none | – | none | – | – | – |
| C28 | `func_808006D0_chfactorysparkroom` (C26) | room lights | per light a **random** blend scaled by `blend` between the two ROM colours (`lerp_int_rgb`, `set_light_colour`) | none | – | none | blend in [0, 1] | – | – |
| C29 | `func_808007E0_chfactorysparkroom` (C26) | room lights | four `free_light`, set to none | none | – | none | – | – | – |
| C30 | `func_80800838_chfactorysparkroom` draw | `rotation.y`, `scale` (writes, O8: the actor's own fields) | per running spark its model at the path point with a **random** part selector; while the zap timer is above 30 %: arcs to ten `anchor_position`s of the player (`yaw_towards_point`, `pitch_between_points`, `distance` as the scale), each a `draw_model` with a **random** selector; rotation and scale are **not** restored | none | – | none | – | – | the draw writes the actor (kept) |
| C31 | `func_80800B60_chfactorysparkroom` end spark (C26) | spark i, local word 7 | `free_light`, **random** rest time, running −1 | none | – | none | – | – | – |
| C32 | `func_80800BE0_chfactorysparkroom` start spark (C26) | spark i, local word 7 | **random** direction (from / to), active time from the spans, `allocate_light` and its settings, running +1 | none | – | none | – | – | – |
| C33 | `func_80800D30_chfactorysparkroom` on remove | the buzz loop byte | `kind_value` times: `stop_loop` of the byte, the byte := 0 (the first call stops it, the rest stop handle 0) | none | – | none | `kind_value` 0, 1, 16 | – | – |
| C34 | `func_80800D90_chfactorysparkroom` message | – | `ACTIVATED` → C35, 1; else 0 | none | – | none | – | – | – |
| C35 | `func_80800DC8_chfactorysparkroom` reset | block 0, local word 7, `target_yaw` | running := 0, zap timer 0, each spark: light none, **random** rest, active 0; room lights none | none | – | none | – | – | – |
| C36 | `chfactorysparkroom_entrypoint_0` | – | controller descriptor | – | – | – | – | – | – |
| C37 | `func_80800E94_chfactorysparkroom` light switch first update | – | `set_tint_from_ambient`, `set_prop_flag`, `switch::bind_flag(0xA2F)` | none | – | none | – | – | [D] returns `s32` without a value: the framework ignores it |
| C38 | `func_80800EC8_chfactorysparkroom` light switch message | flags 0x1BD, 0x1BC, 0xA04, behaviour bit 30 | `SWITCH_PRESSED` (no library: an N-2 member with hooks of its own, P1-16): 0x1BD set and 0x1BC clear → set 0xA04, `start_cutscene(0x10D, 0x41)`; 0x1BD set → `announce`, `start_dialog(0x1365, options 7)`, clear 0x1BD, `defer_message(0)`; else bit 30 clear → set it, `announce`, `start_dialog(0x133C)`; `AFTER_LOOP` → spawn the rotor 0x47C at a ROM point; other → `switch::on_message` | none | – | none | the flags' four cases | – | – |
| C39 | `chfactorysparkroom_entrypoint_1` | – | switch descriptor (library update) | – | – | – | – | – | – |

Exceptions: O6 none (C4/C5/C7 return; C27's centre is an input);
O7: none.

## 3. State

| Original | What | Rust |
|---|---|---|
| belt local words 0, 1, 7 | shot timers, speed | T1 `QcBeltLocal` |
| belt `kind_index` (+0x79 bits 7..4) | spawn countdown | the neutral view (group §0.2, L1) |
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
room_lights: [Option<LightId>; 4] }`, `SparkRoomLocal`,
`FlashCentre`, `SparksData`; state modules `belt_state`, `fan_state`,
`piston_state`, `spark_room_state`.

- `paces` is indexed from the end (C4): the porter keeps the ROM order
  and indexes `len − 1 − (count − 1)`, the table's row for count 0 being
  the last [A: checked against the symbol's size].
- A spark's path is main's `subsystems::paths::PathId`
  (`find_path_at_point`); `paths::registry::path` reads it back.

## 5. Functions

| Id | Original | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_80800000_chtoxicroombits` | `product_on_message` | message hook | C1 | fixed |
| F2 | `func_808001D4_chtoxicroombits` | `product_draw` | draw hook | C2 | fixed |
| F3 | `chtoxicroombits_entrypoint_0` | `product_entry` / `_info` | pub | C3 | fixed |
| F4 | `func_80800410_chtoxicroombits` | `fn spawn_interval(world) -> u8` | private | C4 | preferred |
| F5 | `func_80800458_chtoxicroombits` | `fn belt_speed(world) -> f32` | private | C5 | preferred |
| F6 | `func_808004C8_chtoxicroombits` | `fn set_remaining(world, count: u32)` | private | C6 | preferred |
| F7 | `func_808004F0_chtoxicroombits` | `fn remaining(world) -> u32` | private | C7 | preferred |
| F8 | `func_80800540_chtoxicroombits` | `belt_first_update` | hook | C8 | fixed |
| F9 | `func_80800630_chtoxicroombits` | `belt_update` | hook | C9 | fixed |
| F10 | `func_80800960_chtoxicroombits` | `fn spawn_next_product(world, actor)` | private | C10 | preferred |
| F11 | `func_80800A2C_chtoxicroombits` | `belt_draw` | draw hook | C11 | fixed |
| F12 | `func_80800BE4_chtoxicroombits` | `fn push_player_along(world, actor) -> bool` | private | C12 | preferred |
| F13 | `func_80800CB0_chtoxicroombits` | `belt_on_message` | message hook | C13 | fixed |
| F14 | `chtoxicroombits_entrypoint_1` | `belt_entry` / `_info` | pub | C14 | fixed |
| F15 | `func_80800000_chtoxicroomprops` | `fan_update` | hook | C15 | fixed |
| F16 | `func_8080030C_chtoxicroomprops` | `fan_on_message` | message hook | C16 | fixed |
| F17 | `func_80800390_chtoxicroomprops` | `fn spin(world, actor, delta: f32)` | private | C17 | preferred |
| F18 | `chtoxicroomprops_entrypoint_0` | `fan_entry` / `_info` | pub | C18 | fixed |
| F19 | `func_80800650_chtoxicroomprops` | `rotor_first_update` | hook | C19 | fixed |
| F20 | `func_80800670_chtoxicroomprops` | `rotor_update` | hook | C20 | fixed |
| F21 | `chtoxicroomprops_entrypoint_1` | `rotor_entry` / `_info` | pub | C21 | fixed |
| F22 | `func_80800700_chtoxicroomprops` | `piston_first_update` | hook | C22 | fixed |
| F23 | `func_80800758_chtoxicroomprops` | `piston_update` | hook | C23 | fixed |
| F24 | `chtoxicroomprops_entrypoint_2` | `piston_entry` / `_info` | pub | C24 | fixed |
| F25 | `func_80800000_chfactorysparkroom` | `spark_room_first_update` | hook | C25 | fixed |
| F26 | `func_8080013C_chfactorysparkroom` | `spark_room_update` | hook | C26 | fixed |
| F27 | `func_808005E0_chfactorysparkroom` | `fn update_room_lights(world, actor, centre: &Vec3)` | private | C27 | preferred |
| F28 | `func_808006D0_chfactorysparkroom` | `fn flicker_room_lights(world, actor, blend: f32)` | private | C28 | preferred |
| F29 | `func_808007E0_chfactorysparkroom` | `fn free_room_lights(world, actor)` | private | C29 | preferred |
| F30 | `func_80800838_chfactorysparkroom` | `spark_room_draw` | draw hook | C30 | fixed |
| F31 | `func_80800B60_chfactorysparkroom` | `fn end_spark(world, actor, index: usize)` | private | C31 | preferred |
| F32 | `func_80800BE0_chfactorysparkroom` | `fn start_spark(world, actor, index: usize)` | private | C32 | preferred |
| F33 | `func_80800D30_chfactorysparkroom` | `spark_room_on_remove` | hook | C33 | fixed |
| F34 | `func_80800D90_chfactorysparkroom` | `spark_room_on_message` | message hook | C34 | fixed |
| F35 | `func_80800DC8_chfactorysparkroom` | `fn reset_sparks(world, actor)` | private | C35 | preferred |
| F36 | `chfactorysparkroom_entrypoint_0` | `spark_room_entry` / `_info` | pub | C36 | fixed |
| F37 | `func_80800E94_chfactorysparkroom` | `light_switch_first_update` | hook | C37 | fixed |
| F38 | `func_80800EC8_chfactorysparkroom` | `light_switch_on_message` | message hook | C38 | fixed |
| F39 | `chfactorysparkroom_entrypoint_1` | `light_switch_entry` / `_info` | pub | C39 | fixed |
| F-v1, F-v2 | – | `fn buzz_loop(world, actor) -> LoopHandle`, `fn zap_timer(world, actor) -> f32` | private views | C25, C26, C33 | fixed (Q-5-4) |

39 functions. Services: `QualityControlServices`,
`QualityControlSparksServices` (`tannoy.md` §0.4); the libraries
`electric_sparks::electric_zap`, the exploder, the switch and
`TannoyWorld` are on main and called directly.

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
- Random: C15, C17, C26's colour blend, C28, C30, C31, C32, C35 (draw order as the C).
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
- [x] No type duplicated (`LoopHandle` from the stand-ins, `LightId` from main).
- [x] Declarations compile.
- [ ] Not checked: implicit float-to-int stores beyond the explicit casts
      (the porter confirms against the assembly); `paces`' row count.
