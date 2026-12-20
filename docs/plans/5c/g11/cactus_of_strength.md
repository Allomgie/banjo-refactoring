# Plan: `subsystems::minigame::cactus_of_strength` (from `ch/cactusofstrength.c`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5c-11; the group's §0 is in `jiggywiggy_challenge.md`.

## 1. Summary

A strength tester with three kinds: the **pad** (0x139) the player hits,
the **puck** (0x13B) that rises up the cactus, and the **bell** (0x13A)
on top. Each kind of hit (a peck, the bill drill, anything else) lifts
the puck by a quarter or a half of the height once; the first hit starts
a 20-second timer. When all three kinds of hit are used the puck reaches
the top: the bell sways, explodes and gives jiggy 0x1E. When the timer
runs out first, the puck falls back and lands with dust and a thud.

## 2. Contract (ids C)

Pad: `kind_value` (`unk6C_0`) a frame countdown. Puck: local words
+0x24 the velocity, +0x28 the floor, +0x2C the top; the hit bits in the
word at +0x50 (T26: `word_of` on `target_pitch`'s slot); `timer` +0x58;
`partner` +0x3C the bell. Bell: local +0x18 its home (the position
before the raise); data block 1 (0x1C bytes) the sway wave (`mlwave`);
`timer` +0x58; `partner` the puck.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | entries 0, 1, 2 | – | descriptors `D_80800D00` (pad: update C2, first C3, message C5), `D_80800D48` (puck: C6, C7, C8), `D_80800D90` (bell: C14, C15, C16) | – | – | registry rows | – |
| C2 | `80800024` pad update | state, `kind_value` | PRESSED: animation done → `kind_value` ≠ 0 → − 1; else RISING, `kind_value` := `frames_for(0.5)` (`func_800D9058`, the owner's conversion); RISING: done → IDLE, `play_list(0)` (`_gcaudiolist_entrypoint_0`), `set_actor_active(false)` | `kind_value` is a bit field (its width: the owner's view) | – | – | – |
| C3 | `80800108` | – | nothing | – | – | – | – |
| C4 | `80800110` pad hit | state | IDLE only: strength by the main player's move (`current_move`, `func_8008FCC8`): 1 → PECK, 0xB → BILL_DRILL, else OTHER; `set_state(PRESSED)` (the C passes the strength as an extra argument the callee does not declare: dropped, Q-5c11-16, P2-10); `play_list(0)`; active; `kind_value` := 8; `send_to_all(0x13B, LAUNCH, strength)` | the C's `strength != −1` test is always true (O10, dropped) | – | – | – |
| C5 | `808001C4` pad message | – | `SHOT` → C4, 1; others 0 | – | – | – | – |
| C6 | `80800200` puck update | state, locals | `deflect_player(position + (135, −55), 60, 75, 2)` (`_sudeflect_entrypoint_0`, the offset by `offset_by_yaw`); C13; IDLE: C9. RISING: C12(+20); `timer` > 0 → `count_down(timer)` (result unused); else y += velocity; y ≥ top → y := top, C10, `unk64_16` := false, state AT_TOP; else velocity −= 5, ≤ 0 → IDLE. FALLING: C12(−20); y += velocity; velocity −= (velocity > 0 ? 10 : 5), clamp −50; y ≤ floor → y := floor, C11 | – | states 1..4 | – | – |
| C7 | `808003EC` puck first update | locals | hit bits := 0; floor := y; top := 1200; jiggy 0x1E collected (`is_spawned((0x1E, 1))`, `func_800D0A9C`, P1-24's name; the C's extra argument dropped, P2-10) → `mark_for_deletion` | int without a return | – | – | – |
| C8 | `80800440` puck message | – | `messages::LAUNCH` (module constant, P1-01) → C9b(argument), 1; `SHOT_END` (P1-03): argument 2 → `mark_for_deletion`; `freeze_player(main, false)`; 3; `ACTIVATED` (P1-03) → `find_nearest(position, 0x13A)` → partner := its marker; 1; others 0 | – | – | – | – |
| C9b | `808004F8(strength)` launch | locals, flags | old := bits; range := top − floor; old = 0 or `timer_running(0)`: the strength's bit not yet set: PECK, BILL_DRILL → bits \|= it, height := range × 0.25; OTHER → height := range × 0.5000100136; old = 0 → `start_timer(0, 20.0, 20)`, `enable_timer(0, true)`, `kit_mode(1)`; state RISING; velocity := sqrt(10 × height); bits ≠ 7 → `set_music(0xE, −1)` (`func_800FC618`), `timer` := 0.2, `pod_camera_shake(marker, 0, 0xAA, 0x800)` (`_capod_entrypoint_13`), `freeze_player(main, true)`; all 7 → `set_music(0x10, −1)`, `pod_camera_shake(marker, 0, 2, 0x800)`, freeze | the start time passed as the bit pattern of 20.0 (the C's prototype mismatch; the value 20.0); a strength outside 1, 2, 4 gives height 0 (outside the domain: the pad sends those) | strengths 1, 2, 4 | – | the int result (none) |
| C9 | `808006BC` | state | bits ≠ 0 and `timer_expired(0)` → running → `enable_timer(0, false)`; state FALLING | – | – | – | – |
| C10 | `80800718` ring the bell | the bell | bell := partner's actor; state RINGING; active; its `timer` := 2.5; `wave_start(block 1 (0x1C bytes, allocated), 100.0, 80.0)` | the C passes the two floats as integer bit patterns (K&R); the port passes the `f32` values 100.0 and 80.0 (P2-10) | – | – | – |
| C11 | `80800780` land | state | dust (`spawn_dust(position, 1, 0.5, 0.0, 125, 250, 0)`); `play_sound_at(0x417, 1.0, 0x7D00, position, 1250, 2500)`; state IDLE; bits := 0; `kit_mode(1)` | – | – | – | – |
| C12 | `80800824(y offset)` sparks | – | emitter of 2; per spark: **random** angle `random_f32_in(0, 270)`, a point 20 out at that angle + origin; emit from it to origin + (0, y offset, 0) with the ROM settings | **random**: two draws a frame (one per spark) | – | random stub | – |
| C13 | `8080094C` loop sound | sound handle | RISING or FALLING: no handle → `start_loop(position, 1, ROM sound)`; a handle → pitch := `remap(max(5, min(abs(velocity), 20)), 5, 20, 1.1, 1.4)`, position, pitch, keep; other states → `stop_loop` | the handle is `unk5F` | – | – | – |
| C14 | `80800A44` bell update | blocks | RINGING: `wave_step`; roll := `wave_value(−20, 20)`; the wave passed 0.75 or 0.25 → quick sound (ROM); `count_down(timer)` → point := home + `offset_by_yaw(yaw, −60)`, y − 40; `explode(actor, point, 3)` | – | – | – | – |
| C15 | `80800B24` bell first update | locals | jiggy 0x1E collected (`is_spawned`, as C7) → `mark_for_deletion`; else home := position; y += 225 | int without a return | – | – | – |
| C16 | `80800B90` bell message | – | `EXPLODED` (4d L5's global: the report of the exploder C14 starts; P1-03, round 2's D2) → C17, `mark_for_deletion`, 1; `ACTIVATED` (P1-03) → `find_nearest(position, 0x13B)` → partner; 1; others 0 | – | – | – | – |
| C17 | `80800C18` prize | the puck | puck := partner's actor; burst at the position with the scale (+0x38) and the ROM settings; quick sound (ROM); `spawn_collectible(0x1E, 1, none, 1, 0)`; the puck's bits := 0; `timer_running(0)` → `enable_timer(0, false)` | – | – | – | – |

