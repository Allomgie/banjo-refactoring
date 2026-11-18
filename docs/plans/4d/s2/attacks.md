# Plan: the pair's attacks — `actors::player::states::{beak_barge, beak_buster, bill_drill, breegull_bash, claw_swipe, rat_a_tat_rap}` (S2 unit 4; from `bs/bbarge.c`, `bs/bbuster.c`, `bs/bbilldrill.c`, `bs/breegullbash.c`, `bs/claw.c`, `bs/bpeck.c`; decomp dd255b2)

The group's progress note, cut and questions are in `crouch_cluster.md`
(U1). Byte views follow Q-4dS2-1 as answered (P1-02: through 4c-3's
`StateScratch::byte` / `set_byte`), handles in the scratch Q-4dS2-2 (a)
(P2-146).

## 1. Summary

Six attack states, one module each (the mapping's): the beak barge
(0x13: wind-up, wait, dash, slow down, recovery), the beak buster (0x0F:
stop in the air, hover, slam, impact, bounce; chains into the bill drill),
the bill drill (0xB6: spin, slam, drill with light, smoke and dust,
bounce), the breegull bash (0x189: the backpack swung as a club, a hit
sphere anchored to the backpack, two rings of dust), the claw swipe (0x06:
three swipe windows, chains into the bash) and the rat-a-tat rap (0x11:
pecks in the air). Each state is one table of four with its own phase
setter where the original has one. No session, no family memory; the
buster and the bill drill keep bytes in the scratch (byte views) and the
bill drill a light and two sound sources.

## 2. Contract (ids C)

Common to every row: the hooks take `(world, player)`; one `set_state`
at the end of each update; **no stop point** (no float to integer
conversion in the six TUs); one random draw (C13); no wrap except the
byte counters' (`wrapping_add`, never reached: the tests stop at 4).

| Id | Original(s) (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `bsbbarge_setSubstate` (C2, C3) | w word 1 := phase (last), float 0 (the dash speed), flags 0x0A to 0x0C, 0x20, step timers 0, 1 | 2: flag 0x0A clear → flag 0x0C set and speed 850, else 500; step timer 1 := 0.01. 3: turn mode 1, `set_end_and_duration(0.565, 1.0)`, target := speed, horizontal velocity (yaw ideal, target), `play_voice_with_volume(0x3FF, 0.558, 0x55F0)`, `set_dust_mode(2)`, flag 0x20 set. 4: `(0.6, 2.0)`, step timer 0 := 0.1. 5: `(1.0, 1.5)`, dust mode 1. 1 and others: only the word | none | – | none | phase 1 to 5 | – | – |
| C2 | `bsbbarge_init`, `bsbbarge_end` (row 0x13) | init: controller reset, smooth off, animation 0x1C, 1.0, subrange 0..0.375, playback 1, start; `set_modes(1, 3, 3, 14)`; yaw bounded speed (300, 6.5); target yaw := ideal; target speed × 0.3; horizontal velocity; expression 1; flags 0x20, 0x0A, 0x0B, 0x0C clear; `HitSpheres::save`, `set_bone(2, 3)`, `set_radius(2, 40)`; word 1 := 0; C1(1). End: `restore`, `use_ability(0x41)`, expression 0, flag 0x20 clear, dust mode 1 | as listed | none | – | none | – | – | – |
| C3 | `bsbbarge_update` (row 0x13; the matching body, not the decomp's `NONMATCHING` alternative) | r B, word 1, timers, flags, the controller, float 0 | B released → flag 0x0A. 1: at 0.1392 `play_squawk`; stopped → C1(2). 2: `count_down(1)`; flag 0x0B clear and timer 1 below 0.1 → `play_effect_with_volume(0x4400 when flag 0x0C else 0x442D, 1.0, 0x7530)`, flag 0x0B set; timer 1 zero → C1(3). 3: target := speed; stopped → C1(4). 4: `count_down(0)`; flag 0x0C clear or timer 0 zero → speed −= 80; target := speed; speed < 200 → C1(5). 5: not stable → FALL 0x2F; at 0.7 → speed := 0, flag 0x20 clear; target := speed; at 0.9193 → LANDING 0x20. Then flag 0x20 → `area_hit_at_player(50)`; water → 0x4C | none | – | none | word 1: 1 to 5 | – | – |
| C4 | `bsbbuster_setSubstate` (C5, C6) | w the phase byte **first**, the controller, physics, flags, bytes, float 0 | 2: duration 0.4. 3: `reset_gravity`, terminal −5000, gravity −20000, vertical 2300, target 0, hit byte := 1. 4: flag 0x27 set, `impact_shake_quiet(3, 2)`, footstep `step(0)`, `landing_rings(0.0)`, `set_velocity(None)`, gravity 0, target 0, `area_hit_at_player(150)`, hit byte := 2, float 0 := 0.09. 5: flag 0x23 → vertical 400, gravity −800, else 730, −2110; `set_end_and_duration(0.7299, 1.9)` | none | – | none | phase 1 to 5 | – | – |
| C5 | `bsbbuster_init`, `bsbbuster_end` (row 0x0F) | init: reset, smooth off, animation 0x1D, 1.02, subrange 0..0.455, playback 1, start; `set_modes(1, 1, 3, 6)`; gravity 0; target 0; `set_velocity(None)`; expression 1; flags 0x23, 0x21, 0x27 clear; the seven bytes 0 and float 0 := 0.0001 (the original's order); C4(1). End: `reset_gravity`, `reset_terminal_velocity`, expression 0, flags 0x21, 0x27 clear | as listed | none | – | none | – | – | – |
| C6 | `bsbbuster_update` (row 0x0F) | r the animation, phase byte, Z, ability 0x19, velocity, displacement, flags, invulnerability; w bytes, float 0, flag 0x21 | at 0.24 `play_squawk`. 1: `apply_walk_speed` (S1); stopped → C4(2); at 0.3637 and Z held and `ability_learned(0x19)` → BILL_DRILL 0xB6. 2: walk speed; float 0 −= delta; ≤ 0 → C4(3). 3: sound byte 0 and velocity y < 0 → `play_effect_with_volume(0x442F, 1.2, 0x7530)`, byte += 1; voice byte 0 and `about_to_land(0x8C)` → `play_voice(0x40D, 1.0)`, += 1; rumble byte 0 and `about_to_land(0x4B)` → `rumble(Fading { 1.0, 0.7, 0.2 })` (4c-2), += 1; landed byte := flag 0x08; `abs(displacement.y) < 1` → still += 1, else 0; hit byte 2 → 0; stable or landed byte or still ≥ 4 → C4(4) and `fall_damage` true → 0x72. 4: flag 0x27 clear; hit byte := 0; invulnerability state 1 → `make_invulnerable(0.9)`; float 0 −= delta, ≤ 0 → C4(5). 5: walk speed; stopped → `set_end_and_duration(0.74, 15.0)`; stable → subrange 0..1, 1.9, playback 1, LANDING 0x20. Then water → 0x4C; hit byte not 0 → flag 0x21 set, else clear | none | – | the still counter (`wrapping_add`) | phase byte 1 to 5 | – | – |
| C7 | `func_80800000_bsbbilldrill` (C9), `func_80800008` (C10), `func_808000C0` (C8, C9) | r, w word 3 (the light) | `_0000`: word 3 := none. `_0008`: `map_light_state` > 0: none → `allocate`, `set_radii_pair(80, 350)`, `set_flags(0x0B)`; point := position, y − 10; `set_position`; `set_color(BILL_DRILL_LIGHT_COLORS[masked(1)])` (the frame parity, `bt_core::time`). `_00C0`: light → word 3 := `fade_out_light(light, 0.6, flags 2)` (L5) | none | [D] the duration as float bits | none | – | – | – |
| C8 | `func_808002DC_bsbbilldrill` (K&R definition; C9, C10) = the phase setter | w byte 0 (phase) **first**, floats 0 (spin angle), 1 (spin speed), neck stretch, step timer 0, the sources, physics, hit sphere 1's height, position, flags | 1: angle := yaw, speed := 0, neck 0, timer 0.3, spin source byte := `start_source(None, DRAGON or NORMAL spin script)` by `is_dragon_kazooie`, still byte := 0. 2: speed 1500, neck 1, timer 0.15. 3: `play_voice_with_volume(0x442F, 1.2, 30000)`, terminal −5000, gravity −20000, vertical 2300, target 0, `set_height(1, −100)`. 4: `set_pending((0, 80 − height_above_floor, 0))`, `landing_rings(−height_above_floor)`, flag 0x26 set, gravity 0, `set_velocity(None)`, timer 0.8, `rumble(Envelope { 1.0, 0.7, 0.01, 0.1, 0.7, 0.4 })` [D: the fifth is a `double` literal in the call: the porter confirms the conversion], `impact_shake_quiet(3, 2)`, landing source byte := `start_source(None, IMPACT script)`, `play_voice(0x40D, 1.0)`. 5: `set_height(1, 0)`, flag 0x22 clear, `set_drawn_yaw(yaw)`, vertical 730, gravity −2400, `set_end_and_duration(0.7299, 2.1)`, C7 fade | none | the three sound scripts: ROM tables (T2) | none | phase 1 to 5 | – | – |
| C9 | `bsbbilldrill_entrypoint_0`, `_1` (end, init; row 0xB6) | end: facing 1, `set_pivot_height(0)`, neck 1, `reset_gravity`, `reset_terminal_velocity`, expression 0, flags 0x22, 0x26 clear, `restore`, C7 fade. Init: reset, smooth off, 0x61, 1.02, start 0.3637, subrange 0..0.4546, playback 1, start; `set_modes(1, 1, 3, 6)`; gravity 0; target 0; expression 1; flags clear; facing 3; `save`; the three bytes 0; C8(1); C7 clear | as listed | none | – | none | – | – | – |
| C10 | `bsbbilldrill_entrypoint_2` (row 0xB6 update) | r phase byte, step timer 0, displacement, velocity, water | 1: C12 slow; t := timer 0; spin speed := `remap_clamped(t, 0, 0.3, 1500, 50)`; C11; neck := `remap_clamped(t, 0, 0.3, 1, 0)`; `count_down(0)` → C8(2). 2: C12, C11, count down → C8(3). 3: still byte as C6; C11; velocity y < 0 → flag 0x22; water → 0x4C, **else** `about_to_land(0x50)` or still ≥ 4 → `fall_damage` → 0x72 else C8(4). 4: flag 0x26 clear; C11; C13 smoke; C14; C13 dust; C7 light; count down → C8(5). 5: `apply_walk_speed`; water → 0x4C; stable → `set_end_and_duration(1.0, 1.9)`, LANDING 0x20 | none | – | still byte | phase 1 to 5 | – | – |
| C11 | `func_808005C0_bsbbilldrill` (C10) | r, w float 0 | angle += speed × delta; `set_drawn_yaw(angle)` (the angle is not normalised: as the original) | none | – | none | – | – | – |
| C12 | `func_80800298_bsbbilldrill` | – | `apply_walk_speed`; target speed × 0.1 | none | – | none | – | – | – |
| C13 | `func_80800158`, `func_8080019C`, `func_80800250` (bill drill, C10) | r position, **one random draw** | `_0158`: `run_particle_script(slot_emitter(9), point, None, 1.0, BILL_DRILL_DUST)` → the emitter [D: `int` without `return`, the run's result in v0; 1.0 passed as float bits]. `_019C`: scale := 0.15 when `next_unit() ≤ 0.2` else 0.09 (the draw first); point := position, y − 80; emitter := `_0158`; start and end size ranges (scale, scale); `spawn(2)`. `_0250`: point y − 80; `spawn(spawn_smoke_puff(point), 1)` (L5 F14, `EffectsWorld`; 4c-5 calls it `smoke_emitter`) | none | the dust script: a ROM table (T2) | none | – | – | – |
| C14 | `func_80800100_bsbbilldrill` (C10) | r, w the model's pivot height | height 0 → 8; `set_pivot_height(−height)` (the sign flips each frame: the drill's shake) | none | – | none | – | – | – |
| C15 | `func_80800000_bsbreegullbash`, `func_808000A4` (C17) | r the backpack point | puff: speed × 0.51; point := `backpack_point(2)`, y − 20; velocity := (`xz_direction(angle, speed)`, vy); `spawn_puff(point, velocity, 0.1, 0.8, 0.7)`. Rings: angle 0, 60, … while < 359 (six, the angle in `f32`): puff(angle, 730, 100); again with `normalize_degrees(angle + 30)`, 430, 40 | none | – | none | – | – | – |
| C16 | `func_808001B4`, `func_808001D4_bsbreegullbash` (C17, C18) | r, w backpack state, hit sphere 2 | `_01B4`: `set_backpack_state(7)`. `_01D4`: backpack state not 1 [D: `get_state` without the player] → state 1, `set_anchor(2, None)`, `set_radius(2, 0)` | none | – | none | – | – | `_01D4`'s `int` result: none |
| C17 | `bsbreegullbash_entrypoint_2` (row 0x189 update) | r the animation, backpack state; w flag 0x3E, hit sphere 2, sounds | at nine marks [D: each mark passed as float bits through K&R], in this order: m1 and backpack state 7 → flag 0x3E set, `set_radius(2, 60)`, `set_anchor(2, Some(backpack_point))`, `set_bone(2, 2)`; m2 → C16 state 7; m3 → `play_effect_random(0x4595, 1.0, 1.1, 0x55F0, 0x55F0)`; m4 → `play_sound(0x416, 1.0, 0x55F0)`; m5 → `play_effect_random(0x4596, 1.0, 1.1, 0x7FFF, 0x7FFF)`; m6 → `play_voice_with_volume(0x3EA, 1.0, 0x55F0)`; m7 → `impact_shake(3, 2)`, `set_radius(2, 180)`, C15 rings; m8 → `set_radius(2, 0)`, flag 0x3E clear; m9 → C16 reset; stopped → 1; water → 0x4C | none | the marks are code literals | none | – | – | – |
| C18 | `bsbreegullbash_entrypoint_0`, `_1` (end, init) | end: `restore` [D: without the player], C16 reset, flag 0x3E clear. Init: `play_once_smooth(0x20, 1.75)`, `set_modes(1, 1, 3, 6)`, target yaw, `save`, `set_anchor(2, None)`, `set_radius(2, 0)`, target 0 | – | none | – | none | – | – | – |
| C19 | `bsclaw_entrypoint_0` to `_2` (row 0x06) | end: `restore` [D], `use_ability(0x47)`, flag 0x1F clear, expression 0. Init: `play_once_smooth(5, 1.4)`, `set_modes(1, 1, 1, 2)`, target yaw, target 80, flag 0x1F clear, expression 1, step timer 0 := 0.24 when `ability_learned(0x32)` else 0, `save`, `set_bone(2, 3)`, `set_radius(2, 40)`. Update: t := animation timer; timer 0 not 0.0 and B pressed → BREEGULL_BASH; `count_down(0)`; at 0.5129 horizontal velocity (yaw, 360); at 0.6539 target 0; flag 0x1F set while one of three windows holds (each: a mark **or** an open range of the timer, the original's short-circuit order), else clear; at 0.5788 target 0; voice 0x442C at 0.1188 (1.13), 0.2888 (1.1), 0.5 (1.32); stopped → 1; water → 0x4C; A pressed → `jump_state`; last wins | – | none | the windows' bounds are code literals | none | – | – | – |
| C20 | `bsbpeck_entrypoint_0` (row 0x11 enter) | r previous state, fall mode | word 2 := 1 when the previous state is 8 or 0x95 (the original's test of six comparisons reduces to that: no call inside, ported reduced with a note), else 0; fall mode 1 → `set_fall_mode(2)`; `play_once(0x1A, 0.2)`; `set_modes(1, 3, 1, 6)`; yaw bounded (1200, 10); expression 1; gravity −1400; vertical 120; `save`; `set_radius(0, 35)`, `(1, 42)`; `set_orbit(1, −38, 0, 105)`, `set_orbit(0, −38, 0, −7)`; word 1 := 0; word 0 := 0; flag 0x2A set | – | none | – | none | – | – | – |
| C21 | `func_80800168_bsbpeck` (C22) | r, w word 1 (pecks) | pitch: 0 → 1.13, 1 → 1.1, 2 → 1.32, else 1.0; flag `HAS_PECKED` set; `play_voice(0x442C, pitch)`; vertical 120; word 1 += 1 | none | – | none | – | – | – |
| C22 | `bsbpeck_entrypoint_1`, `_2` (update, exit) | update [D: the controller without the player]: `apply_walk_speed`; word 2 → target × 0.1; word 0 = 0: at the first mark [D: float bits] → animation 0x19, start 0, 0.35, playback 2, start, word 0 := 1, float 0 := 0.5; = 1: two marks → C21 each; float 0 −= delta, < 0 → reset, smooth off, 0x1A, direction 0, 0.2, playback 1, start, word 0 := 2; = 2: stopped → FALL 0x2F. Stable → `refresh_footsteps`, 1; water → 0x4C. Exit: flag 0x2A clear, `use_ability(0x46)`, `restore`, expression 0, `reset_gravity` | – | none | – | none | word 0: 0 to 2 | – | – |
| C23 | the getters: `bsbbarge_entrypoint_0`, `bsbbuster_entrypoint_0`, `bsbbilldrill_entrypoint_3`, `bsbreegullbash_entrypoint_3`, `bsclaw_entrypoint_3`, `bsbpeck_entrypoint_3` | – | – | none | every interrupt entry `func_80099B94`; the bill drill's table has six words (two zeros), the getter reads four | none | script 0..3 | `Call::address_of` | – |

Bugs and quirks (category D, the porter confirms from the assembly):
the K&R calls without the player (C16, C18, C19's `restore`, C22's
controller); the float bit patterns through K&R (C7's duration, C13's
scale, C17's nine marks and two pitches, C22's three marks); C8's
`double` fifth argument; C13's `int` without `return`; C20's tautology
(reduced). None is a game bug that needs a DEVIATIONS row.

Exceptions: O6: none. O7: the phase byte written first in C4 and C8,
last in C1 (as each original). O8, O9: none.

## 3. State (ids T)

| TU | Original | Becomes |
|---|---|---|
| bbarge | +0x160 word 1 (phase), +0x16C float 0 (dash speed) | `barge_phase(_mut)`, `barge_speed(_mut)` |
| bbuster | +0x15C bytes 0 (fall sound played), 1 (landed: flag 0x08), 2 (hit mode 0 to 2), 3 (rumbled); +0x160 bytes 0 (still frames), 1 (phase), 2 (voice played); +0x16C float 0 (timer) | byte views (Q-4dS2-1, P1-02): `buster_fall_sound`, `buster_landed`, `buster_hit`, `buster_rumbled`, `buster_still`, `buster_phase`, `buster_voice` with `set_…`; `buster_timer(_mut)` |
| bbilldrill | +0x15C bytes 0 (phase), 1 (still frames); +0x160 byte 0 (the landing source); +0x164 byte 0 (the spin source); +0x168 word 3 (the light); +0x16C float 0 (spin angle), +0x170 float 1 (spin speed) | byte views `drill_phase`, `drill_still`; `drill_landing_source(scratch) -> SourceId` / `set_…`, `drill_spin_source` (Q-4dS2-2 (a): the byte as it is); `drill_light(scratch) -> Option<LightId>` / `set_drill_light`; `drill_angle(_mut)`, `drill_spin_speed(_mut)` |
| bpeck | +0x15C word 0 (phase), +0x160 word 1 (pecks), +0x164 word 2 (from the trot), +0x16C float 0 (hold timer) | `peck_phase`, `peck_count`, `peck_from_trot`, `peck_hold(_mut)` |
| breegullbash, claw | none (flags, step timer 0, hit spheres) | – |

No `StateMemory` variant; no word read by another family.

## 4. Types (ids T)

- **T1 the byte views** (Q-4dS2-1, P1-02): `fn <state>_<byte>(scratch) -> u8`
  and `fn set_<state>_<byte>(scratch, u8)`, each a one-line call of 4c-3's
  `StateScratch::byte(index)` / `set_byte(index, value)` with the byte's
  index from +0x15C (word × 4 + byte); the original's byte order is
  written once, in 4c-3, not in the views [fixed by the answer].
- **T2 ROM tables** (initialised data of the overlays, read through
  `bt_assets`, values not in the plan) [fixed]: `BILL_DRILL_LIGHT_COLORS:
  [[u32; 3]; 2]` (`D_80800AB0`), `BILL_DRILL_DUST: [i16; 36]` (`D_80800AC8`,
  the decomp's `int[18]`: a particle script, `run_script`'s `&[i16]`),
  `BILL_DRILL_SPIN_SOUND`, `BILL_DRILL_SPIN_SOUND_DRAGON`,
  `BILL_DRILL_IMPACT_SOUND` (`D_80800B10`, `B30`, `B50`: sound scripts,
  4c-5's `SoundScriptRef`).
- **T3 phase words** stay raw (O3); the buster's and the drill's phases
  are bytes. No enum (the setters take the number, as U2).

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F1 | `bsbbarge_setSubstate` | `fn set_barge_phase<W>(world, player, phase: u32)` | ported | C1 | preferred |
| F2 | `bsbbarge_end`, `bsbbarge_init`, `bsbbarge_update` | `beak_barge_exit`, `beak_barge_enter`, `beak_barge_update` | ported | C2, C3 | fixed |
| F3 | `bsbbarge_entrypoint_0` | `beak_barge_hook` | ported (getter) | C23 | fixed |
| F4 | `bsbbuster_setSubstate` | `fn set_buster_phase<W>(world, player, phase: u8)` | ported | C4 | preferred |
| F5 | `bsbbuster_end`, `_init`, `_update` | `beak_buster_exit`, `_enter`, `_update` | ported | C5, C6 | fixed |
| F6 | `bsbbuster_entrypoint_0` | `beak_buster_hook` | ported (getter) | C23 | fixed |
| F7 | `func_80800000_bsbbilldrill` | `fn clear_drill_light(scratch)` | ported | C7 | preferred |
| F8 | `func_80800008_bsbbilldrill` | `fn update_drill_light<W>(world, player)` | ported | C7 | preferred |
| F9 | `func_808000C0_bsbbilldrill` | `fn fade_drill_light<W>(world, player)` | ported [D] | C7 | preferred |
| F10 | `func_80800100_bsbbilldrill` | `fn shake_drill_pivot<W>(world, player)` | ported | C14 | preferred |
| F11 | `func_80800158_bsbbilldrill` | `fn drill_dust_emitter<W>(world, point: &Vec3) -> EmitterId` | ported [D] | C13 | preferred |
| F12 | `func_8080019C_bsbbilldrill` | `fn throw_drill_dust<W>(world, player)` | ported (random draw) | C13 | preferred |
| F13 | `func_80800250_bsbbilldrill` | `fn puff_drill_smoke<W>(world, player)` | ported | C13 | preferred |
| F14 | `func_80800298_bsbbilldrill` | `fn slow_drill_walk<W>(world, player)` | ported | C12 | preferred |
| F15 | `func_808002DC_bsbbilldrill` | `fn set_drill_phase<W>(world, player, phase: u8)` | ported | C8 | preferred |
| F16 | `func_808005C0_bsbbilldrill` | `fn spin_drill<W>(world, player)` | ported | C11 | preferred |
| F17 | `bsbbilldrill_entrypoint_0`, `_1`, `_2` | `bill_drill_exit`, `_enter`, `_update` | ported | C9, C10 | fixed |
| F18 | `bsbbilldrill_entrypoint_3` | `bill_drill_hook` | ported (getter) | C23 | fixed |
| F19 | `func_80800000_bsbreegullbash` | `fn bash_dust_puff<W>(world, player, angle: f32, speed: f32, vertical: f32)` | ported | C15 | preferred |
| F20 | `func_808000A4_bsbreegullbash` | `fn bash_dust_rings<W>(world, player)` | ported (K&R definition) | C15 | preferred |
| F21 | `func_808001B4_bsbreegullbash` | `fn raise_backpack<W>(world, player)` | ported | C16 | preferred |
| F22 | `func_808001D4_bsbreegullbash` | `fn lower_backpack<W>(world, player)` | ported [D] | C16 | preferred |
| F23 | `bsbreegullbash_entrypoint_0`, `_1`, `_2` | `breegull_bash_exit`, `_enter`, `_update` | ported | C17, C18 | fixed |
| F24 | `bsbreegullbash_entrypoint_3` | `breegull_bash_hook` | ported (getter) | C23 | fixed |
| F25 | `bsclaw_entrypoint_0`, `_1`, `_2` | `claw_swipe_exit`, `_enter`, `_update` | ported | C19 | fixed |
| F26 | `bsclaw_entrypoint_3` | `claw_swipe_hook` | ported (getter) | C23 | fixed |
| F27 | `bsbpeck_entrypoint_0` | `rat_a_tat_rap_enter` | ported | C20 | fixed |
| F28 | `func_80800168_bsbpeck` | `fn peck_once<W>(world, player)` | ported | C21 | preferred |
| F29 | `bsbpeck_entrypoint_1`, `_2` | `rat_a_tat_rap_update`, `_exit` | ported | C22 | fixed |
| F30 | `bsbpeck_entrypoint_3` | `rat_a_tat_rap_hook` | ported (getter) | C23 | fixed |

41 functions: all 41 ported (one original each; the hooks three per
row); none merged, split, deferred or dropped. No planned helper without
an original. Thin hooks: one per state, "the table's entry
`func_80099B94`" (`beak_barge_interrupt`, … six).

World: one bundle per module (`BeakBargeBounds`, …): `PlayersState` +
`StateMachineWorld` + `PlayerInputWorld` + `PlayerStatesWorld`
(`apply_walk_speed`, S1's §5.2 row) + 4c's movement, appearance
(animation, model, backpack, bone overrides), effects (dust, sounds,
footsteps, shake), vitals (`fall_damage`, `set_fall_mode`, the
invulnerability) and input (`rumble`) services + `ProgressWorld`
(`use_ability`, `ability_learned`); the bill drill also `EffectsWorld`
(`fade_out_light`, `spawn_smoke_puff`), 4b-1's `map_light_state` and the
engine's light list, emitters and random generator (`EngineWorld`,
R-lower form 1).

## 6. The cut

Six files, one per mapping module: `states/beak_barge.rs` (F1 to F3),
`beak_buster.rs` (F4 to F6), `bill_drill.rs` (F7 to F18, T2's tables),
`breegull_bash.rs` (F19 to F24), `claw_swipe.rs` (F25, F26),
`rat_a_tat_rap.rs` (F27 to F30). Longest: `bsbbuster_update` (103 lines of
C) becomes `beak_buster_update` over one private function per phase arm
3 and 4 (`buster_falling`, `buster_impact`: about 35 and 15 lines);
`bsbbarge_update` (76) keeps its `match` with arm 2 as a private
function; the bill drill's update (69) and phase setter (56) stay whole
(under 80 lines in Rust).

## 7. Idioms

- Byte views: `set_buster_still(s, buster_still(s).wrapping_add(1))`;
  never `scratch.words[i]` in a hook.
- `if let Some(light) = drill_light(scratch) { … }`; the light list's
  `allocate` gives the 1-based id.
- C15's loop: `let mut angle = 0.0f32; while angle < 359.0 { …; angle +=
  60.0; }` (the `f32` accumulation as the original).
- C19's windows: one boolean expression in the original's short-circuit order
  (no side effect in it).
- `fall_damage(world, player)` returns 4c-2's pair; the test is its
  first element (the original's return value), the second unused.

## 8. Names (ids N)

| Original | Name | |
|---|---|---|
| N1 the TUs | the mapping's modules (`beak_barge`, `beak_buster`, `bill_drill`, `breegull_bash`, `claw_swipe`, `rat_a_tat_rap`) | fixed |
| N2 the states | `BEAK_BARGE` 0x13, `BEAK_BUSTER` 0x0F, `BILL_DRILL` 0xB6, `BREEGULL_BASH` 0x189, `CLAW_SWIPE` 0x06, `RAT_A_TAT_RAP` 0x11 (U1 §8) | preferred |
| N3 the hooks | `<state>_<script>` (`beak_barge_enter`); the originals' `end`, `init`, `update` are exit, enter, update | fixed |
| N4 flags | 4c-2 `PlayerFlagId` (`HAS_PECKED` 0x05 exists, S1 reads it for the air flap; 0x0A to 0x0C, 0x1F, 0x20 to 0x27, 0x2A, 0x3E: the decomp's `BA_FLAG_*` meanings, 0x20 `ATTACK_ACTIVE`; declared by 4c-2, the owner, as (P) names from those meanings, P1-05; no raw bit in the port) | preferred |
| N5 T2 | as listed | preferred |

## 9. For the specification and the adapter

- Stubs: `apply_walk_speed`, `fall_damage`, `rumble`, `start_source`,
  `fade_out_light`, `spawn_smoke_puff`, `map_light_state`, the light list,
  the emitters, `backpack_point` (also as the sphere's anchor: the
  adapter compares the anchor's function), `jump_state`, `use_ability`,
  `ability_learned`.
- Random: C13's draw from the game's generator (the oracle's seed; one
  draw per frame of phase 4).
- Threshold bands: every animation mark (±1 ulp; the bash's and the
  peck's marks are the bits the porter reads), C3's 200 and 80 steps,
  C6's still counter 3 / 4, `abs(y)` at 1.0, the timers at 0.0 and the
  smallest positive, C13's 0.2.
- Special values: the barge's B released and not, flag 0x0C on and off;
  `is_dragon_kazooie` true and false; the light none and set; the frame
  parity 0 and 1; the backpack state 1, 7, other; the peck's previous
  states 8, 0x95, 5, 0x2F, 0x3D, 0x57 and another; ability 0x32 learned
  and not.
- Getters: `Call::address_of`.

## 10. Considered and rejected

- **The decomp's `NONMATCHING` alternative of `bsbbarge_update`:** not
  the build's; the matching body is ported.
- **Byte views as whole words (Q-4dS2-1 (c)):** the buster writes three
  bytes of one word in different phases; whole words would change what
  a reader of the other bytes sees.
- **Byte views by shift and mask in the family's module (Q-4dS2-1 (a), the
  planner's choice):** rejected by P1-02; four groups need byte access, so
  4c-3's `StateScratch::byte` / `set_byte` hold the byte order once.
- **One `attack` module for the six:** the mapping gives six; they share
  no helper.

## 11. Open questions

- **Q-4dS2-11. 4c-2's rumble doors**: `input.md` F19 gives
  `_bamotor_entrypoint_0` and `_1` doors (`rumble`, `rumble_fading`) and
  leaves `_2`, `_3` without one; the bill drill calls `_3` (six floats),
  the buster `_1` with three floats where the door `rumble_fading`
  declares `(strength, time, fade: i32)`. Options: (a) S2 calls 4c-2's
  `rumble(world, player, RumbleRequest::Fading { … })` and
  `RumbleRequest::Envelope { … }` directly (the public function, no
  door); (b) 4c-2 adds the doors. Recommendation (a). Assumed (a); 4c-2
  checks that `_1`'s three floats are `Fading`'s (start, end, duration).
  **Answered (2026-11-18, P1-09):** (a); 4c-2 declares one
  `rumble(world, player, RumbleRequest)` with one variant per motor entry and
  `f32` fields named after `bt_input`'s ported functions (start, end,
  duration), the `rumble_fading` door goes, and S2 calls `rumble` directly
  (C6, C8).
- **Q-4dS2-12. The decomp's `BA_FLAG_*` names (N4)**: 4c-2 declares
  `PlayerFlagId` constants for a few; S2 uses fourteen more. A demand on
  4c-2 to name them (the decomp's names give the meaning for some:
  attack active 0x20, buster hit 0x21, drill falling 0x22). Not
  blocking.
  **Answered (2026-11-18, P1-05):** 4c-2, the owner, declares the
  `PlayerFlagId` constants as (P) names (the decomp's meanings, e.g.
  `ATTACK_ACTIVE` 0x20, which the stony's dash sets too), and a bit S2
  writes and another group reads takes S2's name.

Demands of this unit: on 4c-2 Q-4dS2-11, Q-4dS2-12; on S1 none
(`apply_walk_speed`); on L5 none (`fade_out_light`, `spawn_smoke_puff`
as its plans name them); on 4b-1 none (`map_light_state`,
`func_800BF8E4`: the 4b interface's row, not L7).

## 12. Checks

- [x] All 41 functions read in full; each in one §5 row.
- [x] Callee names from their owners' plans (4c-2 input, vitals,
      conditions; 4c-3 timers; 4c-4 hit spheres, physics, position,
      collision; 4c-5 sounds, dust, shake, footsteps, model, backpack,
      bone overrides; L5 lights and smoke; 4b-1 scene map) and the
      lower crates' aliases (light list, emitters, scripts, rng, time).
- [x] The byte layout re-read (`bs/bbuster.c`, `bs/bbilldrill.c`).
- [x] No quoted C, no values of initialised data, no ROM bytes.
- [x] Declarations compile (`workers/p4d/s2/src/attacks.rs`).
- [ ] Not checked: C8's `double` argument and every float-bit argument
      (the porter's assembly review).
