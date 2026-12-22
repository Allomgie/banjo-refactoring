# Plan: `actors::bosses::old_king_coal` (from `ch/boiler/boss.c`; Old King Coal and his pieces; decomp revision dd255b2)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-7 (2026-12-22):** headings, §2 names and the wave-4 items aligned to main (beda6cd); the changes, the items still missing on main and the open points are in `claude-workspace/wave5/coord/plancheck/PC_5b-7.md`. Rule 19a: callees whose port item fits `ActorWorld` are called directly; the others are methods of the unit's narrow services trait with the port item's name and signature (no stand-in traits, no `workers/p5` crate).

Read with `weldar.md` §0.

## 1. Summary

Old King Coal (0x118) in Chuffy's boiler. **Intro:** defeated (0x86)
outside a cutscene → the intro text off and gone. Otherwise health 50,
his three **pieces** present (marker +0x28 bits 13..11), the path and
the expression started, the two arena points read from the markers
0x3DA (by variant 50, 51). In a cutscene he only plays state 17. With
the retry flag (0x179) the main player is placed at the second point
and the talk starts at once (S 4); else the player walks in from the
first point to the second, and when the player notices him (S 2) he
drops in with dust and stomps (S 3), unlocks the player and talks. The
talk's end **starts the fight** (S 5): he walks his path, a 150-second
**countdown** runs; when his attack time runs out he **stokes the
furnace** (S 10: five seconds of fire, or for good once the countdown
has expired). Hits (`STRUCK`) stagger him (S 6) while his head piece is
on; below health 41, 31 and 16 he **throws a piece** (S 7, 8, 9: left
arm 0x223, right arm 0x224, head 0x225), each with its pod shot and
line, and walks faster. `SHOT` **beats** him (S 11: pushes the players
out, shakes, the dying loop); the line's end drops the jiggy, explodes
the model and hides him (S 12); the exploder's `EXPLODED` sets the
defeated flag and the pod shot 8, whose end opens the arena door (0x46D)
or, in the replay, returns to the menu. The pieces are kinds of this TU
that clear their bit in his marker once and fade out.

## 2. Contract (ids C…)

