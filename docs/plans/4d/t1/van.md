# Plan: `actors::transformations::van` (from `ba/van.c`, `bs/van.c`, `ch/fair/coin.c`, decomp `dd255b2`)

Group decisions G1 to G12, the calls table and the group's questions:
`detonator.md` §0, §5 "Calls", §11. The swim states of the van are U2's.

## 1. Summary

The van (Witchyworld's form, transformation 0x10, class
`StateClass::VAN`, 13): ten states in `bs/van.c` (idle, drive, jump,
fall, death, drone, knockback, bounce, rest, and feeding a coin box), the
session (the family's memory, the engine sound, the collision and hit
spheres, flags 3 and 4), the van block of `ba/van.c` (steering, wheel
spin, engine pitch, the horn), the coin actor of `ch/fair/coin.c` that
flies from the van into a coin box, and the step dust 4c-5's footsteps
call.

Shape: the block `VanForm` (4d T8) with its value methods and four world
functions in `van::component`; the coin actor in `van::coin` (stage F's
`ActorInfo<W>` form); the states in `van::states` (4d §4.1 pattern;
`VanBounds`); the family's memory `VanMemory` (4d T15) in `van::states`.

## 2. Contract (ids C…)

Wraps: C27's coin counter (see the row). Random draws: C7 and C24 (one
`next_float_in(0, 359)` per spawn). Stop points: the float-to-integer
conversions of C7 and C24, unreachable in the game (C24: see O7).

