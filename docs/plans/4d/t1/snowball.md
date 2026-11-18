# Plan: `actors::transformations::snowball` (from `ba/snowll.c`, `bs/snowball.c`, decomp `dd255b2`)

Group decisions G1 to G12, the calls table and the group's questions:
`detonator.md` §0, §5 "Calls", §11. Same family pattern as the washer
(`washing_machine.md`) and the van.

## 1. Summary

The snowball (Hailfire Peaks' form, transformation 2, class
`StateClass(22)`): nine states in `bs/snowball.c` (idle, roll, jump,
fall, spin-out, death, drone, bounce, rest) and the snowball block of
`ba/snowll.c`. The snowball's **health is its size**: rolling on snow
grows it one level per 1000 units rolled, a hot map melts it one level
per 7.5 seconds and the last level melts it away (a hit). Each level has
a scale, a collision size and camera zoom scales (ROM tables by symbol);
the change between levels is a one-second transition with the wobble and
a grow or shrink sound. Holding B boosts (speed 1400) with a looping
track and a puff trail. The ball's model rolls: a roll angle on bone
0x43 that drives the animation timer; when the ball stops, the angle
completes its turn and settles at 0.

Shape: `SnowballForm` (4d T6, fields named here) with value methods and
world functions in `snowball::component` (`ba/snowll.c`); the states in
`snowball::states` (`bs/snowball.c`; the mapping has one module for both
TU parts: one unit, two files); `SnowballBounds`. 4c's three
`TransformationsWorld` methods forward to F5, F6, F12 here.

## 2. Contract (ids C…)

Wraps: none. Random draws: C9 (`next_float_in` per puff, two each), C10
(one rotation). Stop points: C12's divisions by the scale (the scale is
a table value ≥ 1 or a remap between two of them: unreachable, O9);
C9's and C10's float→integer conversions of in-range values
(unreachable).