The block accessor (`func_80100094(actor, 0)`) is not repeated; "pod
shot (a, b)" is C49, "say (t, f)" C38, S n is C13.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chboilerboss_entrypoint_0`, `chboilerboss_entrypoint_1`, `chboilerboss_entrypoint_2`, `chboilerboss_entrypoint_3` | – | – | – | the four descriptors (§6.1) |
| C5 | `func_80800030`; first update | block, local words 4, 5, health +0x5E, pieces bits 13..11, `stage`, `restore_music`, +0x66 | flag 0x670 cleared; defeated (0x86) outside a cutscene → intro text off (`_chintrotext_2`), delete; health and last health 50; home yaw; the three piece bits set; path speed (ROM, lost 0), path start; handlers off (`func_80109FE8` 0); expression start (block 1, 0x42); cube search 0x3DA (two) → the points in variant order; a cutscene → `start_animation(17)`, return; retry (0x179): stage 1, +0x66 := 1, `restore_music`, `force_state(main, 1)`, `place` at the second point, the drone walk start, say (0xF9E, 0x10F), S 4, music 1, C48 (2, 1); else stage 0, `force_state`, `place` at the first point, the drone walk start and its mode 1, its arrival hook `forward_player_notice` with his marker, the walk to the second point (300), the intro text, say (0xFA8, 0x40), pod shot (0x13, 0x20) | – | each branch; [D] the variant search reads past the two found when no variant matches (§9) |
| C6 | `func_80800304`; on remove | – | the expression's end (block 1) | – | – |
| C7 | `func_80800324`; the per-frame update (second slot) | the six bone points, attack timer | expression update (block 1); the bone points 4..9 into the block; C15, C20, C35, C39; by S (§6.2); C45 | – | each S, the stoke with the countdown expired or not |
| C8 | `func_808008B0`; message hook | `noticed`, `restore_music`, `countdown` | §6.3 | – | each message; default 0 |
| C9 | `func_80800B94`; C8 (`PRE_DRAW`) | pieces bits | the standard pre-draw (`func_801015D0`); C14; mesh groups 3..11 shown by the three bits; the head piece on → the morph applied (`_dbmorph_4`) when the model's skeleton is live (`func_800AE0E8`); the env colour from actor +0x98..+0x9A, alpha 255 | – | the eight bit patterns |
| C10 | `func_80800D50`; C8 (`STRUCK`) | `immune_timer` | C27; S outside 5..10 → return; 4b `querier(0)` = 7 → `immune_timer` 1.5, `set_ignored_hit_sources(0x40)`; S 5: the head piece on → S 6, else a random one of two sounds at the body point | – | each |
| C11 | `func_80800E64`; C12, C15 | – | the HUD counter 0xC7 := health | – | – |
| C12 | `func_80800E90`; C8 (`SHOT`) | health, `countdown` | C27 [D]; the countdown running → hidden; `countdown` 0; say (0xF98, 2); pod shot (0x1F, 0x430); S 11; not collidable; health 0; C11; C36 (cool) | – | [D] C27 called without arguments: actor and message argument pass in their registers |
| C13 | `func_80800F34`; many | `wants_follow_camera` | `start_animation`; C44; by S: 7, 8, 9 → pod shot (2 / 4 / 6, 0x30), say (0xF99 / A / B, 0x40), handlers off; 5 → C31, wants 1; 6, 10 → wants 1; 2 → rumble (1.6, 0.25, 2.0), music 1, pod shot (0, 0x20), intro text 0x18B9, stage 1; 12 → `visible` off; then wants := as set; C42 | – | each; [D] the rumble's floats passed as bit patterns |
| C14 | `func_808010F4`; C9 | morph weights | only with the head piece on and `visible`: the model's morph; by S: 2, 7..9 ramp over the first 0.15 of the animation, 6 a triangle over it, others down by 0.2 to 0; both weights; `_dbmorph_3` | – | each S; the 0.15 / 0.5 edges |
| C15 | `func_808012C8`; C7 | last health | S < 11: S ≥ 5 → C11; not S 7..9: health below the last → the last := health; left on and < 41 → S 7, else right on and < 31 → S 8, else head on and < 16 → S 9 | – | the thresholds at and beside |
| C16 | `func_808013C4`; C7 (S 5) | `taunted` | `countdown` not expired, attack timer 0, no dialog (4b `func_800C0638`) → S 10; the first time say (0xF9C, 0), `taunted` + 1 | – | each |
| C17 | `func_80801464`; C7, C20 | – | → the left socket point, 15 across (yaw + 90), the distance along the yaw, 10 down | – | O13: returned |
| C18 | `func_808014F4`; C7, C20 | – | → as C17 from the right socket (yaw − 90) | – | O13 |
| C19 | `func_80801584`; C8 (`AFTER_LOOP`) | – | the piece spawned at him (`func_801084B0`; unchecked by the C: `None` panics, P1-11, §9), its partner := his marker, its animation restarted, its scale := his; the path speed by the pieces lost (ROM table of three) | – | [D] the C reads the table through the first float's symbol |
| C20 | `func_80801628`; C7 | – | S < 11: head on and left off → smoke at the left socket 75 (S 5: chance 0.5, else 0.15) C22; the same right; head off and S ≠ 9 → chance 0.4 fire at the head socket 75 ahead C23 | – | the chance draws through `rng_mut` |
| C21 | `func_808017F0`; C7 (S 2) | – | progress < 0.7 and chance 0.4 → dust 30 up (C25); at 0.0 the dust column 250 down (C24, 0); at 0.45 and 0.65 the feet's columns 100 down (1); at 0.85 C26 at the right foot 25 up | – | each mark |
| C22 | `func_808019C8`; C20 | – | one particle of the smoke description | – | [D] the point typed as an integer |
| C23 | `func_80801A08`; C20 | – | an emitter (`func_800B53A4`), two descriptions at the point | – | – |
| C24 | `func_80801A74`; C21 | – | the line emitter from start to end, then the variant's description; its option 16 | – | both variants |
| C25 | `func_80801B00`; C21 | – | four dust particles at his scale | – | – |
| C26 | `func_80801B44`; C21 | – | eight particles at his scale | – | [D] `int` without `return` (O6) |
| C27 | `func_80801B88`; C10, C12 | – | the attacker's position (`func_800EC398`); the angles from it to him; 40 along them from it; sparks 6 at 0.7, 3 at 1.0 | – | [D] the length passed as a bit pattern |
| C28 | `func_80801C24`; C7 (S 2) | – | the body sound at 0.1; else a foot sound at 0.65 or 0.88 → camera shake (10, 0.9) and rumble (1.0, 0.3) | – | each |
| C29 | `func_80801CE8`; C7 (S 5, 6) | – | a foot sound at 0 or 0.5 → shake (15, 0.6), rumble (0.5, 0.2) | – | – |
| C30 | `func_80801D80`; C8 (`DIALOG_ENDED`) | – | 0xF97, 0xF9E → C40; 0xF99..0xF9B → handlers on, C47, C42; 0xF98 → `DeferredCalls::push(spawn_bouncing, 5, position + 200 up, yaw)`, the exploder (model 0x795, option 3), music 0, S 12; 0xCEB → the answer > 0 → the replay's `_gcfrontend_11`, else `_10` | – | each text; [D] the floats passed as words |
| C31 | `func_80801EB4`; C13 | – | the animation's duration × (the ROM walk constant ÷ the path speed) | – | – |
| C32 | `func_80801F10`; pieces' first update | – | defeated → delete | – | [D] `s32` without `return` (O6) |
| C33 | `func_80801F44`; pieces' update | `kind_latch`, his pieces bits, his lost mask | once: by the kind, his marker's bit cleared and its lost bit (1, 2, 4) set; `kind_latch` on; the animation done → `kit::fade` 3; C34 | – | each kind; the partner's actor taken as present (§9) |
| C34 | `func_80802098`; C33 | – | the piece's quick sound by kind (arms one, head the other) | – | – |
| C35 | `func_80802114`; C7 | `immune_timer`, attack timer, `countdown` | `immune_timer` expired → `heed_hit_sources(0x40)`; the attack timer counted down; by `countdown`: 0 → a running countdown hidden; 1 → `start_timer(0, 150, 150)`, shown, 2; 2 → expired → 3, the alarm sound, S 10, say (0xF9D, 0) | – | each phase |
| C36 | `func_8080221C`; C7, C8, C12 | partner | no furnace yet → `kit::find` 0 (0x321) into the partner, none → return; heat (the duration) or cool; the furnace's block point := his position | – | found or not; [D] the duration passed as a word (`volatile`) |
| C37 | `func_808022BC`; C8 (`EXPLODED`) | – | the sender's exploder (`_chexploder_12`, 0x4B); pod shot (8, 0x30, the sender); the sound; the burst at him; outside the replay the jiggy (0xB) at him (`func_800D1000`); flag 0x86 set, 0x670 cleared | – | replay both ways |
| C38 | `func_8080238C`; many | – | `kit::talk::start_dialog` (`_subaddiedialog_entrypoint_11`; his marker, the text, the flags with 0x104, his position, 0x42) | – | – |
| C39 | `func_808023C8`; C7 | – | stage 0 and `noticed` → S 2 | – | returns 0; no caller reads it (O6) |
| C40 | `func_80802414`; C30 | `countdown`, attack timer, stage | C47; `reset_main_camera`; S 5; handlers on; `countdown` 1; the attack timer half the first pair's low value; stage 2; flag 0x179 set; the replay entry 0x24 (`_gcfrontend_9`); collidable; music 3 | – | – |
| C41 | `func_808024B8`; C5, C13 | – | music 1 | – | – |
| C42 | `func_808024DC`; C13, C30, C8 | `wants_follow_camera` | not followed, wanted and no pod → C43, wants 0 | – | – |
| C43 | `func_80802538`; C42 | `follow_camera` | not followed → `force_camera(main, 20)`, followed; C45 | – | [D] `int` without `return` (O6) |
| C44 | `func_80802594`; C13 | `follow_camera` | followed → `clear_forced_camera(main)`, cleared | – | – |
| C45 | `func_808025DC`; C7, C43 | `follow_camera` | followed: the player camera's mode (`_plcamera_10`) not 20 → cleared, return; the point 400 above him to the player camera (`_plcamera_9`) and as the sway reference of the main player's dynamic camera | – | both |
| C46 | `func_80802690`; C8 (`DIALOG_FRAME_SHOT`) | – | the dialog camera takes the text → C48 (2, 1) unless in dialog mode, 2; else 1 | – | O13 |
| C47 | `func_808026F0`; many | `pod` | a pod mode → the pod left (`_capod_3`), none | – | – |
| C48 | `func_80802730`; C5, C46 | `pod` | none → the pod entered (marker, 20, 0); none or shots → dialog sub-camera, dialog mode, the dialog camera's view (ROM, his scale), position, rotation, shot 1; all → the dialog shot (a, b) | – | the three modes (fall-through) |
| C49 | `func_808027E4`; many | `pod` | no target → his marker; none → the pod entered (marker, 20, b); none or dialog → shots mode; all → the shot at the target (`_capod_6`) | – | the three modes (fall-through) |

