# Plan: `actors::transformations::washing_machine` (from `ba/washer.c`, `bs/washer.c`, `ch/laundry.c`, decomp `dd255b2`)

Group decisions G1 to G12, the calls table and the group's questions:
`detonator.md` §0, §5 "Calls", §11; the van (`van.md`) is the near copy
this plan compares with (Q-4d-6, §6).

## 1. Summary

The washing machine (Grunty Industries' form, transformation 7, class
`StateClass::WASHING_MACHINE`, 21): eleven states in `bs/washer.c`
(idle, walk, jump, fall, death, drone, spin-out, bounce, rest, the
laundry shot, and washing a dirty factory worker), the session, the
washer block of `ba/washer.c` (the legs' lean, the feet's spin, the
queued laundry shot), and the laundry actor of `ch/laundry.c` that flies
from the machine and sparkles where it lands.

Shape: `WasherForm` (4d T10) with value methods and world functions in
`washing_machine::component`; the laundry actor in
`washing_machine::laundry` (`ActorInfo<W>` form); the states in
`washing_machine::states` with the mapping's sub-modules (`bounce`,
`die`, `drone`, `fall`, `idle`, `jump`, `rest`, `shoot`, `spin`, `walk`,
`wash_worker`) planned as one unit (4d §4.1 permits it); `WasherBounds`.
No body is shared with the van or the detonator (G12, Q-4d-6, §6).

## 2. Contract (ids C…)

