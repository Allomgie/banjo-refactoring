# Plan: `player::states::drone::{transform, vanish}` (from `bs/drone/xform.c`, `bs/drone/vanish.c`, decomp `dd255b2`)

Group questions and shared types: `drone.md` §0 (Q-4dS1-2 the memory names, T3, T6 flag
`TRANSFORMING`, T11 the tables). Callees: `CALLEES.md`.

## 1. Summary

Two drone modes with their own heap memory. **Transform** (row 3): nine timed phases — the
player floats up 90 units inside two opposing sparkle spirals while the model wobbles and the
screen turns red, a burst of sparkles, the change of transformation in phase 6, then the
reverse and the resting state. **Vanish** (row 5): sparkles rise, the player fades out with a
music cue and stays hidden for two seconds, then rests. Both follow the drone's root (one
family).

## 2. Contract (C …)

| Id | Original (callers) | Reads / writes | Calls (in order) | Stop | Raw | Wraps | Domain | Adapter | Not obs. |
|---|---|---|---|---|---|---|---|---|---|
| C1 | xform `func_80800000`, vanish `func_8080019C` (set-ups) | – | `run_script(emitter, None, None, 1.0, script)`, `set_asset(emitter, asset)` | none | vanish `_19C`: the asset travels in a parameter declared as a pointer [D] | none | – | – | – |
| C2 | xform `func_80800304`, `func_808002CC` | `DroneMemory` | `_304`: emitter 0 ← `EmitterManager::add(50)`, C1 (asset 0x6F7); emitter 1 ← `add(50)`, C1 (0x6F8); countdown 0, time 0, speed 1, radius 55, sparkle size 0.35, spiral off; `_2CC`: `remove` emitter 1, then 0 | none | – | none | – | – | – |
| C3 | xform `func_8080051C` (update), `func_808000E4` (C3), `func_80800050` (C3) | memory | `_51C`: countdown −= `delta()`; while < 0: C3 step, time += 0.017 × speed, countdown += 0.017; step: `player_position()` (the **main** player's), `fraction_of_period(time, 0.38)`, `sin_cos_degrees(360 × f)` [D: the pair `800137F4`, `80013788`, the cosine left in a register]; emitter 1 at (+sin × radius, `lerp(fraction_of_period(time, 1.14), 0, 130)`, +cos × radius); C3 `_050`; `set_origin`; `spawn(1)`; again from the main player: angle `(1 − fmod(f + 0.5, 1)) × 360`, emitter 0 at (−`sin_degrees` × radius, `lerp(…, 130, 0)`, −`cos_degrees` × radius); `_050`: velocity box `truncate_to_i32(dir × 30) as i16`, 10 (both corners), `set_start_size_range(size, size)` | `_050`: `truncate_to_i32` of a NaN direction (a NaN time) [O9: stop after the first emitter's spawn of that step] | the velocity's halfwords | the truncation to a halfword of ±30 at most | time finite [A: it grows from 0 by fixed steps]; `delta()` finite (an infinite delta never ends the loop: O9 stop, [A]) | – | – |
| C4 | xform `bsdronexform_entrypoint_0` (the pose hook, set by C5 `_6BC`), `func_8080069C`, `func_808006BC`, `func_80800724` | memory +0x20 to +0x28 | hook: `Players::get(slot)`; for axes 0 to 2: `sine_wave(elapsed + axis / 3 × 0.5, 0.5) × scale × wobble + scale`; `BonePose::set_scale(pose, 3, scales)`; `_6BC`: elapsed 0, scale 1, wobble 0, `set_pose_hook(Some(hook))`; `_69C`: `set_pose_hook(None)`; `_724`: elapsed += `delta()` [D: called with the player] | none | – | none | – | the hook is an address (R-hook) | – |
| C5 | xform `func_80800758` (enter, update) | memory phase, spiral, height, wobble; timer 0 | phase stored first; 1: spiral on, start height ← `Position::y`, speed 0.28, radius 180, size 0.04, wobble 0.05, physics mode 7, timer 2.8, voice; 2: timer 0.5, physics mode 0xB; 3: 0.05; 4: 0.8; 5: position + 30 up, camera `move_towards(player_view, pos, 80)`, C6, timer 0.1; 6: `start_shake_at(2, 80, 0.85, pos)`, voice, `refill_on_change(transformation(), wanted)`, `set_transformation(wanted)`, `reload_model`, `state_animation(TransformEnd)` → loop, timer 0.1; 7: 0.8; 8: 1.0; 9: spiral off, timer 0.7, physics mode 7 | none | phase as `i8` | none | phases 1 to 9 (literals; another stores only) | – | – |
| C6 | xform `func_808003EC` (C5) | – | eight `run_script` calls at the position; the returned emitter chains into the next (3 groups) | none | – | none | – | – | – |
| C7 | xform `_2` enter (row 3) | memory, flag | memory ← `Some(default)`; `state_animation(Transform)` → loop; `set_modes(1,1,3,7)`; velocity, target velocity `None`; pitch, roll ideal 0; collision mode 6; C2; C4 `_6BC`; from ← `transformation()`; target ← `wanted_transformation()`; set `TRANSFORMING`; phase 0; C5(1) | none | the transformations as bytes | none | – | – | – |
| C8 | xform `_3` update | memory, timer 0 | spiral on → C3; C4 `_724`; by phase: 1: `count_down(0)`, `set_y(start + p(0→90))`, speed, radius, size, scale, wobble from `timer_progress`, then the three tint values each through `truncate_to_i32` → `set_tint(r, g, b, 0)`; done → C5(2); 2 to 4: one value, done → next; 5, 6: done → next; 7: scale; 8: size, wobble, tint, **then** `count_down(0)` → C5(9); 9: `count_down`, `set_y(start + p(90→0))`, done → `set_state(resting_state)` (the only `set_state`) | the tints' `truncate_to_i32` of a NaN progress [O9: after the scale and wobble stores of phase 1 / 8; A: timer 0 is finite] | `timer_progress = remap_clamped(timer, duration, 0, from, to)` | none | – | – | – |
| C9 | xform `_1` exit | memory, flag | collision mode 1; `set_tint(255,255,255,0)`; C2 `_2CC`; C4 `_69C`; `announce_again`; clear `TRANSFORMING`; memory ← `None` | none | – | none | – | – | – |
| C10 | vanish `func_80800000` (enter, update), `func_8080021C`, `func_808001E4`, `func_808000CC`, `func_808002A4` | `VanishMemory`; timer 0 | phase: 1: timer 0.3; 2: `start_track_at(0x1C, −1)`, `stop_track_at_zero(0x1C)`, timer 0.4; 3: `set_shown(0)`, `fade_track(0x1C, 0, 2000)`, timer 2.0; **then** phase stored; `_21C`: countdown, time 0, speed 1, emitters A, B ← `add(60)`, C1 (0x9E5, 0x9E2); `_1E4` [D: called without arguments]: remove B, then A; `_0CC`: `player_position_of(player)`, scripts low at the feet (B, A), y + 130, high (B, A); `_2A4`: as C3's loop with 0.02 | as C3's loop | – | none | as C3 | – | – |
| C11 | vanish `_0` enter, `_1` update, `_2` exit (row 5) | memory | `_0`: memory ← `Some(Vanish(default))`; `state_animation(Look)` → loop [D: the duration travels as integer bits through an undeclared callee]; `set_modes(1,1,3,7)`; collision mode 6; C10 `_21C`; phase 0; C10(1); `_1`: 1: sparkles, `count_down` → C10(2); 2: sparkles, `count_down`, `set_alpha(truncate_to_i32(remap_clamped(timer, 0, 0.4, 0, 255)))`, done → C10(3); 3: `count_down` → `resting_state`; `set_state(next)`; `_2`: C10 `_1E4`, collision mode 1, `reload_model`, memory ← `None` [D: an `int` function without a `return`] | `_1`: `truncate_to_i32` of a NaN progress [O9, after the sparkles; A] | – | none | – | – | – |