Exceptions: O6 at C26, C32, C39, C43. No O7 exception. (C2–C4 are not
used: the four descriptors share C1.)

## 3. State

| Original | Class | Becomes |
|---|---|---|
| block 0 (0x80) | game state | `OldKingCoal` (T1) |
| block 1 | game state | the expression's block (4a, R-view) |
| local words 4, 5 | game state | `OldKingCoalLocal { home_yaw, last_health }` (R-local; words 0..3 untouched) |
| actor +0x5E | game state | health: a private view over 4a's neutral accessor by position (P1-17; Q-5b7-2) |
| marker +0x28 bits 13..11, +0x18 bits 4..1 | game state | `PieceMask` views over the neutral accessors `MarkerPacked::marker_bit_13`, `marker_bit_12` (main), `marker_bit_11` / `set_marker_bit_11` (missing, PC_5b-7 M3) and D-W5-72's `Marker::hit_test_parts` / `set_hit_test_parts` over bits 4..1 of the halfword at +0x1A (`Marker::actor_slot`; missing, added by 5b-4's `lamps` or this unit, whichever comes first; PC_5b-7 M4), read through the private view `lost_pieces` (D-W5-74, PC-5b7-3) |
| `D_80802AA0` .. `D_80802F60` | initialised data | `OldKingCoalData`: the descriptors, the animation table, the dialog view, the particle and sound descriptions, the path speeds (three), the walk constant, the attack-time pairs (four) |