Wraps: none. Random draws: in callees only (the random-pitch sounds are
4c-5's). Stop points: C14's division by the frame time and C20's
float-to-integer conversions (unreachable, see O9); C21's `to` rounded to
integers (unreachable).

| C | Original (callers) | Reads / writes | Calls | Stop points | Raw values | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|
| C1 | `bawasher_entrypoint_2` (C5 enter) | lean, target lean, foot angle, foot speed := 0 | none | none | – | – | – | the shot vectors are not reset |
| C2 | `bawasher_entrypoint_3` (C12, C17) | – | `bone_position(5)`; none → `Position::get` | none | – | – | result returned (O6) | – |
| C3 | `bawasher_entrypoint_4`, `_5` (C6) | target lean (`clamp_symmetric(value, 50)`), foot speed | – | none | – | any | – | – |
| C4 | `bawasher_entrypoint_6` (deferred by C4b) | – | [G4: the deferred word is the lookup's argument] `Players::get(slot)`; C19 spawn with the block's three vectors and the slot | none | – | slot as queued; **player absent**: panic "laundry for a missing player" (glitch candidate) | words as `u32` | – |
| C4b | `bawasher_entrypoint_7` (shoot, C13, C14), `bawasher_entrypoint_8` (C4b only) | shot vectors | `_7`: bones 4 and 5 found → direction := bone 4 − bone 5 (as `subtract`'s order), length 1200; else `shot_ray` (start, direction), length 100, end := start + direction, length 1200, `pulse_egg_cursor`; then `_8`: from := start (bone 5), to := end (bone 4), velocity := direction, `defer(C4, slot)` | none | – | – | – | – |
| C5 | `func_808000F0` leave (K&R; exits), `func_808001A8` enter (K&R; enters) | the block (C1) | leave: `next_is(WASHING_MACHINE)`; if not: egg option off, pitch / roll ideal 0, pitch `reset_rate`, roll `reset_angular_velocity`, `pop_zone`, `reset_size`, `skip_water_surfaces(false)`, hit spheres `reset`, flags 3, 4 clear, (`bawasher_entrypoint_1` dropped, G9), shadow 1.0. Enter: `previous_is`; if not: C1, pitch rate (1000, 12 G3), roll angular velocity (G3), `push_zone`, zone max 0.12 / 1.0 (G3), size (100, 52 G3), `skip_water_surfaces(true)`, `restore`, radii 70, 78 (G3), flags 3, 4 set, egg option on, shadow 1.7999878 | none | – | previous / next in or out of class 21 | – | `01A8` `int` without `return` (G5) |
| C6 | `func_80800300` update session (K&R; most updates) | the block | as the van's (van C9) for lean and foot speed; the pitch factor is computed and **discarded** (the van stores it; the washer has no engine): the port omits the pure computation (no observable effect, a DECOMP_NOTES row); C7 | none | – | – | – | the discarded factor |
| C7 | `bawasher_entrypoint_9` (C6) | the block | frame time, foot angle += foot speed × dt, lean := `approach(lean, target, dt × 200)`, bone overrides weight 1.0, legs 0x34 to 0x37 (lean on y), feet 0x4E to 0x51 (spin on x), in the C's bone order (0x34, 0x36, 0x35, 0x37; 0x4E, 0x50, 0x4F, 0x51) | none | – | – | – | – |
| C8 | `bswasher_entrypoint_0` (4c-5 `func_800A2A00`, the washer's step) | – | slot emitter 8, position, `run_particle_script(STEP_DUST)` | none | – | – | – | – |
| C9 | `func_80800EC8` (interrupt of nine washer states) | word 1 (+0x160: the worker) | interrupt 0x65: worker := `Interrupt::marker`, `set_state(WASHER_WASH_WORKER)`; **then always** `answer_interrupt` (no `return`: reproduced, G) | none | – | any | – | – |
| C10 | `func_8080042C` (die phases), `func_80800590` exit, `func_808005B8` enter, `func_80800608` update, `bswasher_entrypoint_1` (die 0x43) | word 0, float 0 | phases: 1 controller (no smooth, 0x32, subrange to G3, duration 2.5 G3, once), `play_random_cry(1.8)`; 2 end 0.5741, effect with volume 0x417 (0.8), voice with volume 0x428 (1.8), vertical 400; 3 end 1.0 and the two sounds; 4 nothing; word := phase **last**. Exit: `leave_death` [G4], C5. Enter: C5, `start_death(float 0, 420, −1200)` — **float 0 as the previous state left it** (read before the store of 250; O3, reproduced: G), word := 0, float 0 := 250, phase 1. Update: `update_death`, target speed := float 0, phases, float 0 decays by 10 to 0; C6; `set_state(NONE)` | none | – | phase any | – | – |
| C11 | `func_80800714` exit, `func_80800770` enter, `func_808007DC` update, `bswasher_entrypoint_2` (drone 0x5D) | step timer 2 | exit: drone mode 2 → `set_eggs_blocked(false)`, egg option 2 off; C5; `drone_exit`. Enter: C5 [G4], `drone_enter`, timer 2 := 0, mode 2 → egg option 2 on, `set_eggs_blocked(true)`. Update: `drone_update` [G4], C6, mode 2: timer 2 counts down; Z pressed and timer 2 zero → two `play_sound_random_pitch` (0x573, 0x406), C4b, timer 2 := 0.5 | none | – | the drone's mode (S1) | – | `0714` `s32`, `07DC` `int` without `return` (G5); no `set_state` in the update |
| C12 | `func_808015EC` (wash phases, K&R), `func_80801744` exit, `func_80801770` enter, `func_808017A0` update, `bswasher_entrypoint_10` (wash worker 0x37) | word 0, worker (word 1), wash source (+0x164 byte) | phases: leaving phase 3 finishes the wash source; store the word **first**; 1 animation once (0x354, 6.7), modes, C13t, ideal := yaw, source := none; 2 to 5: wave 5 `set_wash_phase(worker, 1 to 4)`; 4 also two `play_sound_random_pitch`. Exit: phase 0, C5. Enter: C5 [G4], word := 0, phase 1. Update: five sound marks (0x5E7, 0x519); 1: mark 0.07 → 2; 2: C2 → `pull_worker(worker, origin, remap(timer, 0.07, 0.12, 0, 1))`, mark 0.12 → 3; 3: mark 0.2949 → source := `start_source(WASH_SOUND)`; spin := `remap_clamped(timer, 0.2949, 0.77, 0, 1400)` below 0.77 else `remap_clamped(timer, 0.84, 0.77, 0, 1400)`; `spin_worker(worker, spin)`; source → pitch `remap(spin, 0, 800, 0.8, 1.9)`; mark 0.89 → 4; 4: C2, `pull_worker(…, remap(timer, 0.89, 0.94, 1, 0))`, mark 0.94 → 5; 5: stopped → idle; `set_state` (no C6) | none | the worker as `Option<MarkerId>` (O14) | phase any; worker none (an interrupt 0x65 without a marker): passed to wave 5 as `None` | – | – |
| C13 | `func_808008BC` exit, `func_808008F4` enter, `func_8080099C` update, `bswasher_entrypoint_3` (fall 0x36); `func_808000BC` (C13t: yaw update type 3, velocity bounded (300, 6); 8 callers) | word 0 | as the van's fall (van C14) with animation 0x355, end 0.706, no water test, no horn; stable → drone Transform (flag 0x19) or idle 0x32; C6 | none | – | phase any | – | `08BC` `s32` without `return` |
| C14 | `func_80801B10` exit, `func_80801B30` enter, `func_80801BA4` update, `bswasher_entrypoint_11` (shoot 0x38) | – | exit: C5 [G4]; enter: C5 [G4], animation once (0x357, 0.8), modes, C13t, ideal := yaw; update: target speed × (0.028 / frame time); mark 0.1309 → two sounds, C4b, turn mode 1; stopped → idle; animation timer > 0.8: zone → walk, Z → shoot; `set_state` (no C6) | the division by the frame time (0 never in the game; spec stop input: frame time 0 is not an `f32` trap: IEEE gives inf; listed for the record) | – | – | – | `1B30` `int` without `return`; the getter's table has three trailing zero words beyond the four entries (unread) |
| C15 | `func_80800B08` enter, `func_80800C70` update, `func_80800E74` exit, `bswasher_entrypoint_4` (jump 0x35) | word 0 | as the van's jump (van C10) with animation 0x355 subrange to 0.5, start 0.15, gravity −2400, no exhaust, no wheel angle; update ends in phase 3 with walk 0x33 / idle; Z any phase → shoot; C6. Exit: `reset_gravity` (with the player), pitch / roll 0, C5 | none | – | phase any | – | – |
| C16 | `func_80800F1C` (stop walk sound, K&R), `func_80800F54` (start), `func_80800F88` (follow, K&R), `func_8080100C` exit, `func_80801034` enter, `func_808010DC` update, `bswasher_entrypoint_5` (walk 0x33) | walk source (+0x165 byte) | stop: finish when not 0, := 0; start: := `start_source(WALK_SOUND)`; follow: if not 0: horizontal speed, position, `set_position(source, pos)`, pitch `remap_clamped(speed, 0, 900, 0.9, 1.2)`. Exit: stop [G4], C5. Enter: C5, loop smooth (0x359, 1.0), modes (2, 3, 1, 14), duration range, speed range (30, 900, 0.7, 0.3), `set_animation_speed(1.0)`, C13t, start. Update: follow [G4], `align_to_floor`, stick speed, zone 0 → idle, falling far → fall, A → jump, Z → shoot, first person requested → `request_drone(Slide)`; C6; `set_state` | none | – | – | – | – |
| C17 | `func_808011B4` exit, `func_808011DC` enter, `func_80801218` update, `bswasher_entrypoint_6` (spin-out 0x3E) | – | `end_spin_out` [G4], C5; C5, `start_spin_out(856, 1.8 G3, 2, 0)`; C6, `just_landed` → `settle_steps`, `spin_out_step == 2` → idle | none | – | – | – | `1218` `int` without `return` |
| C18 | `func_80801294`, `func_808012BC`, `func_80801314`, `bswasher_entrypoint_7` (bounce 0x8E); `func_8080137C`, `func_808013A4`, `func_808013CC`, `bswasher_entrypoint_8` (rest 0x92); `func_8080142C`, `func_80801454`, `func_808014C8`, `bswasher_entrypoint_9` (idle 0x32) | – | bounce: `end_knockback` [G4], C5; C5, `start_knockback(2)`, animation 0x358 (G3), `set_animation_timer` (G3); `knocked_into_air` [G4] → stick speed, `knockback_done` → idle (no C6). Rest: `leave_rest` [G4], C5; C5 [G4], `enter_rest`; `update_rest` → `state_after_rest`, C6. Idle: C5 [G4], `stop_sequence`; C5 [G4], loop smooth (0x356, 3.9), modes, C13t, target speed 0, `start_sequence`; `align_to_floor`, marks 0.1487 / 0.2737 → `play_voice_random(0x4A1, 0.9, 1.1, 3000, 4000)`, first person → Slide, falling far → fall, zone → walk, `state_from_flags(ground_next_state(next, WASHER_JUMP))`, Z → shoot, C6 | none | – | – | – | `1314` `int`, `13CC` `s32`, `1454` `int` without `return` |
| C19 | `chlaundry_entrypoint_1` (C4) | the laundry's blocks | 4b `segment_hit_with_margin(from, to, flags 0x24200A1, 15)` (result unused, as written), `to` rounded to whole numbers (`vec3::float_to_int`), 4a `spawn_at(LAUNDRY, rounded, 0)`, local block 0: previous position := position, slot, landed := 0, age := 0, the unread float := −22000, frame := 0; actor scale 0.5, `set_gravity(−800)` (+0x34), `set_velocity(velocity)` (+0x28) (4a's views, P4-01); trail start script on slot emitter 0x19 | the three float→int conversions of `to`: unreachable | – | – | actor ↔ `ActorIndex` | the segment's hit point |
| C20 | `func_80800218` (update), `func_80800058` (flight), `func_8080000C` (life limit), `func_808003A0` (landing), `func_80800288` (an info hook returning 0), `chlaundry_entrypoint_0` (info) | local block 0, marker sprite frame | update: age, frame time, flight, age := old age + dt, landed → landing effects, `mark_for_deletion`. Flight: age < 2.5 → trail script; frame := `fmod(frame + dt × 24, frame_count(model asset))`; the marker's sprite frame bits := frame as integer; marker halfword +0x20 := 0; collidable off; 4b `prop_sweep(marker, previous, position, 40)` → hit → L9 `resolve_hit`; collidable on; previous := position; `move_actor(0x100004)`; 0x20 → `last_step_end`; landed if hit, 0x20, or `life_limit × 4 < age`. Life limit: `lens_zoom(pane(slot))` capped at 2. Landing: `play_pooled_sound(0, −1, position, LANDING_SOUND)`, L5 `sparkle(position, 0xD)` | the frame's float→integer conversion: unreachable (fmod < frame count) | the frame stored in a 5-bit field (low bits) | – | the info record by symbol (G10) | – |

Exceptions: O6 — C2 returns the point (the original writes the
caller's array); C4b stores the three vectors in the block for the
deferred call (state, not an output). O7 — C10's and C12's phase
setters keep the store last / first as written; C20's flight keeps the
frame store before the sweep. O9: no reachable stop point.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `player->washer` (+0x14C, 0x34 bytes) | game state (4d T10) | `WasherForm` |
| +0x15C word | the scratch | `phase` (G1) |
| +0x160 word | the scratch | `worker: Option<MarkerId>` (T3) |
| +0x164, +0x165 bytes | the scratch | `wash_source`, `walk_source` (G2 byte views over `StateScratch::byte`, indices 8 and 9, P1-02; `Option<SourceId>`) |
| +0x16C float | the scratch | `death_speed_mut` |
| step timer 2 | 4c-3 | `SHOT_COOLDOWN` (module constant) |
| the laundry's local block 0 (0x1C bytes), its actor +0x28 and +0x34 | the actor | `LaundryState` (T4); the velocity and gravity words are 4a's neutral views of the local block, `velocity()` / `set_velocity` (+0x28, `Vec3`) and `gravity()` / `set_gravity` (+0x34, `f32`), which `move_actor` reads (`4a/g2/spawn_respawn.md`; Q-4dT1-13, P4-01) |
| `D_80801D60` (particle), `D_80801E50`, `D_80801EB0` (sound scripts), `D_80800448`, `D_80800488` (particle), `D_8080048C` (sound), `D_80800400` (info) | ROM content | constants by symbol (G10) |
| eleven hook tables | code | getters |

No state memory (checked: no `_bastatemem` call).

## 4. Types (ids T…)

Declared in `workers/p4d/t1/src/washing_machine.rs`.

```rust
/// T1 (fixed; 4d T10, moved here). +0x14C.
pub struct WasherForm { pub lean: f32, pub target_lean: f32, pub foot_angle: f32,
    pub foot_speed: f32, pub shot_from: Vec3, pub shot_to: Vec3, pub shot_velocity: Vec3 }
/// T2 [G1]. DiePhase { Done = 0, Knocked = 1, Bounced = 2, Landed = 3, Sliding = 4 },
/// WashPhase { Done = 0, Turn = 1, Pull = 2, Wash = 3, Release = 4, Finish = 5 }, FallPhase, JumpPhase.
/// T3 (fixed) [O4, O14]. +0x160: the dirty worker that asked (interrupt 0x65).
fn worker(scratch: &StateScratch) -> Option<MarkerId>;  fn set_worker(…);
/// T4 (fixed) [O3]. The laundry's local block 0.
pub struct LaundryState { pub slot: u8, pub landed: bool, pub age: f32, pub unread_float: f32,
    pub previous: Vec3, pub frame: f32 }
/// T5. `WasherBounds`, and wave 5's `SkivvyWorld` (R-outside, `actors::npc::skivvy`):
pub trait SkivvyWorld {
    fn set_wash_phase(&mut self, worker: Option<MarkerId>, phase: i32);  // chfactoryworkerdirty_entrypoint_1
    fn pull_worker(&mut self, worker: Option<MarkerId>, origin: &Vec3, amount: f32); // _2
    fn spin_worker(&mut self, worker: Option<MarkerId>, speed: f32);     // _3
}
```

## 5. Functions (ids F…)

| F | Original(s) | Rust item | Kind | C | |
|---|---|---|---|---|---|
| F1 | `bawasher_entrypoint_0`, `_1` | – | dropped (size; empty: G9) | – | fixed |
| F2 | `bawasher_entrypoint_2` | `WasherForm::reset_motion(&mut self)` | ported | C1 | fixed |
| F3 | `bawasher_entrypoint_3` | `shot_origin(world, player) -> Vec3` | ported | C2 | fixed |
| F4 | `bawasher_entrypoint_4`, `_5` | `WasherForm::set_target_lean`, `set_foot_speed` | ported | C3 | fixed |
| F5 | `bawasher_entrypoint_6`, `_7`, `_8` | `fire_queued_laundry(world, words)` (`DeferredHook<W>`), `shoot_laundry(world, player)`, `queue_laundry(world, player, from, to, velocity)` | ported | C4, C4b | fixed |
| F6 | `bawasher_entrypoint_9` | `update_washer_form(world, player)` | ported | C7 | fixed |
| F7 | `func_80800000_bswasher` | `apply_stick_speed(world, player)` (private) | ported (G12, §6) | C16, C18 | fixed |
| F8 | `func_80800064_bswasher` | `ground_next_state(world, player, next) -> PlayerStateId` (private) | ported (G12, §6) | C18 | fixed |
| F9 | `func_808000BC`, `func_808000F0`, `func_808001A8`, `func_80800300` (bswasher) | `set_turning`, `leave_washer_session`, `enter_washer_session`, `update_washer_session` | ported | C13t, C5, C6 | fixed |
| F10 | `bswasher_entrypoint_0` | `spawn_washer_step_dust`; `TransformationsWorld::spawn_washer_step_dust` forwards (Q-4dT1-6, P1-11) | ported | C8 | fixed |
| F11 | `func_80800EC8` | `washer_interrupt` | ported | C9 | fixed |
| F12 | `func_8080042C`; `func_80800590`, `_808005B8`, `_80800608`, `bswasher_entrypoint_1` | `set_die_phase` (private); `die_exit`, `die_enter`, `die_update`, `die_hook` (module `die`) | ported | C10 | fixed |
| F13 | `func_80800714`, `_80800770`, `_808007DC`, `bswasher_entrypoint_2` | `drone_exit`, `drone_enter`, `drone_update`, `drone_hook` (`drone`) | ported | C11 | fixed |
| F14 | `func_808008BC`, `_808008F4`, `_8080099C`, `bswasher_entrypoint_3` | `fall_*`, `fall_hook` (`fall`) | ported | C13 | fixed |
| F15 | `func_80800B08`, `_80800C70`, `_80800E74`, `bswasher_entrypoint_4` | `jump_*`, `jump_hook` (`jump`) | ported | C15 | fixed |
| F16 | `func_80800F1C`, `_80800F54`, `_80800F88`; `func_8080100C`, `_80801034`, `_808010DC`, `bswasher_entrypoint_5` | `stop_walk_sound`, `start_walk_sound`, `follow_walk_sound`; `walk_*`, `walk_hook` (`walk`) | ported | C16 | fixed |
| F17 | `func_808011B4`, `_808011DC`, `_80801218`, `bswasher_entrypoint_6` | `spin_out_*`, `spin_out_hook` (`spin`) | ported | C17 | fixed |
| F18 | `func_80801294`, `_808012BC`, `_80801314`, `bswasher_entrypoint_7` | `bounce_*`, `bounce_hook` (`bounce`) | ported | C18 | fixed |
| F19 | `func_8080137C`, `_808013A4`, `_808013CC`, `bswasher_entrypoint_8` | `rest_*`, `rest_hook` (`rest`) | ported | C18 | fixed |
| F20 | `func_8080142C`, `_80801454`, `_808014C8`, `bswasher_entrypoint_9` | `idle_*`, `idle_hook` (`idle`) | ported | C18 | fixed |
| F21 | `func_808015EC`; `func_80801744`, `_80801770`, `_808017A0`, `bswasher_entrypoint_10` | `set_wash_phase` (private); `wash_worker_exit`, `_enter`, `_update`, `wash_worker_hook` (`wash_worker`) | ported | C12 | fixed |
| F22 | `func_80801B10`, `_80801B30`, `_80801BA4`, `bswasher_entrypoint_11` | `shoot_*`, `shoot_hook` (`shoot`) | ported | C14 | fixed |
| F23 | `chlaundry_entrypoint_0`, `_1`; `func_8080000C`, `_80800058`, `_80800218`, `_80800288`, `_808003A0` (chlaundry) | `laundry_info<W>()`, `spawn_laundry(world, from, to, velocity, slot) -> ActorIndex`; `life_limit`, `fly_laundry`, `update_laundry`, `laundry_hook_none(…) -> i32`, `land_laundry` | ported | C19, C20 | fixed |
| F24 | – (table entries `func_80099AA8`, `_basudie_entrypoint_11`, `_bsdrone_entrypoint_3`) | `answer_interrupt_later_hook`, `death_interrupt_hook`, `drone_interrupt_hook` | thin hooks (G6) | – | fixed |

74 originals: 72 planned, merged 0, split 0, deferred 0, dropped 2
(F1).

**Calls not in `detonator.md` or `van.md`:**

| Original | Rust | Level |
|---|---|---|
| `func_80092CDC` | `PlayerModel::bone_position(bone) -> Option<Vec3>` (4c-5 F5) | 1 |
| `_baeggfire_entrypoint_3`, `_baeggcursor_entrypoint_8`, `_bafpctrl_entrypoint_10` | `AbilitiesWorld::shot_ray`, `pulse_egg_cursor`; `FirstPerson::set_eggs_blocked` (4c-6) | 4 / 1 |
| `_badrone_entrypoint_3` | `Drone::mode` (4c-3) | 1 |
| `func_80095964`, `func_8009640C` | `PlayerCollision::skip_water_surfaces(on)`, `just_landed` (4c-4 F8, F20) | 1 |
| `func_8009DBB0`, `func_8009DEC0` | `play_sound_random_pitch`, `play_voice_random` (4c-5, R-up) | 4 |
| `func_800C35E8` | `SoundWorld::set_source_position` (R-up, 4a group 1) | 4 |
| `_chfactoryworkerdirty_entrypoint_1` to `_3` | wave 5 `SkivvyWorld` (R-outside) | 4 |
| `func_80100094`, `func_800EC3E8`, `func_800AF5A0`, `func_8010A590`, `func_8010A570`, `func_8010B990`, `func_8010AA78`, `func_80108454` | 4a `local_data`, marker `model_asset`, texture `frame_count`, collidable off / on (4a-3 C14), `PhysicsWorld::move_actor`, `last_step_end`, `spawn_at` | 4 |
| `func_800CD820`, `func_800FAB50`, `func_800A940C`, `func_800C5190` | 4b prop sweep, `segment_hit_with_margin`, `pane` (F7), lens `zoom` | 4 |
| `_glhittableDll_entrypoint_1`, `_fxsparkle_entrypoint_1` | L9 `resolve_hit`, L5 `sparkle` | 4 |
| `func_8010D930` | `SoundWorld::play_pooled_sound` | 4 |
| `func_800EE904`, `func_800EE780`, `func_800EF368` | `vec3::float_to_int`, `add`, `set_length` | lib |

## 6. The cut; the van pair (Q-4d-6)

**Q-4d-6 decision (G12, preferred).** Measured with
`workers/p4d/t1/tools/pairs_t1.py 0.85 bs/van bs/washer`: four pairs at
0.85 or more — the stick speed (identical), the ground decision (the jump
state differs), the idle update (0.86: exhaust against a voice, the shot
on Z), the idle exit (session only); the rest 0.7 to 0.84, differing in
ids, animations, literals and sounds. Decided per pair:

| Pair | Decision |
|---|---|
| stick speed (`func_80800000` van, washer; same shape as `func_80800164_bstnt` and the swim pair's `func_808000B0`, other maxima) | separate, private per module: a few lines each; a shared helper would bind four modules' bounds together (rejected, §10) |
| ground decision (`func_80800064` van, washer) | separate: the jump state differs (0x35 here) |
| idle update, idle exit, fall, jump, die, session update, block update | separate (each pair differs in several calls; a shared body would need four to six parameters and flags) |

Files: `washing_machine/component.rs` (F2 to F6), `washing_machine/laundry.rs`
(F23), `washing_machine/states/mod.rs` (constants, views, bounds,
session, F9 to F11, the thin hooks) and one file per mapping sub-module
(`bounce.rs` … `wash_worker.rs`, F12 to F22). The longest function is
C12's update (74 lines of C): its phases call the phase setter; no
further helper.

## 7. Idioms

- **C9's fall-through to `answer_interrupt`**: after the 0x65 branch the
  default answer still runs (two calls the log sees). Not "fixed".
- **C10's enter reads the scratch float before it stores 250**: the port
  reads `death_speed_mut` first, as the C.
- **C12's setter** tests the old phase (3) before storing the new word
  (first statement after the test); C10's setter stores last.
- **C6's discarded factor**: not computed (pure); a comment cites the
  van's use.
- **C14's speed**: `target × (0.028 / frame_time)`, the division first.
- **C20's sprite frame**: the frame field is five bits of the marker's
  sprite byte (4a's marker record); the port writes `frame as i32` into
  the field through 4a's setter (R-up on 4a: `set_sprite_frame`).

## 8. Names (ids N…)

| N | Original | Name |
|---|---|---|
| N1 | states (Q-4dT1-3) | `WASHER_IDLE` 0x32, `WASHER_WALK` 0x33, `WASHER_JUMP` 0x35, `WASHER_FALL` 0x36, `WASHER_WASH_WORKER` 0x37, `WASHER_SHOOT` 0x38, `WASHER_SPIN_OUT` 0x3E, `WASHER_DIE` 0x43, `WASHER_DRONE` 0x5D, `WASHER_BOUNCE` 0x8E, `WASHER_REST` 0x92 |
| N2 | vocabulary | **lean** (the legs' tilt), **foot spin**, **laundry** (the shot), **wash** (the worker's cleaning), **worker** (the dirty factory worker, wave 5's skivvy) |
| N3 | interrupt 0x65 | `InterruptId::WASH_WORKER` |
| N4 | sounds 0x573, 0x406, 0x5E7, 0x519, 0x4A1, 0x417, 0x428; actor 0x162 | `SHOT_SOUND`, `SHOT_VOICE`, `WASH_THUMP`, `WASH_SPLASH`, `IDLE_HUM`, `CRASH_SOUND`, `CRASH_VOICE` (P); `LAUNDRY` (P) |
| N5 | +0x164, +0x165 | `wash_source`, `walk_source` |

## 9. For the specification and the adapter

- Files `bawasher.toml`, `bswasher.toml`, `chlaundry.toml`.
- **Stubs:** level 4; wave 5's skivvy; the deferral.
- **Bands:** C12 animation timer at each mark and 0.77 / 0.84; C14 timer
  0.8; C20 age 2.5, frame near the frame count, life limit 2 (cap); C10
  float 0 random at entry (the stale read).
- **Glitch candidates (G):** C4 with no player; C9's double answer is
  behaviour, not a glitch; C12 with no worker.
- **Getters:** `Call::address_of` per script.

## 10. Considered and rejected

- **A generic "vehicle" state module for the van and the washer:** the
  measurement does not support it (§6).
- **One `vehicle_common::apply_stick_speed(max)` for the five stick-speed
  copies (detonator 600, van 900, washer 900, swim pair 200):** saves
  four bodies of five lines each but ties the modules' bound traits
  together; G12 keeps the forms separate. Recorded for the author.
- **Returning early after the 0x65 branch (C9):** changes the log.
- **`LaundryState::landed` as `u8`:** the writers store 0 and 1, the
  reader tests it [O1].

## 11. Open questions

- **Q-4dT1-13 (to 4a).** The laundry writes its velocity at actor +0x28
  and a gravity at +0x34 for `move_actor` (the local block `local` and
  `unknown_34`); 4a's `move_actor` reads them under 4a's names.
  Recommended: 4a names them (`velocity`, `gravity` views of the local
  block); T1 plans against those.
  **Answered (2026-11-18, P4-01):** 4a names the laundry's velocity and gravity views of the local block; T1 plans against those.
  4a's names (part A, round 2): `velocity()` / `set_velocity` and `gravity()` / `set_gravity` (`4a/g2/spawn_respawn.md`); C19 and §3 use them.
- **Q-4dT1-14 (to wave 5).** `SkivvyWorld` (three entry points of
  `ch/factoryworkerdirty.c`) and interrupt 0x65 sent by the worker with
  its marker. Recommended: wave 5 plans against this.
  **Answered (2026-11-18, P2-169):** wave 5 plans `SkivvyWorld` and interrupt 0x65 against this (R-up).

## 12. Checks

- [x] The C of all 74 functions read; each once in §5.
- [x] Contract complete; stop points listed (none reachable), O9.
- [x] Bands (§9).
- [x] Pointers: the worker marker, the laundry actor (O14); scripts (G10).
- [x] Closed sets: phases (G1); `landed` [O1].
- [x] No `&mut` output (C2 returns).
- [x] Types grepped: washer, laundry (`WasherForm` 4d T10, moved).
- [x] One representation.
- [x] No function over 80 lines; ≤ 6 parameters (`spawn_laundry`).
- [x] Repeated blocks: §6.
- [x] Names §8.
- [x] No initialised data, bodies or quoted C.
- [x] Declarations compile: `workers/p4d/t1/src/washing_machine.rs`.