| C | Original (callers) | Reads / writes | Calls | Stop points | Raw values | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|
| C1 | `bavan_entrypoint_1` (C3 `func_808000BC`) | – | `play_voice(HORN_SOUND, 1.0)`; position; 4b-1 `GridWorld::send_message_around(pos, HORN_MESSAGE 0x19, slot)` (P2-36) | none | – | – | – | – |
| C2 | `bavan_entrypoint_2` (C5 leave) | `engine_source` | `finish_source(engine_source)` (unconditional: a 0 source is passed as it is), source := none | none | the byte as `SourceId` | any, 0 included | – | – |
| C3 | `bavan_entrypoint_3` (C5 enter) | all fields | steer, target steer, wheel angle, wheel speed := 0; source := `start_source(player, None, ENGINE_SOUND)`; pitch 1.0; `set_positional(source, false)`, `set_fixed_pan(source, 0x40)`, `play_source` | none | – | – | – | – |
| C4 | `bavan_entrypoint_4`, `_5`, `_6`, `_7` (C9, C14) | `engine_pitch`; `target_steer`; `wheel_speed`; `wheel_angle` | `_5`: `clamp_symmetric(value, 50)` | none | – | any float | – | – |
| C5b | `bavan_entrypoint_8` (C9) | all fields | frame time; wheel angle += wheel speed × dt; steer := `approach(steer, target, dt × 200)`; `model_bone_overrides`; `set_weight(1.0)`; four `add(bone, 1.0, angle, steer or 0, 0)` for bones 0x2A to 0x2D (front two with the steer); position (value dropped); source positional off, fixed pan 0x40, `set_pitch(engine_pitch)`, `play_source` | none | – | – | the override set by the player's model | the position read is dead (kept: a call the stub log sees? no: `Position::get` is level 1, so dropped from the port) |
| C5 | `bsvan_entrypoint_0` leave (K&R; all exit hooks, U2), `bsvan_entrypoint_1` enter (K&R; all enter hooks, U2) | memory, the unread float (+0x174), step timer 2 | leave: `next_is(VAN)`; if not: `release_state_memory`, shadow 1.0, egg option off, pitch ideal 0, roll ideal 0, pitch `reset_rate`, roll `reset_angular_velocity`, `pop_zone`, collision `reset_size`, hit spheres `reset`, flags 3, 4 clear, C2. Enter: `previous_is(VAN)`; if not: `hold_state_memory` (`VanMemory`), C3, memory's coin box := none, +0x174 := 1.0, step timer 2 := 0, shadow 2.29998779296875, pitch rate (1000, 12), roll angular velocity (1000, 12), `push_zone`, zone max 0.12 / 1.0, collision size (110, 65), probe top 110, hit spheres `restore`, sphere 0 radius 70, sphere 1 radius 78, flags 3, 4 set, egg option on | none | – | previous / next in or out of class 13 | – | – |
| C6 | `bsvan_entrypoint_2` (4c-5 `func_800A2A00`, the step callback for the van) | – | slot emitter 8, position, `run_particle_script(STEP_DUST)` | none | – | – | – | – |
| C7 | `func_8080032C` (C10 jump, C13 drive) | – | `model_point_by_number(4)`, slot emitter 8, `run_particle_script(EXHAUST)`, `set_initial_rotation(0, 0, next_float_in(0, 359) as s32)`, `spawn(1)` | the draw's conversion: unreachable (0..359) | the `s32` passed to an `s16` parameter (low half) | – | – | – |
| C8 | `func_80800000` (stick speed; C10 to C13, C16, C17) | – | zone 0: target speed 0; else `lerp(position, 30, 900)` | none | – | – | – | – |
| C9 | `bsvan_entrypoint_3` update session (K&R; every update hook but knockback and bounce; U2) | the block | `signed_angle_difference(ideal yaw, yaw)` → C4 `_5`; horizontal speed > 1 → `remap_clamped(speed, 30, 900, 45, 1350)` else 0 → C4 `_6`; speed > 0 → factor `remap_clamped(speed, 30, 900, 0.8, 1.25)` else 0.8; not stable → `min_f32(1.9, factor + 0.3)`; C4 `_4`; C5b | none | – | – | – | – |
| C10 | `func_80800A5C` enter, `func_80800BDC` update, `func_80800E0C` exit, `bsvan_entrypoint_7` (jump 0x115) | word 0 | enter: C5, controller (no smooth, 0xED, subrange 0..0.359, duration 1, start 0.15, once), modes, yaw velocity bounded (300, 6.5), stick → ideal yaw, target yaw, C8, velocity, vertical 693.5, gravity −1200, `play_hop_cycle(1.35, 1.45)`, wheel angle 0 (C4 `_7`), word := 0; update: C7, C8, velocity; A released and rising → `reset_gravity`; phases 0 to 3 (land test, settle, turn mode 3, speed > 0 → drive else stopped → idle, A → jump); falling in water → sink; C12; C9; `set_state`. Exit: `reset_gravity` [G4], pitch, roll 0, C5 leave | none | – | phase any (G1) | – | – |
| C11 | `func_80800064` (ground decision; C17) | – | first person requested → `request_drone(Look)`; A → jump | none | – | – | – | – |
| C12 | `func_808000BC` (honk on B; C10, C13, C14, C17) | – | B pressed → C1 | none | – | – | – | `int` without `return` (G5) |
| C13 | `func_80800F50` exit, `func_80800F70` enter, `func_80801034` update, `bsvan_entrypoint_10` (drive 0x116) | – | exit: C5 leave [G4]; enter: C5, animation loop smooth (0xEC, 1.0), modes (2, 3, 1, 0xE), duration range (0.3, 1.5), speed range (30, 900, 1.0, 0.4), `set_animation_speed(1.0)`, yaw velocity bounded, pitch rate, roll angular velocity (1000, 12); update: `align_to_floor`, C8, C7, zone 0 → idle, first person requested → `request_drone(Slide)`, falling far → fall, C12, A → jump, in water → tread (0x11B), C9, `set_state` | none | – | – | – | – |
| C14 | `func_808007EC` exit, `func_80800824` enter, `func_808008D4` update, `bsvan_entrypoint_6` (fall 0x114) | word 0 | as the detonator's fall (detonator C20) with animation 0xED (start 0.359), yaw velocity bounded (300, 6.5), end 0.6939; the `case 1` falls into `case 2` (empty: no effect); stable → drone Transform (flag 0x19) or idle; in water → sink; C12; C9; `set_state` | none | – | phase any | – | `07EC` `s32` without `return` (G5) |
| C15 | `func_808004F8` exit, `func_80800520` enter, `func_808005E4` update, `bsvan_entrypoint_4` (die 0x112) | word 0, float 0 (speed) | exit: `leave_death` [G4], C5 leave; enter: animation controller, C5, speed 250, `start_death(250, 420, −1200)`, controller (no smooth, 0xD7, 0..0.3966, 1.7, once), `play_random_cry(1.8)`, word := 0; update: `update_death`, target speed := speed; phase 0 stable → end 0.7453, two voices with volume (0x417 0.8, 0x428 1.8, 18000), vertical 400, phase 1; 1 stable → end 1.0, the two voices, phase 2; 2 → 3; 3 speed > 0 → `max_f32(0, speed − 10)`; C9; `set_state(NONE)` | none | – | phase any | – | – |
| C16 | `func_80800760` exit, `func_80800788` enter, `func_808007B0` update, `bsvan_entrypoint_5` (drone 0x113) | – | `drone_exit` [G4], C5 leave; C5 enter [G4], `drone_enter`; `drone_update` [G4], C9 | none | – | – | – | – |
| C17 | `func_808013BC` exit, `func_808013E4` enter, `func_8080145C` update, `bsvan_entrypoint_14` (idle 0x11A) | – | exit: C5 leave [G4], `stop_sequence`; enter: C5, loop smooth (0xEE, 1.0), modes, yaw velocity bounded, target speed 0, `start_sequence`; update: `align_to_floor`; at marks 0.0122 or 0.5122: slot emitter 8, position, `model_point_by_number(4)`, direction := point − position, `pitch_and_yaw_of_vector`, pitch := −pitch − 10, `set_velocity_cone` with the pitch as `s16`, yaw − 10 and yaw + 10 as integers, 150, 200; random rotation; exhaust script at the point; C12; zone > 0 → drive; first person requested → `request_drone(Slide)`; in water → sink; `state_from_flags(C11(next))`; C9; `set_state` | the cone's four float→integer conversions (pitch twice as `s16`, yaw − 10 through the `s16` parameter, yaw + 10 as `s32`) and the draw's: unreachable (angles within ±360) | each as its parameter's width | – | – | `13E4` `int` without `return` (G5) |
| C18 | `func_80801118` exit, `func_80801140` enter, `func_80801198` update, `bsvan_entrypoint_11` (knockback 0x117) | – | exit: `end_knockback` [G4], C5 leave; enter: C5, `start_knockback(1)`, `play_knockback_animation(0xEF, G3 pattern)`, `set_animation_timer(controller, G3 pattern)`; update: mark 0.5 → open eyes, `knocked_into_air` → C8, `knockback_done` → idle, `set_state` (**no C9**) | none | – | – | – | `1140` `int` without `return` |
| C19 | `func_80801224`, `func_8080124C`, `func_808012A4`, `bsvan_entrypoint_12` (bounce 0x118) | – | as C18 with mode 2 and no eye mark | none | – | – | – | `124C` `int`, `12A4` `s32` without `return` |
| C20 | `func_8080130C`, `func_80801334`, `func_8080135C`, `bsvan_entrypoint_13` (rest 0x119) | – | `leave_rest` [G4], C5 leave; C5 [G4], `enter_rest`; `update_rest` [G4] → `state_after_rest`, C9, `set_state` | none | – | – | – | `135C` `s32` without `return` |
| C21 | `func_80800E60` (K&R; the van's interrupt with a fallback hook), `bsvan_entrypoint_8` (fallback `answer_interrupt`; interrupt of eight van states and U2's), `bsvan_entrypoint_9` (fallback `drone_interrupt`; the drone state, U2) | memory: coin box, target, coins left | interrupt 0x46: coin box := `Interrupt::marker`; (coins left, target) := wave 5 `coin_box_target(box)` (`chfaircoinbox_entrypoint_0`, which writes the target into the memory and returns the count); `set_reply(ACCEPTED)`; `set_state(VAN_FEED_COIN_BOX)`. Codes 0x1F, 0x20, 0x21, 0x2E, 0x4E, 0x51, 0x52: nothing (the reply stays IGNORED). Any other: the fallback | none | the count as `i32` | any `InterruptId`; the marker none: passed to wave 5 as `None` (its read through null is wave 5's) | the target written by wave 5 through the memory pointer: O6, returned | – |
| C22 | `func_8080164C` (coin phases, K&R; C23, C25) | word 0 (read in phase 3, stored last) | position; 1: ideal yaw := `yaw_between_points(pos, target) + 180`; 2: animation once smooth (0xF1, 1.2); 3: step timer 3 := 0.001 if the old phase is 2 else 0.5; 4: animation (0xF2, 1.3); 5: ideal yaw := `yaw_between_points(pos, target)`; then word := phase | none | – | phase 1 to 5 (literals) | – | – |
| C23 | `func_80801770` exit, `func_808017A0` enter, `func_80801890` update, `bsvan_entrypoint_16` (feed coin box 0x121) | word 0, memory | exit: wave 5 `coin_box_done(box)` (`chfaircoinbox_entrypoint_1`), C5 leave; enter: C5, loop smooth (0xEE, 1.0), modes, yaw velocity bounded, word := 0, C22(1); update: `align_to_floor`; 1: yaw = ideal → C22(2); 2: mark 0.08 → `play_voice_with_volume(0x56D, 1.0, 0x55F0)`, mark 0.5049 → C22(3); 3: step timer 3 counts down → `defer(C24, slot)`, coins left −1, not 0 → C22(3) else C22(4); 4: stopped → C22(5); 5: yaw = ideal → `is_locked` → rest else idle; C9; `set_state` | none | – | phase any | – | coins left from wave 5: `wrapping_sub`; **0 at entry never ends phase 3** (it counts through the `i32` range): reproduced, G (glitch candidate; reachable only if the box sends 0x46 with no coins) | – |
| C24 | `bsvan_entrypoint_15` (deferred callback queued by C23) | memory target (read) | [G4: the deferred word, the slot, is the player lookup's argument] `Players::get(slot)`, position, copy of the target, position y + 20, target y + 40, C26 spawn (duration 0.5 G3) | none | – | the slot as queued; **the player absent or out of the van session** (memory not the van's): panic "coin for a van without its memory" (glitch candidate; the queue runs before a session can end, see §3) | the deferred word as `u32` | – |
| C25 | `chfaircoin_entrypoint_0` (C24) | the coin's local block, the actor's +0x58 | 4a `spawn_at(COIN, from, 0)`; to, from, time left, duration; `play_sound_script(None, COIN_SOUND)`; returns the actor | none | – | duration 0.5 | the actor pointer ↔ `ActorIndex` | – |
| C26 | `func_80800000_chfaircoin` (the coin's update) | local block, +0x58, position | `step_timer(time left)`; t := `remap_clamped(time left, duration, 0, 0, 1)`; position := `geometry::lerp(from, to, t)`; y += `sin_radians(t × π) × 200`; time left exactly 0 → `mark_for_deletion`, `start_track(COIN_JINGLE)` | none | – | duration 0 gives NaN t (not in the game) | – | – |
| C27 | `chfaircoin_entrypoint_1` (wave 5's actor table) | – | – | – | – | – | the info record by symbol | – |

Exceptions: O6 — C21 receives the target from wave 5 as a returned value
and stores it (the original passes the memory's address). O7 — C22
stores the phase after its calls (kept); C17's conversions lie between
no stores (the emitter calls are stubs; the order kept). O9: no
reachable stop point; the specification's trap entry for C17 is a
player at its own model point (zero direction: the angles are 0, no
trap) — none.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `player->van` (+0x144, 0x18 bytes) | game state (4d T8) | `VanForm` |
| `player->kazfly` (+0x188) as the van's memory (0x14 bytes) | the family's memory (4d T15) | `StateMemory::Van(VanMemory)` |
| +0x15C word | the scratch | view `phase` (G1) |
| +0x16C float | the scratch | view `death_speed_mut` |
| +0x174 float | the scratch | `set_unread_float` (written by C5, read nowhere) |
| step timer 2 (cleared by C5), step timer 3 (the coin interval) | 4c-3 | `StepTimerId` constants of the module |
| flags 3, 4 | 4c-2 | 4c's names (set by every vehicle-like form) |
| the coin's `actorData[0..6]` (+0x18 to +0x33) and +0x58 | the actor's local block (4a `local`, Q-4a-3) and `unknown_58` | `CoinState` over `local`; +0x58 through 4a's neutral accessor of that word, wrapped by the coin's private view `duration` (Q-4dT1-9, P3-19) |
| `D_80801B90`, `D_80801C40`, `D_80801D0C` (particle scripts), `D_808002F0` (sound script), `D_80800150` (coin sound script), `D_8080015C` (the coin's info record) | ROM content | constants by symbol (G10); the record as `coin_info<W>()` |
| the ten hook tables | code | getters |

**Q-4d-7 condition (the van's memory runs inside the session).** The
memory is held by C5 enter (first state of class 13) and released by C5
leave (last). Readers and writers: C21 (an interrupt hook of a class-13
state: inside), C22 and C23 (the feed state: inside), C24 (a deferred
callback queued by C23 phase 3; 4a's queue runs within the same frame's
deferred pass, and C23 cannot leave class 13 in the frame it queues:
phase 3 hands over only to phase 3 or 4; an interrupt to another state
stays in class 13 — knockback, bounce, drone, die are class 13 — so the
memory is present when C24 runs). The panic of C24 marks the case as a
glitch candidate should the queue run later than assumed (4a's
deferral timing: Q-4dT1-10). 4a confirmed it from the C (P4-01; part A's
round 2, `4a/g2/spawn_respawn.md`): the queue runs at the end of the
frame it was filled in, after the draw; the draw changes no state, so
the argument holds.
Places (2026-11-18, `workers/apply/D/memreaders.py`, `reach.py`): the
release in C5 leave (`overlays/bs/van.c:144`), the hold and its
initialisation in C5 enter (`:163`, `:165`); the readers C21
`func_80800E60` (`:493` to `:496`), C22 `func_8080164C` (`:751`, `:766`),
C23 `func_80801770` (`:777`, `:778`) and `func_80801890` (`:830`,
`:831`), C24 `bsvan_entrypoint_15` (`:803`, queued at `:829`). The other
modules call `bs/van.c`'s session (`_0`, `_1`), `_3`, `_8`, `_9` from
`bs/vanswim.c` (U2: class 13, inside the session), the step callback `_2`
from 4c-5 (`core2/1E7BFA0.c:25`, `:209`; no memory access) and the getters
from 4c-3's state table (`core2/1E76360.c`). No reader of another
family's memory.

## 4. Types (ids T…)

Declared in `workers/p4d/t1/src/van.rs`.

```rust
/// T1 (fixed; 4d T8, moved here). +0x144.
pub struct VanForm { pub steer: f32, pub target_steer: f32, pub wheel_angle: f32,
    pub wheel_speed: f32, pub engine_source: Option<SourceId>, pub engine_pitch: f32 }
/// T2 (fixed; 4d T15, moved here; T1 names the fields, L1).
pub struct VanMemory {
    /// +0x00 [O4, O14]: the coin box that asked (interrupt 0x46's marker).
    pub coin_box: Option<MarkerId>,
    /// +0x04: where the coins fly to (written by the box, wave 5).
    pub target: Vec3,
    /// +0x10: coins still to pay (from the box; counts down in the feed state).
    pub coins_left: i32,
}
/// T3 (fixed) [O3]. The coin's local block (0x1C bytes, 4a `local`).
pub struct CoinState { pub to: Vec3, pub time_left: f32, pub from: Vec3 }
/// T4 [G1]. FallPhase, JumpPhase, DiePhase { Rolling = 0, Bounced = 1, Landed = 2, Sliding = 3 },
/// FeedPhase { Turn = 1, Open = 2, Pay = 3, Close = 4, TurnBack = 5 }.
/// T5. `VanBounds`: the detonator's bundle (detonator.md T7) without the
/// detonator's own needs, plus `DeferredWorld`, `CoinBoxWorld` (wave 5, R-up),
/// `ActorWorld` (4a) for the coin.
pub trait CoinBoxWorld {
    /// `chfaircoinbox_entrypoint_0`: the box's coin count and where the coins go.
    fn coin_box_target(&mut self, coin_box: Option<MarkerId>) -> (i32, Vec3);
    /// `chfaircoinbox_entrypoint_1`: the van has finished paying.
    fn coin_box_done(&mut self, coin_box: Option<MarkerId>);
}
```

`VanForm::engine_source` becomes `Option<SourceId>` (4d T8 has
`SourceId`, "0 is none"): O4, the one test is C2's call with 0 passed on
(the callee tolerates it) — the adapter maps 0 ↔ `None` and C2 passes
the raw byte (`finish_source` with 0 is a stub call in the log). The
`VanMemory` field types change from the interface's placeholders
(`unknown_00: u32`, `unknown_10: u32`) to the named types (L1: the owner
names; Q-4dT1-11 reports it).

## 5. Functions (ids F…)

| F | Original(s) | Rust item | Kind | C | |
|---|---|---|---|---|---|
| F1 | `bavan_entrypoint_0` | – | dropped (size, G9) | – | fixed |
| F2 | `bavan_entrypoint_1` | `honk(world, player)` (component) | ported | C1 | fixed |
| F3 | `bavan_entrypoint_2`, `_3` | `stop_van_engine`, `start_van_engine` (world functions) | ported | C2, C3 | fixed |
| F4 | `bavan_entrypoint_4` to `_7` | `VanForm::set_engine_pitch`, `set_target_steer` (clamped), `set_wheel_speed`, `set_wheel_angle` | ported | C4 | fixed |
| F5 | `bavan_entrypoint_8` | `update_van_form(world, player)` | ported | C5b | fixed |
| F6 | `bsvan_entrypoint_0`, `_1`, `_3` | `leave_van_session`, `enter_van_session`, `update_van_session` (pub: U2) | ported | C5, C9 | fixed |
| F7 | `bsvan_entrypoint_2` | `spawn_van_step_dust`; `TransformationsWorld::spawn_van_step_dust` forwards (Q-4dT1-6, P1-11) | ported | C6 | fixed |
| F8 | `func_8080032C` | `puff_exhaust` | ported | C7 | fixed |
| F9 | `func_80800000`, `func_80800064`, `func_808000BC` | `apply_stick_speed`, `ground_next_state`, `honk_on_request` | ported | C8, C11, C12 | fixed |
| F10 | `func_808004F8`, `_80800520`, `_808005E4`, `bsvan_entrypoint_4` | `die_exit`, `die_enter`, `die_update`, `die_hook` | ported | C15 | fixed |
| F11 | `func_80800760`, `_80800788`, `_808007B0`, `bsvan_entrypoint_5` | `drone_exit`, `drone_enter`, `drone_update`, `drone_hook` | ported | C16 | fixed |
| F12 | `func_808007EC`, `_80800824`, `_808008D4`, `bsvan_entrypoint_6` | `fall_exit`, `fall_enter`, `fall_update`, `fall_hook` | ported | C14 | fixed |
| F13 | `func_80800A5C`, `_80800BDC`, `_80800E0C`, `bsvan_entrypoint_7` | `jump_enter`, `jump_update`, `jump_exit`, `jump_hook` | ported | C10 | fixed |
| F14 | `func_80800E60`; `bsvan_entrypoint_8`, `_9` | `answer_van_interrupt(world, player, fallback: StateHook<W>)` (private); `van_interrupt`, `van_drone_interrupt` (pub: U2) | ported | C21 | fixed |
| F15 | `func_80800F50`, `_80800F70`, `_80801034`, `bsvan_entrypoint_10` | `drive_exit`, `drive_enter`, `drive_update`, `drive_hook` | ported | C13 | fixed |
| F16 | `func_80801118`, `_80801140`, `_80801198`, `bsvan_entrypoint_11` | `knockback_exit`, `_enter`, `_update`, `knockback_hook` | ported | C18 | fixed |
| F17 | `func_80801224`, `_8080124C`, `_808012A4`, `bsvan_entrypoint_12` | `bounce_exit`, `_enter`, `_update`, `bounce_hook` | ported | C19 | fixed |
| F18 | `func_8080130C`, `_80801334`, `_8080135C`, `bsvan_entrypoint_13` | `rest_exit`, `rest_enter`, `rest_update`, `rest_hook` | ported | C20 | fixed |
| F19 | `func_808013BC`, `_808013E4`, `_8080145C`, `bsvan_entrypoint_14` | `idle_exit`, `idle_enter`, `idle_update`, `idle_hook` | ported | C17 | fixed |
| F20 | `func_8080164C`; `func_80801770`, `_808017A0`, `_80801890`, `bsvan_entrypoint_16` | `set_feed_phase` (private); `feed_coin_box_exit`, `_enter`, `_update`, `feed_coin_box_hook` | ported | C22, C23 | fixed |
| F21 | `bsvan_entrypoint_15` | `spawn_coin_for_box(world, words: &[u32])` (a `DeferredHook<W>`) | ported | C24 | fixed |
| F22 | `func_80800000_chfaircoin`, `chfaircoin_entrypoint_0`, `_1` | `update_coin(world, actor)`, `spawn_coin(world, from, to, duration) -> ActorIndex`, `coin_info<W>() -> ActorInfo<W>` | ported | C26, C25, C27 | fixed |
| F23 | – (table entries `func_80099AA8`, `_basudie_entrypoint_11`) | `answer_interrupt_later_hook`, `death_interrupt_hook` | thin hooks (G6) | – | fixed |

65 originals: 64 planned (64 items), merged 0, split 0, deferred 0,
dropped 1 (F1).

**Calls not in `detonator.md` §5:**

| Original | Rust | Level |
|---|---|---|
| `func_801013A8` | 4b-1 `GridWorld::send_message_around(position, message, argument) -> i32` (`world::spatial`; stage F's caller deferred to 4b; R-up, Q-4dT1-7, P2-36) | 4 |
| `func_800C368C`, `func_800C334C`, `func_800C3BDC`, `func_800C31DC` | `SoundWorld::set_positional`, `set_fixed_pan`, `play_source`, `set_source_pitch` (4a group 1; the first two R-up) | 4 |
| `func_80092AD8`, `func_800E0AF0`, `func_800E0AFC` | `PlayerModel::model_bone_overrides` (4c-5 F9); `BoneOverrides::set_weight`, `add` (`bt_render::model`) | 1 / lib |
| `func_80092C90` | `PlayerModel::model_point_by_number` (4c-5 F5) | 1 |
| `func_800BA77C` | emitter `set_initial_rotation` | lib |
| `func_8009590C`, `func_8008CA30`, `func_8008B10C` | `PlayerCollision::set_probe_top`; `PlayerAnimation::set_animation_speed`; `set_animation_timer` (4c-5) | 1 |
| `func_8009DE38`, `func_8009DF18`, `func_8009D820` | `play_voice`, `play_voice_with_volume`, `play_random_cry` (R-up, 4c-5) | 4 |
| `_bastatemem_entrypoint_0`, `_1` | `state_memory = Some(StateMemory::Van(..))` / `None` (4d §5.3 case 3) | 1 |
| `func_8008E124`, `func_8008E148` | `Player::is_locked`, `slip_requested` | 2 |
| `func_800F53D0` | `Players::get(slot)` | 1 |
| `_chbaddiesetup_entrypoint_1` | 4a `DeferredWorld::defer(hook, &[slot])` | 4 |
| `_chfaircoinbox_entrypoint_0`, `_1` | wave 5 `CoinBoxWorld` (`interactables::coin_box`; R-outside) | 4 |
| `func_80108474`, `func_800FFAB0`, `func_800C4AF0` | 4a `spawn_at`, `mark_for_deletion`; `play_sound_script` | 4 |
| `func_800D9078`, `func_800EFE50`, `func_8001395C`, `func_800F1DCC`, `func_800F1DF4`, `func_800F1A88`, `func_800EFB24`, `func_800F15F8`, `func_800F0DC0`, `func_800F13F0` | `bt_core`: `step_timer`, `geometry::lerp`, `sin_radians`, `signed_angle_difference`, `yaw_between_points`, `pitch_and_yaw_of_vector`, `vec3::subtract`, `approach`, `clamp_symmetric`, `min_f32` | lib |

## 6. The cut

- `van/component.rs` (`ba/van.c`, about 80 lines): `VanForm` and F2 to F5.
- `van/coin.rs` (`ch/fair/coin.c`, about 60 lines): `CoinState`, F22.
- `van/states.rs` (`bs/van.c`, about 650 lines): constants, views, phase
  enums, `VanMemory`, `VanBounds`, `CoinBoxWorld`, session (F6), F7 to
  F9, F14, the states in the table's order (0x112 to 0x11A, then 0x121),
  F21 beside the feed state, getters, thin hooks.
- No function over 55 lines of C.

## 7. Idioms

- **C21's fallback** is a `StateHook<W>` parameter (the original's
  function pointer): `van_interrupt` passes `answer_interrupt_hook`,
  `van_drone_interrupt` passes `drone_interrupt_hook` (G6 thin hooks).
  The ignored codes are a `match` arm of seven `InterruptId` constants
  that does nothing.
- **C22's phase 3** reads the old phase word before the store at the end
  (the C stores last): keep the `match` on the argument and the store
  after.
- **C17's cone**: compute the four integers in the C's argument order;
  the second and fifth parameters are the pitch as `i16`, the third the
  yaw − 10 converted as the `s16` parameter does (`as i32 as i16`), the
  sixth yaw + 10 as `i32`.
- **C18/C19 do not call C9**: no session update while knocked back
  (reproduced, not "fixed").
- **C23 coins**: `memory.coins_left = memory.coins_left.wrapping_sub(1)`.

## 8. Names (ids N…)

| N | Original | Name |
|---|---|---|
| N1 | states (to 4c-3, Q-4dT1-3) | `VAN_DIE` 0x112, `VAN_DRONE` 0x113, `VAN_FALL` 0x114, `VAN_JUMP` 0x115, `VAN_DRIVE` 0x116, `VAN_KNOCKBACK` 0x117, `VAN_BOUNCE` 0x118, `VAN_REST` 0x119, `VAN_IDLE` 0x11A, `VAN_FEED_COIN_BOX` 0x121 (U2: 0x11B to 0x11D) |
| N2 | vocabulary | **drive** (the van's walk), **feed** (paying coins into a box), **horn**, **engine**, **step dust** |
| N3 | interrupt 0x46; the seven ignored codes | `InterruptId::COIN_BOX`; `IGNORED_INTERRUPTS` (the codes are other owners'; named where they are) |
| N4 | `VanForm` fields; `VanMemory` fields; coin fields | as T1 to T3 |
| N5 | sounds 0x505, 0x417, 0x428, 0x56D; tracks 0xE; message 0x19; actor 0x166 | `HORN_SOUND`, `CRASH_SOUND`, `CRASH_VOICE`, `COIN_SPIT_SOUND`, `COIN_JINGLE`, `HORN_MESSAGE` (P), `ActorId` `COIN` (P) |
| N6 | `bsvan_entrypoint_2` | `spawn_van_step_dust` (Q-4dT1-6) |

## 9. For the specification and the adapter

- Files `bavan.toml`, `bsvan.toml`, `chfaircoin.toml`; the van block at
  +0x144; the memory at +0x188 as `StateMemory::Van` (the adapter maps the
  pointer: 4d §9).
- **Stubs:** level 4 calls; wave 5's coin box returns a random count
  (with 0 and 1 as specials) and writes a random target; the deferral is
  a stub that logs the hook (by symbol) and the word.
- **Bands:** C9 speed 1.0 and 0.0 boundaries, 30 and 900; C4 `_5` ±50;
  C5b the approach step; C15 speed 10, 0, 9.99; C22 phase 3 after 2 and
  after 3; C23 coins 1, 2, 0 (the wrap case: one step only); C26 time
  left exactly 0 and one frame above.
- **Glitch candidates (G):** C23 with 0 coins; C24 without the memory.
- **Getters:** `Call::address_of` per script.

## 10. Considered and rejected

- **Sharing the van's and the washer's copied hooks** (Q-4d-6): see
  `washing_machine.md` §6 — four pairs over 0.85, differing in ids,
  animations and literals; no shared helper beyond what a parameter list
  of six literals would carry. Kept separate (G12).
- **The memory target as a `&mut Vec3` out-parameter to wave 5:** O6;
  the box returns it.
- **`coins_left` as `u32`:** the C tests "not zero" after a decrement of a
  signed word from the box; `i32` with a wrapping decrement keeps both.
- **`kind_float` (P) as T1's name of the actor's +0x58** (the planner's
  Q-4dT1-9): replaced by 4a's neutral accessor (P3-19, §E Q-5c6-7 (a)).

## 11. Open questions

- **Q-4dT1-6 (against the interface plan §5.2.1; answers 4c-5's demand).**
  4c-5 `animation.md` §0.3 asks `PlayerStatesWorld` for `snowball_size`,
  `snowball_step`, `van_step`, `washer_step`; the interface already has
  them on `TransformationsWorld` as `snowball_size_for_health`,
  `spawn_snowball_debris`, `spawn_van_landing_dust`,
  `spawn_washer_landing_dust`. The caller (`func_800A2A00`) runs them on
  every footstep event of the form, not on landings. Recommended: rename
  the two to `spawn_van_step_dust`, `spawn_washer_step_dust`; 4c-5 uses
  the interface's trait and names. Assumed: the rename.
  **Answered (2026-11-18, P1-11):** renamed `spawn_van_step_dust` and `spawn_washer_step_dust` on `TransformationsWorld`; 4c-5 uses that trait and these names.
- **Q-4dT1-7 (to 4b).** `func_801013A8` (the horn's send to the props
  near a point): no 4b plan row found by T1; stage F deferred it to 4b.
  Recommended: 4b names it (`send_to_props_near`).
  **Answered (2026-11-18, P2-36):** T3's name and signature in 4b-1's `world::spatial`: `GridWorld::send_message_around(position, message, argument) -> i32` (C1, the calls table).
- **Q-4dT1-9 (to 4a group 1/2).** The coin uses the actor's +0x58 (4a
  `unknown_58`, "first toucher") as its flight duration. Recommended: a
  neutral name for a kind's spare float (`kind_float`), the coin's view
  names it duration; assumed: T1 names it `kind_float` (P).
  **Settled (2026-11-18, P3-19):** covered by §E Q-5c6-7 (a): +0x58 is 4a's neutral accessor of that word, wrapped by the coin's private view; T1's `kind_float` (P) goes (§10).
- **Q-4dT1-10 (to 4a group 2).** When the deferred queue runs relative to
  the state machine's update (same frame assumed in §3).
  **Answered (2026-11-18, P4-01):** 4a is asked to confirm T1's timing assumption (the deferred queue in the same frame); the plan keeps it.
  Confirmed by 4a (part A, round 2): the queue runs at the end of the frame it was filled in, after the draw (`4a/g2/spawn_respawn.md`); §3's argument holds.
- **Q-4dT1-11 (report, interface T8/T15).** `VanForm::engine_source` as
  `Option<SourceId>`, `VanMemory` named `coin_box`, `target`,
  `coins_left` with types `Option<MarkerId>`, `Vec3`, `i32`. Recommended:
  accept.
  **Answered (2026-11-18, P2-122):** accepted: `engine_source: Option<SourceId>`, `coin_box`, `target`, `coins_left`.
- **Q-4dT1-12 (to wave 5).** `CoinBoxWorld` (`chfaircoinbox_entrypoint_0`
  returns the count and the target; `_1` is told the van is done);
  interrupt 0x46 sent by the box with its marker. Recommended: wave 5's
  coin box plans against this.
  **Answered (2026-11-18, P2-169):** wave 5 plans `CoinBoxWorld` and interrupt 0x46 against this (R-up).

## 12. Checks

- [x] The C of all 65 functions read; each once in §5.
- [x] Contract complete; stop points (C7, C17) unreachable, O9 stated;
      the wrap of C23.
- [x] Bands (§9).
- [x] Pointers: the memory, the coin box marker, the coin actor (O14).
- [x] Closed sets: phases (G1); interrupt codes as constants.
- [x] No `&mut` output (C21 returns the target).
- [x] Types grepped: van, coin, `VanForm`/`VanMemory` (4d T8/T15, moved).
- [x] One representation.
- [x] No long function; ≤ 4 parameters.
- [x] Repeated blocks: knockback/bounce (two states, kept, as U1).
- [x] Names §8; no placeholder (+0x174 `unread_float`).
- [x] No initialised data, bodies or quoted C.
- [x] Declarations compile: `workers/p4d/t1/src/van.rs`.
- [ ] Not checked: 4a's deferral timing (Q-4dT1-10); wave 5's box.