## 4. Types

Files: `crates/bt-game-content/src/actors/bosses/old_king_coal.rs` (or
`old_king_coal/mod.rs`) and `old_king_coal/pieces.rs` (the planner's
scratch declarations under `workers/p5` no longer exist).

- **T1 `OldKingCoal`** (`KindState`, 0x80): `left_socket`,
  `right_socket`, `head_socket`, `left_foot`, `right_foot`, `body`
  (`Vec3`, the bones 4, 5, 6, 9, 8, 7 in block order), `attack_timer:
  f32`, `morph: [f32; 2]`, `taunted: u8`, `countdown: Countdown`,
  `restore_music: bool`, `follow_camera: bool`, `wants_follow_camera:
  bool`, `pod: PodMode`, two bytes not used, `immune_timer: f32`,
  `stage: FightStage`, `noticed: i16`, `retry_mark: i16` (Q-5b7-12),
  `walk_start`, `walk_end` (`Vec3`).
- **T2 `OldKingCoalLocal`**: `home_yaw: f32`, `last_health: i32`.
- **T3 `Countdown(u8)`**: `OFF` 0, `START` 1, `RUNNING` 2, `EXPIRED` 3.
- **T4 `PodMode(u8)`**: `NONE` 0, `SHOTS` 1, `DIALOG` 2.
- **T5 `FightStage(i32)`**: `INTRO` 0, `TALK` 1, `FIGHT` 2.
- **T6 `Piece`**: `LEFT_ARM` (0x223, bit 13, lost 1), `RIGHT_ARM`
  (0x224, bit 12, lost 2), `HEAD` (0x225, bit 11, lost 4); `PieceMask`
  over marker +0x28 bits 13..11 (`has(piece)`, `remove(piece)`) and the
  lost view `lost_pieces` over +0x18 bits 4..1 (the word's; in the
  halfword at +0x1A: `Marker::hit_test_parts`, see §3; D-W5-74).