No stop points in reach (C2's conversion is the owner's). Exceptions to
O6/O7: none.

## 3. State (ids T)

- **T1 `CactusOfStrengthData`** (`Content::minigames.cactus_of_strength`,
  ROM): the spark and burst settings, the loop and quick sounds. No
  variables.

## 4. Types (ids T)

T2 `Strength(u32)` (PECK 1, BILL_DRILL 2, OTHER 4, ALL 7; O7: bits),
T3 `PuckLocal` (velocity, floor, top), T4 `BellLocal` (home); states
(`PAD_IDLE` 1, `PAD_PRESSED` 2, `PAD_RISING` 3; `PUCK_IDLE` 1,
`PUCK_RISING` 2, `PUCK_FALLING` 3, `PUCK_AT_TOP` 4; `BELL_IDLE` 1,
`BELL_RINGING` 2).

## 5. Functions (ids F)

| Id | Original | Rust item | fixed / pref |
|---|---|---|---|
| – | entries 0..2 | `pad_entry`/`pad_info`, `puck_entry`/`puck_info`, `bell_entry`/`bell_info` | fixed |
| F1..F4 | `80800024`, `80800108`, `80800110`, `808001C4` | `pad_update`, `pad_first_update`, `pad_hit`, `pad_message` | hooks fixed |
| F5..F13 | `80800200`, `808003EC`, `80800440`, `808004F8`, `808006BC`, `80800718`, `80800780`, `80800824`, `8080094C` | `puck_update`, `puck_first_update`, `puck_message`, `launch`, `check_time_out`, `ring_bell`, `land`, `emit_sparks`, `loop_sound` | hooks fixed |
| F14..F17 | `80800A44`, `80800B24`, `80800B90`, `80800C18` | `bell_update`, `bell_first_update`, `bell_message`, `give_prize` | hooks fixed |

