# Plan: Kazooie's moves — `actors::player::states::kazooie::{die, leg_spring, hatch, shock_jump, ow, springy_step_shoes, claw_clamber_boots, wing_whack}` (S4 unit 2; from `bs/kaz/die.c`, `bs/kaz/spring.c`, `bs/kaz/hatch.c`, `bs/kaz/shock.c`, `bs/kaz/ow.c`, `bs/kaz/shoesspringjump.c`, `bs/kaz/shoessuckspline.c`, `bs/kaz/wingwhack.c`, decomp dd255b2)

The group's progress note, cut, state names (§8) and questions (§11) are
in [kazooie.md](kazooie.md). Callee names and reach:
[CALLEES.md](CALLEES.md).

## 1. Summary

Eight small families of Kazooie alone, all in U1's family
(`KazooieBounds`, Q-4dS4-2): her death (0x101), the leg spring (0xC6:
wind-up, the strong flap, the hover until A is let go), hatching an egg
(0xC5, an interrupt handler for the egg's request), the bounce on a shock
spring pad and the high jump from it (0xC3, 0xC1), the light and heavy
knockback (0x100, 0x13A), the springy step shoes' jump (0x186), the claw
clamber boots' wall walk (0x188 walking, 0x187 standing; its interrupt
handler is the walk's, the run's, the jump's and the fall's interrupt
entry) and the wing whack (0xC2 on the ground, 0xC4 in the air). Module
names: the mapping calls `bs/kaz/spring.c` `feathery_flap` and
`bs/kaz/shock.c` `leg_spring`; the read gives the leg spring and the
shock-pad jump: renamed (N1, Q-4dS4-5). No stop point; no random draw of
the unit's own (the cry of `play_random_cry` is the callee's).

## 2. Contract (ids C)

Common rows as U1 §2 (hooks, one `set_state`, no stop point).