- **T7 `OldKingCoalData`**, **T8 `OldKingCoalContent`** (`Bosses`).
- `state::{IDLE 1, DROP 2, LANDED 3, TALK 4, WALK 5, FLINCH 6,
  THROW_LEFT 7, THROW_RIGHT 8, THROW_HEAD 9, STOKE 10, BEATEN 11, GONE
  12, AFTER 13, CUTSCENE 17}`.
- Constants (p): the ids 0x118, 0x321, 0x46D, 0x3DA, the pieces; the
  flags 0x86, 0x179, 0x670; the texts 0xF97..0xF9E, 0xFA8, 0xCEB,
  0x18B9; the shots; `HEALTH` 50, the thresholds 41, 31, 16;
  `STOKE_TIME` 5 s and `STOKE_FOREVER` (the code's large duration);
  `COUNTDOWN` 150; the HUD item 0xC7; the hit source 0x40.

## 5. Functions (ids F…)

`<W>` is `OldKingCoalWorld`. Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chboilerboss_entrypoint_0` | `old_king_coal_info` | ported | C1 |
| F2 | `chboilerboss_entrypoint_1` | `pieces::left_arm_info` | ported | C1 |
| F3 | `chboilerboss_entrypoint_2` | `pieces::right_arm_info` | ported | C1 |
| F4 | `chboilerboss_entrypoint_3` | `pieces::head_info` | ported | C1 |
| F5 | `func_80800030` | `first_update` | ported | C5 |
| F6 | `func_80800304` | `on_remove` | ported | C6 |
| F7 | `func_80800324` | `update` + `throw_states` (p) | split | C7 |
| F8 | `func_808008B0` | `on_message` + `shot_ended -> i32` (p) | split | C8 |
| F9 | `func_80800B94` | `pre_draw(world, actor, argument)` | ported | C9 |
| F10 | `func_80800D50` | `struck(world, actor, attacker)` | ported | C10 |
| F11 | `func_80800E64` | `show_health` | ported | C11 |
| F12 | `func_80800E90` | `beaten(world, actor, attacker)` | ported | C12 |
| F13 | `func_80800F34` | `set_state` | ported | C13 |
| F14 | `func_808010F4` | `update_morph` | ported | C14 |
| F15 | `func_808012C8` | `check_health` | ported | C15 |
| F16 | `func_808013C4` | `check_attack_time` | ported | C16 |
| F17 | `func_80801464` | `left_socket_point(world, actor, distance) -> Vec3` | ported | C17 |
| F18 | `func_808014F4` | `right_socket_point(…) -> Vec3` | ported | C18 |
| F19 | `func_80801584` | `spawn_piece(world, actor, piece)` | ported | C19 |
| F20 | `func_80801628` | `socket_smoke` | ported | C20 |
| F21 | `func_808017F0` | `landing_effects` | ported | C21 |
| F22 | `func_808019C8` | `smoke_puff(world, point)` | ported | C22 |
| F23 | `func_80801A08` | `head_fire(world, point)` | ported | C23 |
| F24 | `func_80801A74` | `dust_column(world, actor, start, end, wide: bool)` | ported | C24 |
| F25 | `func_80801B00` | `dust(world, actor, point)` | ported | C25 |
| F26 | `func_80801B44` | `stomp_dust(world, actor, point)` | ported (O6) | C26 |
| F27 | `func_80801B88` | `sparks(world, actor, attacker)` | ported | C27 |
| F28 | `func_80801C24` | `landing_sounds` | ported | C28 |
| F29 | `func_80801CE8` | `footsteps` | ported | C29 |
| F30 | `func_80801D80` | `dialog_ended(world, actor, text, answer)` | ported | C30 |
| F31 | `func_80801EB4` | `match_walk_speed` | ported | C31 |
| F32 | `func_80801F10` | `pieces::first_update` | ported (O6) | C32 |
| F33 | `func_80801F44` | `pieces::update` | ported | C33 |
| F34 | `func_80802098` | `pieces::sound` | ported | C34 |
| F35 | `func_80802114` | `update_timers` | ported | C35 |
| F36 | `func_8080221C` | `tend_furnace(world, actor, stoke: Option<f32>)` | ported | C36 |
| F37 | `func_808022BC` | `exploded` | ported | C37 |
| F38 | `func_8080238C` | `say(world, actor, text, flags)` | ported | C38 |
| F39 | `func_808023C8` | `check_start` | ported (O6) | C39 |
| F40 | `func_80802414` | `start_fight` | ported | C40 |
| F41 | `func_808024B8` | `start_music` | ported | C41 |
| F42 | `func_808024DC` | `follow_camera_if_wanted` | ported | C42 |
| F43 | `func_80802538` | `follow_camera_on` | ported (O6) | C43 |
| F44 | `func_80802594` | `follow_camera_off` | ported | C44 |
| F45 | `func_808025DC` | `update_follow_camera` | ported | C45 |
| F46 | `func_80802690` | `dialog_shot(world, actor, text, argument) -> i32` | ported | C46 |
| F47 | `func_808026F0` | `leave_pod` | ported | C47 |
| F48 | `func_80802730` | `dialog_pod(world, actor, shot, mode)` | ported | C48 |
| F49 | `func_808027E4` | `pod_shot(world, actor, shot, flags, target: Option<MarkerId>)` | ported | C49 |

49 originals: 47 ported, 2 split, four of them under an O6 exception.
`tend_furnace` takes `None` for "cool" and the duration for "heat"
(the C's flag and word, O5).

## 6. The cut

### 6.1 The descriptors

| Kind | update | alt. | draw | remove | handlers | first update | spawn | message | blocks |
|---|---|---|---|---|---|---|---|---|---|
| Old King Coal 0x118 | `do_nothing` | F7 | `draw_with_message_setup` | F6 | `HandlersRef::DAMAGEABLE` | F5 | std | F8 | `OldKingCoal`, the expression |
| left arm 0x223, right arm 0x224, head 0x225 | F33 | `follow_path` | `set_standard_draw` | – | – | F32 | std | – | – |

Old King Coal's per-frame function sits in the second slot (as the
falling fuse's, `weldar_parts.md`); the plan keeps the slots as the
descriptor has them.

### 6.2 The update's states (F7, `throw_states`)

| S | Action |
|---|---|
| 1, 13, 4, 12, 17 | nothing |
| 2 | C21; done → S 3; C28 |
| 3 | done → `set_control_lock(main, none)`, say (0xF97, 0x10E), S 4 |
| 5 | `follow_path`; C16; C29 |
| 6 | `follow_path`; C29; at 0.2 one of two sounds at the body; done → S 5 |
| 10 | done → S 5; at 0.8 the furnace heated (`STOKE_FOREVER` with flag 0x670 set once the countdown expired, else `STOKE_TIME`), the attack timer := a random draw in the pair for the pieces lost; the stoke sound at 0.2 |
| 7, 8 (`throw_states`) | the expression's step (block 1); at 0.5 the socket point 40 (C17 / C18), eight particles to the head socket, the throw sound, the piece queued (`func_80108B04`, its id); done → S 5; the sound at 0.2 |
| 9 (`throw_states`) | as 7 with the head socket to 120 below it, 16 particles of the other description, at 0.3; the sound at 0.0 |
| 11 | `push_out_of_cylinder(main, position, 340, 0, 300)`; `kit::util` 7 (8); the dying loop sound |

### 6.3 The message hook (F8)

| Message | Action | Reply |
|---|---|---|
| `STRUCK` | F10 | 1 |
| `SHOT` | F12 | 1 |
| `DIALOG_ENDED` | F30 with the halfwords | 1 |
| `AFTER_LOOP` | F19 (the argument is the piece's id) | 1 |
| `EXPLODED` | F37 | 1 |
| `PLAYER_NOTICE` | `noticed` 1; `set_control_lock_at(main, 2, position)` | 1 |
| `PRE_DRAW` | F9 | 1 |
| `SHOT_END` (`shot_ended`) | 8: replay → C47, `_gcfrontend_10`; else pod shot (0x14, 0x30), `door::messages::OPEN` (5a-1's module constant, P1-03) to 0x46D (5a-1's `old_king_coal_door`); 0x14: C47, delete; 0x13: C47, C42 | 4; others 3 |
| `DIALOG_AIM_YOURSELF` | the dialog camera's view (ROM, scale; `dialog::camera::set_shot_scaled`) | 1 |
| `DIALOG_FRAME_SHOT` | F46 | its result |
| `ACTIVATED` | `restore_music` → music 1, cleared | 1 |
| `PLAYER_DIED` | replay → say (0xCEB, 0x4A), 1 | 0 outside the replay |
| `PARTY_DEFEATED` (missing on main, D-W5-71) | music 0; S 4; cool the furnace; `countdown` 0 | 1 |

## 7. Idioms

- The six bone points by `kit::skeleton` 3 into the block fields
  (`&mut block.left_socket`, …): a split borrow of the block (R-view).
- The pieces bits through `PieceMask` on his marker; the decomp's three
  structs (`BoilerFlags`, `BoilerProgress`, `BoilerMarkerFlags`, …)
  name the same bits differently (bit 11 is once called `touching`);
  one view.
- `tend_furnace(None)` / `tend_furnace(Some(duration))` (O5).
- The fall-through of C48 and C49 as ordered `if`s on the mode.

## 8. Names

- N1 **pieces**: the left arm, the right arm and the head that he
  throws off (provisional by the bones' sides and the mesh groups).
- N2 **countdown**: the 150-second game timer of the fight; **attack
  time**: the time until he stokes the furnace again.
- N3 **socket point**: where a piece sits on him.

## 9. For the specification and the adapter

- C5's variant search: when no marker has the expected variant, the C
  reads the slot past the found ones. **Stop** in the port (the arena
  has both).
- C33: the partner's actor is taken without a check; a missing one is a
  **stop**.
- The countdown and the attack timer through 4b's timers (the timer
  switch `func_800CE88C` is 4b g2's `enable_timer`, F11; P4-01); the
  chance and random draws through `rng_mut`; `in_replay_mode` both ways.
- **DEVIATIONS row (P1-11 as for Q-5b2-12):** C19's piece spawn
  (`boiler/boss.c`:830) panics on `None` ("old king coal: piece spawn
  failed") where the console writes through null; unreachable while
  the descriptors 0x223..0x225 have the standard constructor
  (`P1-11_CHECKS.md` §1). A guard never hit.
- [D]: C12's call of C27 without arguments, C13's and C30's floats as
  words, C27's length, C36's `volatile` word, C26/C32/C43 without
  `return`, C39's unread 0.

## 10. Considered and rejected

- **One particle spawner for the small helpers** (the mapping's
  `rust_notes`): rejected; each helper is one call with its own
  description and emitter form (REVIEW §5: no merging of different
  calls).
- **A state enum with enter/update** (the mapping): rejected for 5-0's
  `AnimationIndex` constants.
- **The pieces as their own module file outside the boss** (the
  mapping keeps them in `boss.c`): `pieces.rs` is the boss module's
  child (K2).

## 11. Open questions

- **Q-5b7-10 (against the mapping).** The `boiler/boss.c` entry's
  descriptions differ from the C: 0x13 and 0x14 are pod shots, not
  states; 0x3D is `AFTER_LOOP` (the piece's spawn), 0x32 the player's
  notice, 0x9F the party's defeat (back to S 4), 0x3F/0x40 a hit and the
  beating; the states run to 17 (the cutscene's). Its open questions:
  `func_8080238C` is the dialog (`kit::dialog` 11); 0x46D is the arena
  door (`boiler/bossdoor.c`'s descriptor). Recommendation: the mapping
  corrected; planned as here.
  **Answered (2026-12-12, P2-34):** accepted: the `boiler/boss.c` notes
  are corrected; the mapping moves with P4-05 at the porting.
- **Q-5b7-11 (demand; joins Q-5b7-3).** Callees without a planned item:
  `_subaddieskeleton_entrypoint_3` (a bone's point), `_dbmorph_entrypoint_3`,
  `_4` and `func_800AE0E8` (the morph and the skeleton test),
  `_plcamera_entrypoint_10` (the player camera's mode),
  `_capod_entrypoint_6` (the pod shot at a target),
  `_chexploder_entrypoint_12`, `_gcdialogcamera_entrypoint_4`, `_5`.
  Recommendation: their owners (4a kit, 4b morph, 4d L1/L3/L5) name
  them; planned as provisional stand-in methods.
  **Answered (2026-12-12, P2-28):** as planned: the names go into the
  owners' blocks as (P) (wave-4 change, part A's work item); the
  owners' names win.
- **Q-5b7-12 (REVIEW §4.13; as Q-5b7-5).** Block +0x66 is set at the
  retry and never read. Recommendation: kept (`retry_mark`) for the
  block's image.
  **Answered (2026-12-12, P2-06):** kept: the block field `retry_mark`
  stays for the block's image.

Questions of the plan check 5b-7 (`PC_5b-7.md` §6):

- **PC-5b7-3. The accessors of the pieces' marker bits.** Bit 11 of
  +0x28 (the head piece) and the lost mask, bits 4..1 of the halfword
  at +0x1A (`Marker::actor_slot`; the C's bitfield is the word +0x18),
  have no accessor on main. Recommendation: neutral accessors named by
  storage (D-W5-9), private views in this unit.
  **Answered (provisional, D-W5-74, 2026-12-22):** bit 11 is
  `MarkerPacked::marker_bit_11` / `set_marker_bit_11` (D-W5-9's neutral
  form); bits 4..1 use the one core accessor of D-W5-72,
  `Marker::hit_test_parts` / `set_hit_test_parts` (no second accessor),
  added by whichever of 5b-4's `lamps` and this unit comes first; this
  unit reads it through a private view `lost_pieces`.

## 12. Checks

- [x] All 49 functions declared with their aliases (`cover.sh`).
- [x] `cargo check` passes (no warning).
- [ ] Not checked: the assembly of the [D] calls (§9).