## 3. State

| Original | Kind | Rust |
|---|---|---|
| player +0x18C block (0x34) | heap, the mode's | `Player::drone_memory: Option<DroneMemory>` (interface T16, S1's names, Q-4dS1-2) |
| player +0x188 block (0x1C) | heap, the mode's | `StateMemory::Vanish(VanishMemory)` (T13, S1's names) |
| `D_808011F0` and its rest, `D_8080121C` to `D_8080134C`; `D_80800560`, `56C`, `578` | initialised data (particle scripts) | `DroneSparkleScripts` in `StateTables` (drone.md T11), `Vec<i16>` each, read from the ROM (D-11); read lengths from the mapping's data entries |
| `D_80801370` (64 bytes, `.bss`) | – | none: nothing reads or writes it (O10) |
| timer 0 | step timer | `PHASE_TIME` per module (T9) |

**Q-4d-7 evidence (the family's memory as an enum, QUESTIONS_W4_W5).** Readers of
`DroneMemory`: C2 to C9, all inside the transform mode between its enter (allocation, C7's
first call) and its exit (C9 frees last; the pose hook C4 is removed before). The pose hook is
the only reader outside the hooks; it is set in C7 after the allocation and removed in C9
before the free, so it runs only while the block exists. Readers of `StateMemory::Vanish`: C10,
C11, between the vanish enter's allocation and its exit's free (the emitters freed first).
No reader of another family's memory. The interrupt entries (`answer_interrupt_later`) read
nothing.
Checked against the C (2026-11-18, part D's apply run, `workers/apply/D/memreaders.py`): the
drone memory (+0x18C) is touched only in `bs/drone/xform.c` (the readers
`func_808000E4` :93, `func_808002CC` :125, `func_808003BC` :148, `func_808003CC` :153,
`func_8080051C` :178, `func_808006BC` :218, `func_80800714` :231, `func_80800724` :236, the
enter `bsdronexform_entrypoint_2` :326) and by `ba/dronemem.c` (allocate, free, clear) and
`core2/1E72180.c:163`, `:164` (clear both pointers, no read) and `:306`, `:307` (the empty
entries); the state
memory (+0x188) of the vanish only in `bs/drone/vanish.c` (`func_80800000` :31,
`func_8080019C` :67, `func_8080021C` :81, `bsdronevanish_entrypoint_0` :107,
`bsdronevanish_entrypoint_1` :123). No function outside the two mode TUs reads either block;
the other users of +0x188 are the other families' own TUs (S3's flight, S5's first person,
T1's van), each reading its own layout. Q-4d-7's condition holds for S1.

## 4. Types

```rust
pub struct TransformPhase(pub i8); // [O2: literals 0 to 9]
pub struct VanishPhase(pub u8);    // [O2: literals 0 to 3]
pub struct DroneSparkleScripts { transform_emitter, transform_burst: [_; 8], vanish_emitter, vanish_low, vanish_high } // Vec<i16> each
```
The two memories with S1's names: `src/drone_transform.rs` (`DroneMemoryS1`, `VanishMemoryS1`
show the completed fields; the porter writes them into the interface's structs).

## 5. Functions (F …)

| Id | Original(s) | Rust item | Kind | C | f/p |
|---|---|---|---|---|---|
| F1 | xform `func_80800000`, vanish `func_8080019C` | `start_emitter(world, emitter, script, asset)` | merged near copies (they differ in the script only; parameterised, Q-4d-6's form) | C1 | preferred |
| F2 | xform `func_80800304`, `func_808002CC` | `create_spirals`, `free_spirals` | ported | C2 | preferred |
| F3 | xform `func_8080051C`, `func_808000E4`, `func_80800050` | `run_spirals`, `step_spirals`, `aim_sparkles` | ported | C3 | preferred |
| F4 | xform `bsdronexform_entrypoint_0`, `func_8080069C`, `func_808006BC`, `func_80800724` | `wobble_pose` (4c-5 `PoseHook`), `stop_wobble`, `start_wobble`, `advance_wobble` | ported | C4 | fixed (hook) |
| F5 | xform `func_808003BC`, `func_808003CC`, `func_808003DC`, `func_80800704`, `func_80800714` | – (field stores `spiral_speed`, `spiral_radius`, `sparkle_size`, `wobble`, `scale`) | inlined: one store each [D: `3CC`, `3DC`, `704` are `int` without `return`] | C5, C8 | preferred |
| F6 | xform `func_80800758`, `func_808003EC`, `func_80800B5C` | `enter_phase`, `burst_sparkles`, `timer_progress` | ported | C5, C6, C8 | preferred |
| F7 | xform `_2`, `_3`, `_1` | `drone_transform_enter`, `_update`, `_exit` | ported | C7 to C9 | fixed |
| F8 | vanish `func_80800000`, `func_8080021C`, `func_808001E4`, `func_808000CC`, `func_808002A4` | `enter_vanish_phase`, `create_vanish_emitters`, `free_vanish_emitters`, `spawn_vanish_sparkles`, `run_vanish_sparkles` | ported | C10 | preferred |
| F9 | vanish `_0`, `_1`, `_2` | `drone_vanish_enter`, `_update`, `_exit` | ported | C11 | fixed |

30 functions: 23 items; one merge (F1, two functions), five setters inlined (F5); none
deferred or dropped. The interrupt entries are `drone_answer_interrupt_later` (drone.md F5).

## 6. The cut

`states/drone/transform.rs` (21 functions; the 83-line update becomes a `match` on the phase
with one or two lines per arm through `timer_progress`), `states/drone/vanish.rs` (9). F1 sits in
`states/drone.rs` (the family's root), used by both.

## 7. Idioms

- F5: the memory's setters are plain stores (`memory.spiral_speed = …`): the C functions exist
  only as setters (O3 views not needed: the memory is a struct).
- C3 and C10's fixed-step loops: after the subtraction, the step repeats as long as the
  countdown is below zero, and each pass adds the fixed step to it, as the original (a NaN
  countdown skips the loop).
- C8 phase 8: the countdown after the tint, unlike the other phases (O7: kept).
- C10: the phase stored after its set-up, C5 before (O7: kept per mode).

## 8. Names (N …)

N1 **transform** / **vanish** modes; N2 **spiral**, **burst**, **wobble**, **tint**; N3 the memory
fields (Q-4dS1-2); N4 `TRANSFORMING` (drone.md T6); N5 `timer_progress`.

## 9. For the specification and the adapter

- Hooks through the drone root (drone.md F3); the pose hook by `Call::address_of` (R-hook).
- Specials: every phase's entry and each phase's timer at 0, one delta, above; delta 0 and
  several steps per frame (the loops); NaN timer (O9 stops: tint, alpha); spiral off;
  transformation pairs (from, wanted) equal and different; the main player another slot than
  the transforming one (C3 reads the main player's position: the original's, recorded);
  vanish phases 1 to 3.
- Stubs: `run_script`, `set_asset`, emitter add/remove, `set_tint`, camera `move_towards`,
  `start_shake_at`, the music calls, `set_alpha`, `set_shown`, `reload_model`,
  `refill_on_change`, `set_transformation`; levels 1 to 3 run (Q-4dS1-1, P1-01: the callee overlays named in the
  specification's `overlays`, runner I20, allowed by `"<overlay>:*"`).
- Adapter: the two memories' bytes in the original's layout (+0x14 of the vanish block and the
  padding are not compared).

## 10. Considered and rejected

- Keeping F5's five setters as functions: one store each, no other caller.
- One loop helper for the two fixed-step loops (0.017 and 0.02): the bodies differ (spiral
  step vs. sparkle spawn) and the memories are different types; two short loops are clearer.
- Using this player's position in C3: the original reads the main player's; changing it would
  change multiplayer output (a glitch candidate, listed in §9, not fixed).

## 11. Open questions

None beyond Q-4dS1-2 (the memory names, drone.md) and Q-4dS1-9 (where the scripts live), both
answered (P2-118: S1's names as applied here; P1-03: `StateTables`; `drone.md` §0.3).

## 12. Checks

Brief §10 ticked; 30 functions once; stop points: C3 (the halfword velocity), C8 (tint), C11 (alpha) [O9 with A];
wraps: the truncations to a halfword and to a word (`truncate_to_i32`) named; O1, O2, O7, O9, O10, R-hook cited; Q-4d-7
evidence (§3); declarations compile (`src/drone_transform.rs`).