Bundle `CactusWorld: GroupWorld`.

## 6. The cut

One file `cactus_of_strength.rs`; all functions short.

## 7. Idioms

- **I1.** C9b's guard is `old == 0 || timer_running(0)` (the C's comma
  expression evaluates only the call).
- **I2.** C6's `count_down` in RISING: the result is not used (the C's
  empty block).
- **I3.** The hit bits live in a float slot of the actor (T26):
  `word_of`/`float_of_word` around each use.

## 8. Names (ids N)

N1 kinds 0x139, 0x13A, 0x13B; jiggy `CollectibleRef(0x1E, 1)`; timer
slot 0, 20 s; music 0xE, 0x10; the moves 1, 0xB; the landing sound
0x417; the top 1200; the bell's raise 225.

## 9. For the specification and the adapter

- `PuckLocal`, the bits word, `BellLocal` as `[[state]]`.
- C9b: each strength with each old bit set; old 0 with the timer
  stopped; all three bits.
- C6: velocity crossing 0; the top; C12's draws.
- C13: velocities 0, 5, 20, 30 (the clamp).

## 10. Considered and rejected

- One kind with three roles: three descriptors (§4.14).
- The per-receiver names `REMOVE` (0x0B), `RING` (0x90), `FIND_PARTNER`
  (0x95) (Q-5c11-4): P1-03 gives them the globals `SHOT_END`,
  `EXPLODED`, `ACTIVATED` (0x90's only sender is the exploder: round 2's
  D2).

## 11. Open questions

- **Q-5c11-16 (K&R calls; against 4a).** C4 calls `set_state(actor, 2,
  strength)` with an extra argument, C7 `is_collected(0x1E, 1, actor)`
  with one, and C10 passes `wave_start` two floats as integer bit
  patterns. Recommended: the port passes what the callees declare (the
  extra arguments dropped, the floats as `f32` 100.0 and 80.0); [D] the
  porter confirms the callees' registers in the compiled original.
  **Answered (2026-12-12, P2-10):** as planned, [D]: the extra
  arguments of `set_state` and `is_spawned` (was `is_collected`, P1-24)
  are dropped, the bit patterns become the `f32` values 100.0 and 80.0;
  the porter reads the assembly in `oracle_build/us`.

## 12. Checks

- [x] every function has a row and an F id (20)
- [x] stop points: none in reach
- [x] random draws named in order (C12)
- [x] raw values named (bit patterns, the bits in a float slot)
- [x] no values of initialised data, no quoted C
- [x] declarations in the scratch crate; `cargo check` clean