| C | Original (callers) | Reads / writes | Calls | Stop points | Raw values | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800008_basnowball` (C3, C4, C12) | boost mode (+0x2D) | old mode 2 → flag 0x3C clear, `stop_track(0x1C)`; store; new mode 2 → flag 0x3C set, `start_track(0x1C)` | none | – | mode 0, 1, 2 | – | – |
| C2 | `func_80800084`, `func_80800098`, `func_808000C0`, `func_80800110` (basnowball) | – | `scale_for_level(level)`, `collision_for_level(level) -> (f32, f32)` (ROM tables by symbol, G10; O6 returns the pair); apply: `health`, `set_size(radius, height)` as the C passes them, `set_probe_top(radius)`; camera: `set_zoom_scales` from the level's pair | none | – | level 0 to 5 (the tables' rows); **outside**: panic "snowball level out of range" (the C reads past the table; health never leaves 0..5 for this form: 4c-2 V3) | – | `00C0`, `0110` without `return` (G5) |
| C3 | `func_80800150_basnowball` (C4, C6) | roll state (+0x14), settle speed (+0x10) | if different: to 2 → settle speed := `max(roll speed, 300)`; store | none | – | 1, 2 | – | – |
| C4 | `func_808001B8_basnowball` (K&R; C4b, C12) | size mode (+0x28), time, scale, from, to; rolled, melt timer | leaving 0: to := C2 scale; leaving 2: wobble `ramp_out_when_full`, sphere 0 radius := scale × 50, rolled := 0, melt := 7.5. **Store the mode** (O7: between the two switches). Entering 1: scale := to; 2: time := 1, from := scale, to := C2 scale, wobble `reset`, `set_ramp_times(0.2, 0.2)`, pitch := `remap_clamped(to, 1, 3, 0, −0.5) + 1.2`; growing → `set_scale_range(1.0, 1.2)`, `play_sound(GROW, pitch, 14000)`; else `(1.0, 0.8)`, `SHRINK`; wobble `start`, C2 apply, C2 camera | none | – | modes 0, 1, 2 | – | – |
| C4b | `basnowball_entrypoint_1` (leave form, C13), `basnowball_entrypoint_2` (enter form, C13) | the block | leave: C1(0), hit spheres `reset`, flag 0x3C clear, model `set_scale(1)`, `reset_size`, `set_probe_top(0)`, wobble `clear`, zoom (1, 1). Enter: wobble `stop`, rolled 0, melt 7.5, boost bytes 0, C1(1), roll speed 0, roll angle 0, roll state byte 0, C3(2), size mode byte 0, C4(1), model scale, spheres `restore`, sphere 0 := scale × 50, sphere 1 := 0, C2 apply, C2 camera | none | – | – | – | – |
| C5 | `basnowball_entrypoint_3`, `_4`, `_6`, `_7`, `_8`, `_9` | roll angle, scale; boost request; roll state; roll speed | getters; `at_full_size`: health ≥ 5 (no caller in the game); `request_boost`: request := 1; `set_settling(on)`: C3(2 or 1); `set_roll_speed` | none | – | – | – | `_6`, `_8`, `_9` `int` without `return` (G5) |
| C6 | `basnowball_entrypoint_5` (4c-5, `TransformationsWorld::snowball_size_for_health`) | – | `remap_clamped(health, 1, 5, 0, 1)` | none | – | – | – | **[D]** declared `void`; the callers read `$f0`: the port returns the value (the interface's signature) |
| C7 | `basnowball_entrypoint_11` (deferred by C12 through 4c-2 `defer_call`) | – | 4c-3 `hit(slot, kind 3, side 1)` (the by-slot form) | none | – | the slot | `fn(&mut W, i32)` (4c-2 T1) | – |
| C8 | `basnowball_entrypoint_10` (C14 die, C17 spin; 4c-5 `TransformationsWorld::spawn_snowball_debris`) | scale | slot emitter 7, position + 50 × scale up, run script `DEBRIS` (G10), sizes 0.5 × / 1.1 × scale, lifetime 0.175 × scale + 0.6; four times: offset (ROM table by symbol) × scale, `set_origin`, `set_initial_rotation(0, 0, table)`, `spawn(1)` | the table's float → `i16` (unreachable) | – | – | – | two unused locals (stack frame only) |
| C9 | `func_808007CC_basnowball` (C12, boost trail; K&R) | scale | slot emitter 9, position + 58 × scale up, size 0.15 × scale + 0.3, yaw + 90, count := health + 1 (as `f32`); per puff: two `next_float_in` (0..90, 0..180), `add_assign_direction`, `run_script(BOOST_PUFF)` | none | – | – | – | – |
| C10 | `func_8080099C_basnowball` (C12, rolling snow) | scale | slot emitter 7, cylinder range, velocity box, end size, `set_initial_rotation(0, 0, next_float_in(0, 359))`, `run_script(ROLL_SNOW)` | the draw's float → `i16` (in range) | – | – | – | – |
| C11 | `basnowball_entrypoint_12` (C13 each frame) | the block | **melt**: map option 1 and the current state without trait 0x10: level > 0 and size mode 1 → melt −= dt; below 0: level 1 → 4c-2 `defer_call(C7, slot)`, else melt := 7.5, `change_health(−1)`. **Else grow**: surface kind 3, stable, roll speed > 100 → C10; level < max and size mode 1 → rolled += `length(displacement)`; over 1000 → rolled 0, `change_health(1)`, `start_track(8)` | none | – | – | – | – |
| C12 | (cont.) | the block | **size**: mode 1: target := C2 scale; ≠ scale → shrinking or not `touches_wall(radius, height)` → C4(2); mode 2: scale := `remap_clamped(time, 0, 1, to, from)`, sphere 0 := scale × 50, `step_timer(time)` → C4(1). **Roll**: state 1: angle := `normalize_degrees(angle + speed / scale × dt)`; state 2: angle ≠ 0 → decel := `min(settle / scale, (360 − angle) × 7)`, delta := `max(decel × dt, 1.5)`, angle := normalize(delta + angle); below the start → 0. Bone overrides weight 1, bone 0x43 rotation (angle, 0, 0); model `set_scale(scale)`; `update_wobble`. **Boost**: mode 2: no request → C1(1), return; else C9, request := 0; mode ≠ 2 and request → C1(2), request := 0 | the divisions (unreachable) | – | – | – | – |
| C13 | `bssnowball_entrypoint_0` leave session (exits, K&R calls), `bssnowball_entrypoint_1` enter (K&R), `bssnowball_entrypoint_2` update | the form; spinning (+0x165) | leave: `next_is(22)` else egg option off, pitch / roll ideal 0, pitch `reset_rate`, roll `reset_angular_velocity`, `pop_zone`, flags 3, 4 clear, C4b leave, shadow 1.0. Enter: `previous_is(22)` else C4b enter, pitch rate, roll angular velocity (G3), `push_zone`, zone maxima (G3), flags 3, 4 set, egg option on, spinning := 0, shadow 1.0999908. Update: transformation is the snowball (`func_800A3274` K&R [G4]) → roll speed := 0 when spinning else `horizontal_speed`; C5 settling := spinning or target speed 0; C11/C12 | none | – | previous / next in or out of class 22 | – | `ep1` `void` K&R |
| C14 | `func_808003B0` exit, `func_808003D8` enter, `func_808004AC` update, `bssnowball_entrypoint_3` (die 0x182) | – | exit: `leave_death_in_place` [G4], C13 leave. Enter: slot emitter 0x32, C13 enter, `start_death_in_place(90 G3)`, position, `play_sound(DEATH, 1.0, 0x7FFF)`, `play_step_sound(false)`, two `create_from_script` (G10), `run_script(emitter, pos, pos, 1.0, …)`, C8. Update: `update_death_in_place` [G4] | none | – | – | – | – |
| C15 | `func_808004E0`, `func_80800508`, `func_80800530`, `bssnowball_entrypoint_4` (drone 0x183) | – | `drone_exit` [G4], C13 leave; C13 enter [G4], `drone_enter`; `drone_update` [G4], C13 update | none | – | – | – | – |
| C16 | `func_8080056C` exit, `func_808005A4` enter, `func_80800614` update, `bssnowball_entrypoint_5` (fall 0x180); `func_808006BC` enter, `func_808007D8` update, `func_8080089C` exit, `bssnowball_entrypoint_6` (jump 0x17F) | – | fall: pitch / roll ideal 0, C13 leave; C13 enter, loop smooth (0x5F, 10), modes (2, 3, 1, 14), playback type 3, C18t; C18s (boost), C18a, `about_to_land(200)` → `align_to_floor(false)` (the C passes the `next` local, 0), stable → `settle_steps`, target speed 0, roll; C13 update; `set_state`. Jump: enter as fall's, then stick angle → yaw ideal, target yaw, C18s, horizontal velocity, vertical 693.5, gravity −2400, `play_hop_cycle(1.35, 1.45)`; update: C18s, C18a, A released while rising → `reset_gravity`, landing as fall's; exit: `reset_gravity`, ideals 0, C13 leave | none | – | – | – | `0614` `int` without `return` |
| C17 | `func_80800910` exit (K&R [G4]), `func_80800930` enter, `func_808009B0` update, `bssnowball_entrypoint_7` (roll 0x17E); `func_80800B44`, `func_80800B70`, `func_80800BBC`, `bssnowball_entrypoint_8` (spin-out 0x181) | crunch toggle (+0x164), previous phase (+0x174), spinning (+0x165) | roll: C13 leave; enter as fall's, toggle := 0, previous := 1.0; update: align, C18s, t := C18a; t crosses 0.67 upwards → pitch := `remap_clamped(speed, 0, 700, 0.9, 1.1)` ∓ 0.1 by the toggle, `play_sound_random_pitch(CRUNCH, pitch − 0.03, pitch + 0.03, 0x6D60)`, toggle ^= 1; previous := t; zone 0 and roll angle 0 → idle; falling far → fall; A → jump; C13 update; `set_state`. Spin-out: `end_spin_out` [G4], spinning := 0, C13 leave; C13 enter [G4], spinning := 1, C8, `start_spin_out(0x5E, 1.8 G3, 3, 0)`; C13 update, step 2 → idle | none | – | – | – | `0BBC` `int` without `return` |
| C18 | `func_80800000` (C18a: roll animation), `func_80800064` (C18s: stick speed), `func_8080010C` (ground decision), `func_80800164` (C18t: turning) (bssnowball) | – | C18a: t := `fmod(remap_clamped(roll angle, 0, 360, 0, 1), 1)`, `set_animation_timer(t)`, returns t. C18s(boost): boost and B held → target 1400, C5 `request_boost`; zone 0 → 0; else `lerp(position, 30, 700)`. Ground: first person → `request_drone` entry (`_badrone_entrypoint_24`); A → jump. Turning: yaw update type 3, bounded (G3) | none | – | boost on / off | – | `0164` `int` without `return` |
| C19 | `func_80800C18`, `func_80800C40`, `func_80800C98`, `bssnowball_entrypoint_9` (bounce 0x184); `func_80800D00`, `func_80800D28`, `func_80800D50`, `bssnowball_entrypoint_10` (rest 0x185); `func_80800DB0`, `func_80800DD8`, `func_80800E4C`, `bssnowball_entrypoint_11` (idle 0x17D); `func_808008F0` (the interrupt of six states) | – | bounce: `end_knockback` [G4], C13 leave; C13 enter, `start_knockback(2)`, `play_knockback_animation(0x5E, G3)`, controller `set_animation_timer(0.1026)`; knocked into the air → C18s(no boost), done → idle (no C13 update). Rest: `leave_rest` [G4], C13 leave; C13 enter [G4], `enter_rest`; `update_rest` → `state_after_rest`, C13 update. Idle: `stop_sequence` [G4], C13 leave; C13 enter [G4], loop smooth (0x5E, 1.2), modes (1, 3, 1, 2), C18t, target speed 0, `start_sequence(IDLE)`; C18s, align, falling far → fall, target speed > 0 → roll, `state_from_flags(ground(next))`, C13 update. Interrupt: `answer_interrupt` [G4] | none | – | – | – | `0C40`, `0C98` (`s32`), `0DD8` without `return`; the idle table has three trailing zero words (unread) |

Exceptions: O6 — C2's collision pair returned (the original writes two
out-pointers). O7 — C4 stores the mode between its two switches; C1
stores between its two tests. O9: no reachable stop point.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `player->snowball` (+0x110, 0x30 bytes) | game state (4d T6) | `SnowballForm` (fields named, T1) |
| +0x164 byte | the scratch | `crunch_toggle` (G2 over `StateScratch::byte(8)`, P1-02; `bool` [O1]: written 0, toggled, tested) |
| +0x165 byte | the scratch | `spinning` (G2 over `StateScratch::byte(9)`, P1-02; `bool` [O1]) |
| +0x174 float | the scratch | `previous_roll_phase` |
| `D_80801020`, `D_80801038`, `D_80801068` (level tables), `D_80801098`, `D_808010C0`, `D_808010F0`, `D_8080110C` (particle records and offsets); `D_80801028`, `D_80800F30`, `D_80800F84` (bs, the death's) | ROM content | constants by symbol (G10); the level tables as `[f32; 6]`, `[(f32, f32); 6]`, `[[f32; 2]; 6]` read by symbol |
| nine hook tables | code | getters |

No state memory.

## 4. Types (ids T…)

Declared in `workers/p4d/t1/src/snowball.rs`.

```rust
/// T1 (fixed; 4d T6, moved here, fields named; `scale` kept for 4c).
pub struct SnowballForm { pub rolled_distance: f32, pub melt_timer: f32, pub roll_angle: f32,
    pub roll_speed: f32, pub settle_speed: f32, pub roll_state: u8, pub size_time: f32,
    pub scale: f32, pub from_scale: f32, pub to_scale: f32, pub size_mode: u8,
    pub boost_requested: bool, pub boost_mode: u8 }