| Id | Original(s) (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_bskazdie` | – | eight `puff_low(angle, 230)` for angle 0, 45, …, 315 (a float loop while below 360) | none | – | none | – | – | – |
| C2 | `bskazdie_entrypoint_0` to `_3` (0x101; interrupt `_basudie_entrypoint_11`) | r position, hit origin, yaw; w float 0 (speed), word 0 (phase), timer 0, yaw, physics, camera | enter: U1 F2; the death animation's first part; S1's `announce_death`; `play_random_cry(1.8)`; the yaw away from the hit (`yaw_towards_point(hit_origin, position)` + 180, normalised) applied; float 0 := 250 along it; modes; physics 3; vertical 510, gravity −1400; pitch rate; `set_state_camera(10)` (4b-3 F23); `set_death_camera_height(dynamic_camera_of(player), 30)` (L1 F11 through `CameraWorld`); `play_death_music`; timer 0 := 3.5; `disable_marker_collision`; `close_eyes`; word 0 := 0. Update: S1's `set_death_terminal_velocity`; target speed := float 0; `align_to_floor_scaled(false, …)`; phase 0 with `about_to_land(130)`: the full animation, vertical 400, the full cry, a step sound, `rumble_fading(1, 1, 0.4)`, C1, phase 2; phase 2: float 0 := max(float 0 − 12, 0), above 140 a dust cycle, a mark → duration 4, stopped → phase 3, float 0 := 0; timer 0 runs out → S1's `trigger_death`; `set_state(NONE)`. Exit: `reset_gravity`, pitch and roll ideals 0, `clear_forced_camera`, `open_eyes`, U1 F3 | none | phases 0, 2, 3 (1 unused) | none | – | – | – |
| C3 | `func_80800000_bskazspring` | r stick | zone not 0 → target speed `lerp(position, 80, 200)`, else 0 | none | – | none | – | – | – |
| C4 | `func_80800064_bskazspring` (C5) | w byte 0 of word 0 (phase), word 1 (Z queued); stick zones, gravity, terminal velocity | 0: `pop_zones`, reset gravity and terminal velocity. 1: the wind-up animation, modes, target speed × 0.7, gravity −1200, terminal −533.3, `push_zones`, zone maxima 0.03 and 1, word 1 := 0. 2: yaw update 2, turn mode 3, `turn_within(1)`, yaw ideal from the stick (the C tests the function's address: always true), target yaw, horizontal velocity, C3, vertical 1293, a voice. 3: the hover loop (the fly animation). Byte 0 := phase | none | the phase as a signed byte | none | phases 0 to 3 | – | – |
| C5 | `func_80800244`, `func_80800270`, `func_808002A0_bskazspring`, `bskazspring_entrypoint_0` (0xC6, the leg spring; interrupt `func_80099B94`) | r phase, A, Z, vertical velocity | exit: C4(0), U1 F3. Enter: U1 F2, byte 0 := 0, C4(1). Update: 1: an effect at 0.22, at 0.3 → C4(2); 2: C3, stopped → C4(3); 3: C3, A released or stable → 0xDF; Z pressed → word 1 := 1; word 1 and falling and Glide → 0xBE | none | – | none | – | getter by address | – |
| C6 | `func_80800000_bskazhatch` | w byte 0 of word 0 | 0, 3: nothing; 1: the sitting animation, modes, speed 0; 2: the hatching animation; byte 0 := stage | none | stage as a signed byte | none | 0 to 3 | – | – |
| C7 | `func_808000A8`, `func_808000D4`, `func_80800108`, `func_808001E4`, `func_80800220_bskazhatch`, `bskazhatch_entrypoint_0` (0xC5; its own interrupt `func_80800108`) | r interrupt, its marker, word 1 (the egg), the egg's answers; w reply, physics mode | exit: C6(0), F3. Enter: F2, byte 0 := 0, word 1 := none, C6(1). Interrupt: 0x15, 0x1C, 0x1D, 0x1E, 0x25 → reply 1; 0x53: no egg yet → word 1 := the interrupt's marker, `send_message(egg, 0xA0, 0)` ≤ 0 → `start_track(0xE)`, physics 7; reply 2; others → `answer_interrupt`. `1E4`: `is_locked` → `state_animation` (`_badata_entrypoint_32`: the table's state), else 0xBB. Update: 1: three voices at marks; at 0.46 an egg answering `send_message(egg, 0xA0, 1)` ≤ 0 → C6(2), else C6(3); 2: a voice; stopped → physics 2, `send_message(egg, 0x18, slot)` > 0 → **return without `set_state`**, else `1E4`; 3: a voice; stopped → `1E4` | none | interrupt codes as `InterruptId`; the egg as `Option<MarkerId>` in word 1 (Q-4dS2-2 (a)'s form) | none | the slot is the player's (+0x184, 4c-1 `slot`) | getter; the egg marker by the adapter's marker map | – |
| C8 | `bskazshock_entrypoint_0` (C9, C10, U1 `kazooie_jump_update`) | r the model point | `model_point` then `create_from_script(point, 0, 1, 1, sparks)` (4c-5 / 4b particles; the spark script is ROM content, T1) | none | – | none | – | the script by symbol (O14) | – |
| C9 | `bskazshock_entrypoint_1` to `_4` (0xC3, the bounce on a shock spring pad, from U1's jump; interrupt `func_80099B94`) | r stick, frame counter, velocity, A; w word 0 (A still held), word 1 (phase), byte 0 of word 2 (a sound source) | enter: F2; the bounce animation's first part; modes; yaw from the stick; target yaw; U1 F7; horizontal velocity; a sound source allocated (`allocate_source`) into byte 0 of word 2, then its listener mode, reinit, release policy 3, sound, pitch sweep; word 0 := 1, word 1 := 0. Update: sparks (C8) every frame in the air, on the ground every odd frame (`frames() % −2 ≠ 0`); F7; A released while rising → reset gravity; phase 0: fall damage ahead → 0xE0; `about_to_land(130)` → the full animation, phase 1; phase 1: play the source at 0.11, a duration at 0.4036, stopped → 0xBB; `about_to_land(60)`: before 0.5 with A released → word 0 := 0, stable → speed 0; at 0.5 with word 0 → 0xC1; at 0.5551 vertical 180; falling into water → 0x160. Exit: `finish(source)`, `pivot_height` (a getter: its result is not read), F3 | none | the source id is a byte (`SourceId`) | none | – | – | `pivot_height`'s call (4c-5 names it a getter: no effect, dropped; §10) |
| C10 | `bskazshock_entrypoint_5` to `_8` (0xC1, the high jump from the pad; interrupt `func_80099B94`) | r velocity, A, stable; w word 1 | enter: F2; the launch animation from its middle; modes; yaw from the stick; F7; horizontal velocity; vertical 1820, gravity −1200; a sound; `use_ability(0x45)`; word 1 := 0. Update: F7; an effect at 0.61; A released while rising → reset gravity; word 1 = 0 → sparks, falling → 0xDF; in the air: fall damage → 0xE0, FeatheryFlap → 0x15C, falling and Glide → 0xBE. Exit: reset gravity, F3 | none | the table's three trailing zero words (padding) | none | – | – | word 1 (stored 0, never set otherwise: the test always holds) |
| C11 | `func_80800000`, `func_80800028`, `func_80800098`, `func_8080015C`, `func_80800184`, `func_808001F0_bskazow`, `bskazow_entrypoint_0`, `_1` (0x100 light, 0x13A heavy; interrupt `func_80099AA8`) | r knockback, water, vertical velocity | exits (identical): `end_knockback`, F3. Enters: F2, `start_knockback(1 or 2)`, `play_knockback_animation_with(0xC9, start, 2.1 or 2.5, 1.2 or 1.8)`, the controller's timer. Updates (identical): `open_eyes` at 0.3; `knocked_into_air` → F7; `knockback_done` → 0xBB; in water not rising → 0x160 | none | – | none | – | – | – |
| C12 | `func_80800000_bskazshoesspringjump`, `bskazshoesspringjump_entrypoint_0` to `_3` (0x186; interrupt `func_80099B94`) | w word 0 (phase); shoes | phase 0: reset gravity; 1: the crouch animation, modes, speed 0, gravity −2700; 2: `spring_puff_large`, physics 6, vertical 3207, a random-pitch voice. Exit: phase 0, `set_shoes(AVAILABLE)`, `set_alarm_muted(0)`, F3. Enter: F2, `set_alarm_muted(1)`, word 0 := 0, phase 1. Update: 1: at 0.4744 → phase 2; 2: animation timer below 0.87 → `spring_puff_small`; F7; stopped → 0xDF | none | – | none | – | – | – |
| C13 | `bskazshoessuckspline_entrypoint_0` (the interrupt hook of 0x187, 0x188 and of U1's walk, run, jump, fall) | r shoes mode, interrupt, flag 0x3D, the interrupt's position | mode 4 (claw clamber boots) and interrupt 0x58: flag 0x3D clear → `attach_to_clamber(position)` true → flag 0x3D set, `set_state(0x188)`, reply 2 (else nothing); **any other mode or interrupt** → `answer_interrupt` | none | flag 0x3D is 4c's (§7; name proposed to 4c) | none | – | – | – |
| C14 | `func_808000A4`, `func_80800110_bskazshoessuckspline` (C15) | r previous / next state's traits (0x800) | `A4` (into the wall walk from a state without trait 0x800): 4c-6's `_3` `enter_wall_walk` (P2-99; C15's collision mode 0xA: the wall), shadow off, light mode 3, `force_camera(0x19)`. `110` (out to a state without 0x800): 4c-6's `_2` `leave_wall_walk` (P2-99; collision mode 1), flag 0x3D cleared, shadow on, light mode −1, `clear_forced_camera` | none | trait 0x800 (4c-3 `StateTraits`, name proposed: `WALL_WALK`) | none | – | – | – |
| C15 | `bskazshoessuckspline_entrypoint_1` to `_8` (0x188 walk, 0x187 stand) | r stick, shoes, path, clamber kind | exits (identical): C14 `110`, F3. Walk enter: F2, C14 `A4`, U1's `start_run_animation(4)`, modes. Walk update: `reset_fall_height`, U1's `run_effects`, F7, `update_wall_walk`; zone 0 and slower than 1 → 0x187; A → F4; `near_path_start(100)` or shoes not 4 → 0xDF; `side_flag` → 0xC7; `at_end`: clamber kind 2 → `drone_state(JumpTo(clamber_exit_point))`, else 0xC7. Stand enter: F2, C14 `A4`, the idle loop, modes, speed 0. Stand update: flag 0x3D and mode 4 → `update_wall_walk`, a zone above 0 → 0x188; else far fall → 0xDF, else 0xBB | none | – | none | – | getter | – |
| C16 | `func_80800000_bskazwingwhack` (C17, C18) | r position, dragon | an emitter from slot 0xA; rotation from the yaw towards the wing point + `angle` (normalised) and `roll`; asset 0x619 as the dragon, else 0x618; `run_script(emitter, wing, none, 1.0, trail)` (the trail record: ROM content, T1) | none | – | none | angle, roll: code literals | the record by symbol (O14) | – |
| C17 | `func_808000DC`, `func_80800148`, `func_80800278_bskazwingwhack`, `bskazwingwhack_entrypoint_0` (0xC4, the air wing whack; interrupt `func_80099B94`) | r speed, hit sphere 1's radius, animation timer; w float 0 (speed), float 1 (radius), flags 0x36, 5, hit spheres | exit: hit spheres reset, flag 0x36 cleared, gravity and terminal reset, yaw := the drawn yaw, model facing 1, F3. Enter: F2; the animation; modes (bounded yaw); bounded speed 400, 7.5; flags 0x36, 5 set; float 0 := min(horizontal speed, 1200) as target; facing 3; drawn yaw := yaw; vertical 0, gravity −200, terminal −60; a voice; hit spheres set (4c-4 F10), float 1 := sphere 1's radius. Update: target yaw := yaw; sphere 1's radius from `remap_clamped` of the timer (rising before 0.5, falling after); three effects at marks; between 0.16 and 0.82 two trails (C16 at bones 7 and 9); at 0.64 not about to land within 10 → 0xDF; stopped → 0xDF; FeatheryFlap → 0x15C | none | flag 0x36 is 4c's | none | – | – | the extra copy of the timer (matching artefact) |
| C18 | `func_808004A8`, `func_808004DC`, `func_80800580_bskazwingwhack`, `bskazwingwhack_entrypoint_1` (0xC2, the ground wing whack; interrupt `func_80099B94`) | r the controller's timer; w hit sphere 2, flag 0x36, speed | exit: spheres reset, flag 0x36 cleared, F3. Enter: F2, the animation, modes (physics 0xE), bounded speed 300, 6.5, velocity none, speed 0, spheres set, sphere 2's two setters. Update: sphere 2 at three marks; flag 0x36 cleared; `start_at_speed(evaluate(timer, curve, 44))` (the speed curve: ROM content, T1); voices and effects at six marks; three swing windows (`else if`, first wins): a trail and flag 0x36 set; stopped → 0xBB; not stable → 0xDF; water → 0x160 | none | the table's two trailing zero words | none | – | the curve by symbol (O14) | – |

Bugs and quirks: `bskazdie_entrypoint_0` declares the hit origin's
vector `s32[3]`; 4c-2's `hit_origin` returns a `Vec3` and
`yaw_towards_point` reads floats (a declaration artefact; the porter
confirms the loads in the assembly). `func_80800064_bskazspring` tests
`bastick_distance`'s address, not a call: always true (the yaw ideal is
always taken from the stick). `func_80800244_bskazspring` declares the
player `s32` (K&R): the same pointer. C9's `% −2` on the frame counter:
a non-zero test, the same as `% 2` (`frames()`'s type: the remainder's
sign does not matter for the test).

Exceptions: O6: none new (4c-2's `hit_origin` and 4c-6's
`clamber_exit_point` return their vectors). O7: C14's order. O8, O9:
none.

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| +0x15C word 0 | scratch: die's phase; ow none; springy phase; | `die_phase`, `springy_phase`, `shock_held` (C9's "A still held") |
| +0x15C byte 0 | leg spring's and hatch's phase (a signed byte) | byte views `leg_spring_phase` / `set_leg_spring_phase`, `hatch_stage` / `set_hatch_stage` (Q-4dS2-1 (a)'s form) |
| +0x160 word 1 | leg spring's Z queued; hatch's egg; shock's phase; shock jump's word | `leg_spring_dive_queued`, `hatch_egg` (`Option<MarkerId>`, Q-4dS2-2 (a)), `shock_phase`, `shock_jump_sparkless` |
| +0x164 byte 0 | shock's sound source | `shock_source` / `set_shock_source` (`SourceId`) |
| +0x16C float 0 | die's and air wing whack's speed | `die_speed`, `wing_whack_speed` |
| +0x170 float 1 | air wing whack's sphere radius at entry | `wing_whack_radius` |
| timer 0 | die (4c-3 `StepTimers`) | as it is |
| the spark script, the trail record, the speed curve | ROM content | `SoloStateTables::{shock_sparks, wing_trail, wing_whack_speed}` (U1 T3) |

No memory; L1: no `unknown_<offset>` of a 4c block touched (+0x184 is
4c-1's `slot`).

## 4. Types (ids T)

- **T1** U1's `SoloStateTables` gains `shock_sparks` (the particle
  script of C8), `wing_trail` (C16's record), `wing_whack_speed` (C18's
  44-point curve) [fixed, Q-4dS4-3, P1-03: held in `StateTables::solo`, kazooie.md T3].
- **T2 `LegSpringPhase { Leave = 0, WindUp = 1, Flap = 2, Hover = 3 }`**,
  **`HatchStage { Leave = 0, Sit = 1, Hatch = 2, GetUp = 3 }`**,
  **`DiePhase { Thrown = 0, Bounce = 2, Done = 3 }`**,
  **`SpringyPhase { Leave = 0, Crouch = 1, Launch = 2 }`** [preferred]:
  the setters' parameters (closed: every caller passes a literal); the
  stored bytes and words stay raw, read through `from_byte` / `from_word`
  (`None`: no arm).

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F1 | `func_80800000_bskazdie` | `fn dust_ring<W>(world, player)` | ported | C1 | fixed |
| F2 | `bskazdie_entrypoint_0`, `_1`, `_2`, `_3` | `kazooie_die_enter`, `_update`, `_exit`, `kazooie_die_hook` (interrupt: thin `kazooie_death_interrupt` over S1's `answer_death_interrupt`) | ported | C2 | fixed |
| F3 | `func_80800000_bskazspring` | `fn leg_spring_speed<W>(world, player)` | ported | C3 | fixed |
| F4 | `func_80800064_bskazspring` | `fn set_leg_spring_phase<W>(world, player, phase: LegSpringPhase)` | ported | C4 | fixed |
| F5 | `func_80800244`, `func_80800270`, `func_808002A0_bskazspring`, `bskazspring_entrypoint_0` | `kazooie_leg_spring_exit`, `_enter`, `_update`, `kazooie_leg_spring_hook` | ported | C5 | fixed |
| F6 | `func_80800000_bskazhatch` | `fn set_hatch_stage<W>(world, player, stage: HatchStage)` | ported | C6 | fixed |
| F7 | `func_808000A8`, `func_808000D4`, `func_80800220_bskazhatch` | `kazooie_hatch_exit`, `_enter`, `_update` | ported | C7 | fixed |
| F8 | `func_80800108_bskazhatch` | `kazooie_hatch_interrupt` | ported | C7 | fixed |
| F9 | `func_808001E4_bskazhatch` | `fn after_hatch_state<W>(world, player) -> PlayerStateId` | ported | C7 | fixed |
| F10 | `bskazhatch_entrypoint_0` | `kazooie_hatch_hook` | ported (getter) | C7 | fixed |
| F11 | `bskazshock_entrypoint_0` | `shock_sparks<W>(world, player)` (`pub(in states::kazooie)`: U1's jump calls it directly) | ported | C8 | fixed |
| F12 | `bskazshock_entrypoint_1` to `_4` | `kazooie_shock_bounce_enter`, `_update`, `_exit`, `kazooie_shock_bounce_hook` | ported | C9 | fixed |
| F13 | `bskazshock_entrypoint_5` to `_8` | `kazooie_shock_jump_enter`, `_update`, `_exit`, `kazooie_shock_jump_hook` | ported | C10 | fixed |
| F14 | `func_80800000_bskazow`, `func_8080015C_bskazow` | `kazooie_ow_exit` | merged: duplicates; both aliases | C11 | fixed |
| F15 | `func_80800028_bskazow`, `func_80800184_bskazow` | `kazooie_ow_enter`, `kazooie_ow_heavy_enter` over `fn enter_ow<W>(…, heavy: bool)` | ported: two entries over one helper (copies that differ: mode, duration, blend) | C11 | fixed |
| F16 | `func_80800098_bskazow`, `func_808001F0_bskazow` | `kazooie_ow_update` | merged: duplicates; both aliases | C11 | fixed |
| F17 | `bskazow_entrypoint_0`, `_1` | `kazooie_ow_hook`, `kazooie_ow_heavy_hook` (interrupt: thin `kazooie_interrupt_later` over `answer_interrupt_later`) | ported (getters) | C11 | fixed |
| F18 | `func_80800000_bskazshoesspringjump` | `fn set_springy_phase<W>(world, player, phase: SpringyPhase)` | ported | C12 | fixed |
| F19 | `bskazshoesspringjump_entrypoint_0` to `_3` | `kazooie_springy_jump_exit`, `_enter`, `_update`, `kazooie_springy_jump_hook` | ported | C12 | fixed |
| F20 | `bskazshoessuckspline_entrypoint_0` | `claw_clamber_interrupt` (the interrupt hook of six states; U1 names it directly) | ported | C13 | fixed |
| F21 | `func_808000A4`, `func_80800110_bskazshoessuckspline` | `fn enter_wall_walk_state<W>`, `fn leave_wall_walk_state<W>` | ported | C14 | fixed |
| F22 | `bskazshoessuckspline_entrypoint_1`, `_7` | `kazooie_clamber_exit` | merged: duplicates; both aliases | C15 | fixed |
| F23 | `bskazshoessuckspline_entrypoint_2`, `_3`, `_4` | `kazooie_clamber_walk_enter`, `_update`, `kazooie_clamber_walk_hook` | ported | C15 | fixed |
| F24 | `bskazshoessuckspline_entrypoint_5`, `_6`, `_8` | `kazooie_clamber_idle_enter`, `_update`, `kazooie_clamber_idle_hook` | ported | C15 | fixed |
| F25 | `func_80800000_bskazwingwhack` | `fn wing_trail<W>(world, player, wing: &Vec3, angle: f32, roll: f32)` | ported | C16 | fixed |
| F26 | `func_808000DC`, `func_80800148`, `func_80800278_bskazwingwhack`, `bskazwingwhack_entrypoint_0` | `kazooie_air_wing_whack_exit`, `_enter`, `_update`, `kazooie_air_wing_whack_hook` | ported | C17 | fixed |
| F27 | `func_808004A8`, `func_808004DC`, `func_80800580_bskazwingwhack`, `bskazwingwhack_entrypoint_1` | `kazooie_wing_whack_exit`, `_enter`, `_update`, `kazooie_wing_whack_hook` | ported | C18 | fixed |

60 functions: 54 ported, 6 merged into 3 (F14, F16, F22: duplicates);
none split, deferred or dropped. Helpers without an original:
`enter_ow`. U1's `kazooie_state_exit` (F10 there) gains no alias here:
every exit of U2 does more than `leave_kazooie_state`. Thin hooks:
`kazooie_death_interrupt` (S1's `answer_death_interrupt`, the table's
`_basudie_entrypoint_11`), `kazooie_interrupt_later` (`func_80099AA8`);
`kazooie_interrupt` (U1) for the others.

## 6. The cut

One file per module (`states/kazooie/{die, leg_spring, hatch, shock_jump,
ow, springy_step_shoes, claw_clamber_boots, wing_whack}.rs`). The
longest function is the ground wing whack's update (63 lines of C): the
three swing windows are a private `fn swing_window(…, timer) ->
Option<(i32, f32, f32)>` (bone, angle, roll), so the hook stays under 60.

## 7. Idioms

- The byte views as S2's Q-4dS2-1 (a): a getter and a setter by shift
  and mask (byte 0 is the word's high byte, big-endian).
- `frames() % -2 != 0` written as `frames() % 2 != 0` with a comment (the
  test is the same for either sign).
- The swing windows: an `if … else if` chain as the C (first wins).

## 8. Names (ids N)

| Original | Name | |
|---|---|---|
| N1 `bs/kaz/spring` | `states::kazooie::leg_spring` (the mapping's `feathery_flap` renamed: the state is entered by Z and A with ability 0x24, it is the leg spring; the feathery flap is S3's 0x15C) | fixed (Q-4dS4-5, P4-17: the mapping edited at the port) |
| N2 `bs/kaz/shock` | `states::kazooie::shock_jump` (the mapping's `leg_spring` renamed: the bounce on a shock spring pad and the high jump from it) | fixed (Q-4dS4-5, P4-17: the mapping edited at the port) |
| N3 the others | `die`, `hatch`, `ow`, `springy_step_shoes`, `claw_clamber_boots`, `wing_whack` (the mapping's) | fixed |
| N4 states | 0x101 `KAZOOIE_DIE`, 0xC6 `KAZOOIE_LEG_SPRING`, 0xC5 `KAZOOIE_HATCH`, 0xC3 `KAZOOIE_SHOCK_BOUNCE`, 0xC1 `KAZOOIE_SHOCK_JUMP`, 0x100 `KAZOOIE_OW`, 0x13A `KAZOOIE_OW_HEAVY`, 0x186 `KAZOOIE_SPRINGY_STEP_JUMP`, 0x188 `KAZOOIE_CLAMBER_WALK`, 0x187 `KAZOOIE_CLAMBER_IDLE`, 0xC2 `KAZOOIE_WING_WHACK`, 0xC4 `KAZOOIE_AIR_WING_WHACK` | preferred (Q-4dS4-4) |
| N5 4c's flags and traits used here (names proposed to 4c) | flag 0x3D `CLAMBER_ATTACHED`, flag 0x36 `WING_WHACK_HITS`; trait 0x800 `WALL_WALK` | preferred |

## 9. For the specification and the adapter

- Stubs: S1's death methods (`announce_death`, `trigger_death`,
  `set_death_terminal_velocity`, `answer_death_interrupt`), the camera
  (`set_state_camera`, `dynamic_camera_of`, `set_death_camera_height`,
  `force_camera`, `clear_forced_camera`), the knockback functions, the
  shoes' functions, the wall walk's four, `send_message`, `start_track`,
  `state_animation`, the sound source calls, the particle calls,
  `use_ability`, `drone_state`.
- Thresholds: the marks of each animation (±1 ulp); speed 140 (die), 12
  per frame to 0; animation timer 0.5 and 0.87; the swing windows' six
  bounds; `about_to_land` 10, 60, 130; `slower_than(1)`;
  `near_path_start(100)`; the egg's answers 0 and 1.
- Special values: interrupt 0x53 with word 1 empty and set; each of the
  five "reply 1" codes; shoes mode 4 and others into C13 with 0x58 and
  another interrupt; flag 0x3D set / clear; `attach_to_clamber` true /
  false; clamber kind 1 and 2; previous / next state with and without
  trait 0x800 (C14: the table's rows, ROM).
- The egg in word 1: the adapter maps the original's marker pointer to
  the `MarkerId` (and 0 to none).
- Tables T1: by symbol (O14), the oracle's ROM.

## 10. Considered and rejected

- **Keeping the mapping's module names:** they swap two moves; a porter
  would look for the leg spring in the wrong file. Renamed (Q-4dS4-5).
- **One `ow` hook pair with a run-time flag in the scratch:** the two
  enters are separate table entries; two entries over one helper.
- **Keeping `pivot_height`'s call in C9's exit:** 4c-5 plans it as
  `&self -> f32`; a call whose result is dropped has no effect. If 4c-5's
  reading is wrong (a setter), the porter keeps it (§12 not checked).

## 11. Open questions

U2's questions are the group's (in [kazooie.md](kazooie.md) §11):
Q-4dS4-5 (the module names), Q-4dS4-9 (4c-6's wall-walk names: the
state's entry calls `_3`, whose C15 sets the wall's collision mode 0xA,
and the exit `_2`, collision mode 1; 4c-6 F17 names `_2`
`enter_wall_walk` and `_3` `leave_wall_walk`: swapped), Q-4dS4-4 (the
names in N4, N5). Answered 2026-11-18: P4-17 (the mapping is edited to
`leg_spring` and `shock_jump`), P2-99 (4c-6 swaps the names: `_3` is
`enter_wall_walk`, `_2` is `leave_wall_walk`; F21 and the claw clamber's
enter and exit call them so), P1-04 (the names (P) into 4c-3's block).

Demands (each also in kazooie.md §11): on 4c-6 (`AbilitiesWorld`):
`spring_puff_small`, `spring_puff_large`, `clamber_exit_point`,
`enter_wall_walk`, `leave_wall_walk`, `update_wall_walk`,
`attach_to_clamber`; on 4c-4: `knocked_into_air`, `end_knockback`,
`start_knockback`, `play_knockback_animation_with`, `knockback_done`,
`reset_terminal_velocity` (exist); `near_path_start`, `at_end`,
`side_flag` (4c-4 F18's (P) names); on 4c-2: `reset_fall_height`
(`VitalsWorld`, (P)); on 4c-5: `puff_low`, `puff_cycle`,
`play_random_cry`, `play_death_cry_full`, `play_voice_random`,
`play_effect` (its names); on 4b-3 / L1: as named (no new method); on
S1: none new.

## 12. Checks

- [x] All 60 functions read in full; each in one §5 row (F1 to F27).
- [x] Callee names from their owners' plans ([CALLEES.md](CALLEES.md));
      R-up methods listed in §11.
- [x] Duplicates merged with all aliases (F14, F16, F22).
- [x] No stop point, no wrap, no random draw of the unit's own.
- [x] No quoted C, no values of initialised data, no ROM bytes.
- [x] Declarations compile (`workers/p4d/s4/src/kazooie_moves.rs`).
- [ ] Not checked: the assembly of `bskazdie_entrypoint_0`'s hit-origin
      loads (float or integer); whether `func_80092BF4` writes anything.