/// T2 [G1]. RollState { Rolling = 1, Settling = 2 }, SizeMode { Steady = 1, Changing = 2 },
/// BoostMode { Off = 0, Cruising = 1, Boosting = 2 }: `of(byte) -> Option<Self>`; 0 is "none yet".
```

## 5. Functions (ids F…)

| F | Original(s) | Rust item | Kind | C | |
|---|---|---|---|---|---|
| F1 | `basnowball_entrypoint_0` | – | dropped (size, G9) | – | fixed |
| F2 | `func_80800008_basnowball` | `set_boost_mode(world, player, mode)` | ported | C1 | fixed |
| F3 | `func_80800084`, `func_80800098`, `func_808000C0`, `func_80800110` (basnowball) | `scale_for_level`, `collision_for_level`, `apply_collision_size`, `apply_zoom_scales` | ported | C2 | fixed |
| F4 | `func_80800150_basnowball`, `func_808001B8_basnowball` | `set_roll_state`, `set_size_mode` | ported | C3, C4 | fixed |
| F5 | `basnowball_entrypoint_1`, `_2` | `leave_snowball_form`, `enter_snowball_form` | ported | C4b | fixed |
| F6 | `basnowball_entrypoint_3`, `_4`, `_6`, `_7`, `_8`, `_9` | `roll_angle(world, player) -> f32`, `snowball_scale(world, player) -> f32` (`TransformationsWorld::snowball_scale` forwards), `at_full_size(world, player)`, `SnowballForm::request_boost`, `set_settling(world, player, on)`, `SnowballForm::set_roll_speed` | ported | C5 | fixed |
| F7 | `basnowball_entrypoint_5` | `size_for_health(world, player) -> f32` (`TransformationsWorld::snowball_size_for_health` forwards) | ported | C6 | fixed |
| F8 | `basnowball_entrypoint_11` | `melt_away(world, slot)` | ported | C7 | fixed |
| F9 | `basnowball_entrypoint_10` | `spawn_snowball_debris` (`TransformationsWorld::spawn_snowball_debris` forwards) | ported | C8 | fixed |
| F10 | `func_808007CC_basnowball`, `func_8080099C_basnowball` | `spawn_boost_trail`, `spawn_roll_snow` | ported | C9, C10 | fixed |
| F11 | `basnowball_entrypoint_12` | `update_snowball_form` with private `melt_or_grow`, `update_size`, `update_roll`, `update_boost` (P) | split (4) | C11, C12 | preferred |
| F12 | `func_80800000`, `func_80800064`, `func_8080010C`, `func_80800164` (bssnowball) | `sync_roll_animation -> f32`, `apply_stick_speed(…, boost)`, `ground_next_state`, `set_turning` | ported | C18 | fixed |
| F13 | `bssnowball_entrypoint_0`, `_1`, `_2` | `leave_snowball_session`, `enter_snowball_session`, `update_snowball_session` | ported | C13 | fixed |
| F14 | `func_808003B0`, `_808003D8`, `_808004AC`, `bssnowball_entrypoint_3` | `die_exit`, `die_enter`, `die_update`, `die_hook` | ported | C14 | fixed |
| F15 | `func_808004E0`, `_80800508`, `_80800530`, `bssnowball_entrypoint_4` | `drone_*`, `drone_hook` | ported | C15 | fixed |
| F16 | `func_8080056C`, `_808005A4`, `_80800614`, `bssnowball_entrypoint_5` | `fall_*`, `fall_hook` | ported | C16 | fixed |
| F17 | `func_808006BC`, `_808007D8`, `_8080089C`, `bssnowball_entrypoint_6` | `jump_*`, `jump_hook` | ported | C16 | fixed |
| F18 | `func_808008F0` | `snowball_interrupt` | ported | C19 | fixed |
| F19 | `func_80800910`, `_80800930`, `_808009B0`, `bssnowball_entrypoint_7` | `roll_*`, `roll_hook` | ported | C17 | fixed |
| F20 | `func_80800B44`, `_80800B70`, `_80800BBC`, `bssnowball_entrypoint_8` | `spin_out_*`, `spin_out_hook` | ported | C17 | fixed |
| F21 | `func_80800C18`, `_80800C40`, `_80800C98`, `bssnowball_entrypoint_9` | `bounce_*`, `bounce_hook` | ported | C19 | fixed |
| F22 | `func_80800D00`, `_80800D28`, `_80800D50`, `bssnowball_entrypoint_10` | `rest_*`, `rest_hook` | ported | C19 | fixed |
| F23 | `func_80800DB0`, `_80800DD8`, `_80800E4C`, `bssnowball_entrypoint_11` | `idle_*`, `idle_hook` | ported | C19 | fixed |
| F24 | – (`func_80099AA8`, `_basudie_entrypoint_11`, `_bsdrone_entrypoint_3`) | `answer_interrupt_later_hook`, `death_interrupt_hook`, `drone_interrupt_hook` | thin hooks (G6) | – | fixed |

66 originals: 65 planned, merged 0, split 1 (F11 into four private
helpers; the original keeps one item), deferred 0, dropped 1 (F1).
`basnowball_entrypoint_3` and `_4` are one-line reads of the block; inside the
module the fields are read directly, the two functions serve the
other callers (C18a; 4c through the trait).

**Calls not in the earlier units' tables:**

| Original | Rust | Level |
|---|---|---|
| `_bawobble_entrypoint_1` … `_8` | `Wobble::reset`, `clear`, `stop`, `set_ramp_times`, `set_scale_range`, `start`, `ramp_out_when_full`; `update_wobble` (4c-5 pose F9, F10) | 1 |
| `func_800A1718`, `func_800A1760`, `func_800A17A8` | `health`, `max_health`, `change_health` (4c-2 V3, V4) | 4 |
| `func_8009919C` | 4c-2 `defer_call(world, player, hook, argument)` | 4 |
| `func_800F796C` | 4c-3 `hit(slot, kind, side)` (interrupt F27) | 4 |
| `func_8008DE50`, `func_800958A4`, `func_80096394` | `on_surface_kind(3)`, `touches_wall`, `PlayerCollision::displacement` (4c-2 F28, 4c-4 F12, F17) | 4 / 1 |
| `func_800959C8`, `func_8009590C`, `func_80095A40` | `PlayerCollision::set_size`, `set_probe_top`, `reset_size` (4c-4) | 1 |
| `func_8009E474`, `func_8009E4AC`, `func_8009E55C` | `HitSpheres::reset`, `restore`, `set_radius` (4c-4 F10) | 1 |
| `func_80093230`, `func_80092864`, `func_80092AD8` | `PlayerModel::set_scale`, `set_shadow_scale`, `model_bone_overrides` (4c-5) | 1 |
| `func_800A4D6C` | 4b `set_zoom_scales` (player_control F22) | 4 |
| `func_800EA068` | 4b `record_has(options)` (manager C2) | 4 |
| `func_8009E674` | `StateMachine::current_has(traits)` (4c-3 F5) | 1 |
| `func_800A3274` | `CommonState::transformation` (4c-2 F1) | 1 |
| `func_800FC660`, `func_800FC74C` | `MusicWorld::start_track`, `stop_track` | 4 |
| `func_8008B10C` | `AnimationController::set_animation_timer` (bt-render) | lib |
| `func_800DC178`, `func_800EF214`, `func_800EEF94`, `func_800136E4`, `func_800F13C4`, `func_800F13F0` | `next_float_in`, `vec3::add_assign_direction`, `length`, `normalize_degrees`, `fmod`, `min_f32` | lib |
| `func_800BA730`, `BA75C`, `BA77C`, `BA7C4`, `BA7FC`, `BA8F8`, `BA930`, `BA22C`, `BBCB8`, `B53A4`, `B5BE4` | particle emitter setters, `create_from_script`, slot / move-slot emitters (4a group 1) | 4 |
| `func_800E0AF0`, `func_800E0AFC` | `BoneOverrides::set_weight`, `add` (bt-render) | lib |

## 6. The cut

`snowball/component.rs` (F2 to F11), `snowball/states/mod.rs`
(constants, views, bounds, F12, F13, F18, thin hooks) and one file per
state (F14 to F17, F19 to F23). F11's original is 103 lines of C: split
into its four phases (melt or grow, size, roll, boost), each a private
function called in the C's order; the boost part keeps its early return
as the end of `update_boost`, the last call (no later statement is
skipped). No pair with the van or the washer reaches 0.85 except the
ground decision and the turning setter (different literals): kept
separate (G12).

## 7. Idioms

- **C4's mode store between the switches**: the leave actions read the
  old mode, the enter actions the new; kept in order (O7).
- **C12's roll settle**: `max(decel × dt, 1.5)` makes the last step at
  least 1.5 degrees; "below the start" after the wrap is the completed
  turn. Not simplified.
- **C17's crossing test** compares with the stored previous phase, then
  stores: the first frame after enter uses 1.0 (no crunch).
- **C16's `align_to_floor(next)`** passes the `next` local, which is 0
  at that point: the port passes `false` with a comment.

## 8. Names (ids N…)

| N | Original | Name |
|---|---|---|
| N1 | states (Q-4dT1-3) | `SNOWBALL_IDLE` 0x17D, `SNOWBALL_ROLL` 0x17E, `SNOWBALL_JUMP` 0x17F, `SNOWBALL_FALL` 0x180, `SNOWBALL_SPIN_OUT` 0x181, `SNOWBALL_DIE` 0x182, `SNOWBALL_DRONE` 0x183, `SNOWBALL_BOUNCE` 0x184, `SNOWBALL_REST` 0x185 |
| N2 | vocabulary | **level** (the health as size), **melt**, **roll angle**, **settle**, **boost**, **crunch** (the rolling sound) |
| N3 | sounds 0x65A, 0x65B, 0x5F2, 0x694; tracks 0x1C, 8 | `GROW_SOUND`, `SHRINK_SOUND`, `CRUNCH_SOUND`, `DEATH_SOUND` (P); `BOOST_TRACK`, `GROW_JINGLE` (P) |
| N4 | flag 0x3C, map option 1, state trait 0x10 | `PlayerFlagId::SNOWBALL_BOOST` (4c-2), `MapOptions::MELTS_SNOW` (4b-1), `StateTraits::NO_MELT` (4c-3), each (P) and declared by its owner (Q-4dT1-15, P1-05) |
| N5 | bone 0x43 | `ROLL_BONE` |

## 9. For the specification and the adapter

- Files `basnowball.toml`, `bssnowball.toml`.
- **Stubs:** level 4; the deferral.
- **Bands:** C11 melt timer near 0, rolled near 1000; C12 time near 0,
  the scale equal to the target, angle near 0 / 360 in settle; C17 phase
  0.67 crossing; levels 0 to 5 at each table.
- **Getters:** `Call::address_of` per script.

## 10. Considered and rejected

- **A `u8` level type:** the health is 4c-2's `i32`; kept.
- **Folding C18a into the states:** six callers; kept as one function.

## 11. Open questions

- **Q-4dT1-15 (to 4c-2, 4c-3, 4b).** Names for player flag 0x3C (the
  boost), map option 1 (a hot map that melts the snowball) and state
  trait 0x10 (states in which the snowball does not melt). Recommended:
  `PlayerFlag::SNOWBALL_BOOST`, `MapOptions::MELTS_SNOW`,
  `StateTraits::NO_MELT` (P) in their owners' blocks.
  **Answered (2026-11-18, P1-05):** the owners declare `PlayerFlagId::SNOWBALL_BOOST` (4c-2), `MapOptions::MELTS_SNOW` (4b-1) and `StateTraits::NO_MELT` (4c-3) as (P) (N4).
- **Q-4dT1-16 (to the interface).** `SnowballForm`'s fields are named
  here (T1); the interface's `unknown_*` fields go. `scale` keeps its
  name for 4c's reader.
  **Answered (2026-11-18, P2-122):** accepted: T1's field names replace the interface's `unknown_*`; `scale` keeps its name.

## 12. Checks

- [x] The C of all 66 functions read; each once in §5.
- [x] Contract complete; stop points none reachable (O9); random draws listed.
- [x] Bands (§9).
- [x] Closed sets: the three modes (G1); the two scratch bytes [O1].
- [x] No `&mut` output (C2 returns the pair).
- [x] Types grepped: snowball (`SnowballForm` 4d T6, moved).
- [x] One representation.
- [x] No function over 80 lines after F11's split; ≤ 6 parameters.
- [x] Names §8.
- [x] No initialised data, bodies or quoted C.
- [x] Declarations compile: `workers/p4d/t1/src/snowball.rs`.
