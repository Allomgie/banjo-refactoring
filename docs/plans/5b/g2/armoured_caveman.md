# Plan: `actors::enemies::{armoured_caveman, biggafoot, biggafoot::projectile}` (from `ch/armouredcaveman.c`, `ch/biggafoot.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-2 (2026-12-22):** aligned to main as checked out in worker w7 (the names below are main's) and to 5b-1's checked API; the changes (old → new), the items main lacks (M1…) and the open points (PC-5b2-…) are in `claude-workspace/wave5/coord/plancheck/PC_5b-2.md`.

Read `minjo.md` §0 first (the group's pattern, flag views, messages).

## 1. Summary

Two big brutes that stand their ground. They turn to the player, never
follow a route, and talk.

- The **armoured caveman** (five in Terrydactyland) watches the player
  and clubs the ground when they come close (rumble and camera shake).
  It deflects frontal hits and explains itself once. An egg from behind
  beats it. Each beaten caveman sets its own bit of a five-bit counter in
  the progress flags. The fifth one spawns the reward collectible.
  Message 0x30 answers how many are left.
- The **biggafoot** (Hailfire Peaks) waits by his home marker and warns
  the player in dialogs. When triggered he freezes the player and throws
  a projectile, which flies from his home point to a point in front of
  him, explodes and reports back. A camera countdown in four steps
  follows. Then he runs off. His stomp wobble drives a morph of his model.

Both are 5-0 K2 modules. The biggafoot has a second kind (the
projectile) in `biggafoot::projectile`. Neither moves on a route; the
"route" family's tools they use are `kit::talk`, `kit::util` and the
pods (4d L1).

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. `a:` rows are the caveman's, `b:`
the biggafoot's, `p:` the projectile's. "Bit 19" is the kind's private
view over lifecycle bit 19's neutral accessor `kind_latch_2` (D1,
Q-5b2-3, P1-17).

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `charmouredcaveman_entrypoint_0`, `chbiggafoot_entrypoint_0`, `chbiggafoot_entrypoint_1` | – | – | – | the descriptors (§6.1) |
| C2 | a `func_8080000C`; first update | the instance, the flag number (T26 views on `Motion`) | instance := `placement_value` − the first variant; flag := the counter's first flag + instance; the ending cutscene runs (`ending_cutscene_runs`): `play_animation(CUTSCENE)`; else all beaten (`progress::get`): when the counter's value is this instance and the collectible's `CollectiblesWorld::collected_state(item)` (`func_800D0B68`; `item: CollectibleRef`) is 0, `CollectiblesWorld::spawn_collectible(item, Some(&position), …)` (main's signature: `item`, `position: Option<&Vec3>`, `mode`, `parent`); `mark_for_deletion`; else its flag set: `mark_for_deletion`; then `move_actor(the floor step)` | – | the instance as `i32` (a variant below the first gives a negative instance: O5, planned as the C) |
| C3 | a `func_808000EC`; update | state, bit 19, `kind_latch`, `visible`, `has_blob_shadow` | §6.2 | C9's | all 64 states |
| C4 | a `func_80800370`; message | §6.3 | §6.3 | C9's | – |
| C5 | a `func_80800640`; IDLE, TALKING | `drawn_this_frame` | `play_one_shot_at_any` (steps) → stepped; `play_one_shot_at` (grunt); stepped and drawn: particles on a short ray below the head height (`bt_render`, eight, the dust script) | – | – |
| C6 | a `func_8080072C`; MEET, CUTSCENE | `loop_sound` | none: `run_script` on a new handle at the position; the first of four times passed (`has_passed`): the source's sound, pitch (its value + a draw in ±0.02), volume, play | **Draw:** one when a time passed | [D] the callers pass a second argument it does not read |
| C7 | a `func_808008B0`; ATTACK | – | `play_one_shot_at` (swing); `play_one_shot_at` (impact) played → `Rumble::request_constant(0, …)` (`func_80018820`; `bt_input`, behind `EngineWorld::rumble_mut`), `CameraWorld::start_shake(axis, …)` (4b) | – | – |
| C8 | a `func_8080092C`; DEFEATED | – | `play_one_shot_at` (fall) | – | – |
| C9 | a `func_8080095C`; C3, C10 | bit 19, `kind_latch` | bit 19 cleared; the meeting flag (`progress::get`) clear: `start_dialog` (meeting dialog), `kind_latch` set, `set_collidable(false)`; `play_animation(MEET)` | – | – |
| C10 | a `func_808009D4`; C3, C4 | state | MEET: nothing; ATTACK: bit 19 set; else C9 | – | – |
| C11 | b `func_80800018`; first update | scale, `Motion`, facing | §6.4 | – | – |
| C12 | b `func_80800100`; update | all | §6.2 | – | all 64 states |
| C13 | b `func_808004B0`; on remove | – | `progress::clear(the "player near" flag)` | – | – |
| C14 | b `func_808004D4`; message | §6.3 | §6.3 | – | the replies 3 and 4 of `SHOT_END` and `POD_NODE_REACHED` are the pod's answers |
| C15 | b `func_80800840`; C14 (`DIALOG_ENDED`) | `timer`, anchor | `timer` := the pause; the warning dialog: the anchor := a point ahead (the run-off distance on the facing), `play_animation(RUN_OFF)`, `main_start_node_camera`; another dialog than the greeting: `play_animation(WAIT)` | – | the dialog id is the argument's first half |
| C16 | b `func_808008D4`; WAIT | – | `kit::talk::approach(position, the approach dialog)` | – | the C passes the actor as an `s32[3]` ([D]) |
| C17 | b `func_808008FC`; WAIT | `timer` | `timer` > 0: false; the main player not noticeable: false; else the aim point (`add_aim_offset`) and the spheres' overlap within the stomp reach | – | – |
| C18 | b `func_80800980`; WAIT, LISTEN | target yaw | the main player present: target yaw := `yaw_towards(player_position_of)`, `turn_yaw` | – | – |
| C19 | b `func_808009EC`; WAIT | trigger timer | the player within the near distance (`noticeable_player_within`) → `progress::set(player near)`; the two story flags set: step the trigger timer; returns whether it ran out | – | – |
| C20 | b `func_80800A9C`; states from REACT | the animation | by `animation_id`: the matching sound at its time (`play_one_shot_at`) | – | the animations without a sound: nothing |
| C21 | b `func_80800BA4`; REACT | ids 8..0, partner, countdown timer | `play_animation(COUNTDOWN)`; the counter := 0; partner := none; the countdown timer := 1; `main_start_fixed_camera(marker, the first shot, …)`; C23 | – | – |
| C22 | b `func_80800C04`; COUNTDOWN, COUNTDOWN_NEXT | counter, timer | the countdown timer's step; at zero: counter + 1, the next fixed camera shot from the table, C23; past the last: the end of the countdown (`play_animation`) | – | the counter 0..4 in nine bits (no wrap reached) |
| C23 | b `func_80800CDC`; C21, C22 | – | a new handle with the countdown script; its reverb by the counter (a table); play | – | the counter indexes a five-entry table |
| C24 | p `func_80800D38`; first update | scale | `set_scale(the projectile's scale)` | – | – |
| C25 | p `func_80800D5C`; update | `timer`, position | the timer's step (ran out); t := `remap_clamped(timer, 0, flight time, 1, 0)`; position := `lerp(start, target, t)`; C27; FLY and ran out: `explode(actor, Some(position), options)`, `play_one_shot`, `start_animation(LANDED)`, `send_to_marker(partner, biggafoot::messages::PROJECTILE_LANDED, 0)` | – | – |
| C26 | p `func_80800E2C`; message | the exploder | `EXPLODED`: the exploder (the message's pointer): sections, speed range; reply 1; other: 0 | – | – |
| C27 | p `func_80800E98`; C25 | `drawn_this_frame` | drawn this frame: a smoke particle at the position (`bt_render`) | – | – |

Exceptions: **O7, C2:** the instance and the flag number are stored as
integers in float slots (T26 `word_of`); the order of the two stores is
kept.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| caveman `velocity.x`, `velocity.y` (local +0x28, +0x2C) | game state | O3 views `flag_number()`, `instance()` (integers in the float words, T26) |
| lifecycle 19 (caveman) | game state | `hit_while_attacking` (private view over `kind_latch_2`, D1) |
| lifecycle 20 (caveman) | game state | `in_meeting` (private view over `kind_latch`) |
| lifecycle 19 (biggafoot) | game state | `warned` (the struck dialog said once; private view over `kind_latch_2`, D1) |
| behaviour 17 (caveman) | game state | main's `BehaviourFlags::in_snapshot`: cleared on defeat with `set_in_snapshot(false)` (the beaten caveman leaves the snapshot; a framework decider's bit keeps its name, D-W5-8; no private view) |
| lifecycle 20 (biggafoot) | game state | `struck` (private view over `kind_latch`) |
| biggafoot `velocity` (x, y, z) | game state | the stomp wobble (O3 view `wobble`) |
| biggafoot `speed` | game state | the countdown timer (O3 view) |
| biggafoot `vertical` | game state | the trigger timer (O3 view) |
| biggafoot `anchor` | game state | the home point, then the run-off point |
| biggafoot `target_pitch` (actor +0x50) | game state | the **facing** for the throw and the run-off (O3 view) |
| ids 8..0 (biggafoot) | game state | the countdown counter (5-0's neutral accessor) |
| projectile `anchor`, `speed`, `velocity` | game state | the target, the flight time, the start |
| `D_80800B20`, `D_80801094`, `D_808010DC`, their animation tables | initialised data | the descriptors' data |
| caveman `D_80800B68` (shot), `D_80800B78` (dust), `D_80800BA4`/`BBC`/`BB0` (steps, grunt), `D_80800BCC` to `D_80800BFC` (the attack sound's four times, pitches, ids, volumes, script), `D_80800C08`, `C14`, `C20` | initialised data | `ArmouredCavemanData::{dialog_shot, dust, steps, step_times, grunt, attack_times, attack_pitches, attack_sounds, attack_volumes, attack_script, swing, impact, fall}` |
| biggafoot `D_80801030` (shots), `D_80801038` (reverbs), `D_80801154`, `D_8080115C`, `D_80801170`, `D_80801188`, `D_80801198`, `D_80801224`, `D_80801238`, the sounds of C20, the smoke | initialised data | `BiggafootData::{countdown_shots, countdown_reverbs, pod_times, landing_sound, struck_sound, dialog_shot, approach, countdown_script, explosion_sound, animation_sounds, smoke}` |

## 4. Types

Declarations: `workers/p5/g5b2/src/caveman.rs` (compiled).

- **T1 states.** `armoured_caveman::state::{IDLE 1, TALKING 2, MEET 3,
  ATTACK 4, DEFEATED 5, FADE 6, CUTSCENE 7}`; `biggafoot::state::{WAIT 1,
  LISTEN 2, STOMP 3, TURN 4, REACT 5, COUNTDOWN 6, COUNTDOWN_NEXT 7,
  RUN_OFF 9, CUTSCENE 10}` (p: 8 has no case); `projectile::state::{FLY
  1, LANDED 2}`.
- **T2 the O3 views** of §3, private to each module.
- **T3 `CavemanFlags`:** the counter's first flag, its width (5), the
  "all beaten" flag, the meeting flag; the dialogs (meeting, first, last,
  other) as constants. Biggafoot: the story flags, the "player near"
  flag, the "done" flag, the two dialogs.
- **T4 data** of §3; the code's numbers as constants (`ATTACK_DISTANCE`,
  `DEFLECT_*`, `BEHIND_ANGLE`, `EGG_KIND`, `EXCLUDED_TRANSFORMATION`,
  `REWARD_CATEGORY`, `SCALE_FACTOR`, `NEAR_DISTANCE`, `STOMP_REACH`,
  `RUN_OFF_DISTANCE`, `RUN_OFF_SPEED`, `RUN_OFF_STEPS`, `THROW_ANGLE`,
  `THROW_DISTANCE`, `THROW_HEIGHT`, `FLIGHT_SPEED`, `PROJECTILE_ID`,
  `PROJECTILE_SCALE`, `EXPLOSION_OPTIONS`).

## 5. Functions (ids F…)

`<W>` is `ArmouredCavemanWorld`, `BiggafootWorld` (K3; `kind_latch_2` is on main; the services traits reach
`CollectiblesWorld` for the caveman, 4d's pods and deflect for both; read with the erratum: narrow services traits). Hooks and helpers are private. Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `charmouredcaveman_entrypoint_0` | `armoured_caveman::info` (and `entry`) | ported | C1 |
| F2 | `func_8080000C_charmouredcaveman` | `armoured_caveman::first_update` | ported | C2 |
| F3 | `func_808000EC_charmouredcaveman` | `armoured_caveman::update` | ported | C3 |
| F4 | `func_80800370_charmouredcaveman` | `armoured_caveman::on_message` | ported | C4 |
| F5 | `func_80800640_charmouredcaveman` | `armoured_caveman::walk_effects` | ported | C5 |
| F6 | `func_8080072C_charmouredcaveman` | `armoured_caveman::attack_voice` | ported | C6 |
| F7 | `func_808008B0_charmouredcaveman` | `armoured_caveman::club_effects` | ported | C7 |
| F8 | `func_8080092C_charmouredcaveman` | `armoured_caveman::fall_sound` | ported | C8 |
| F9 | `func_8080095C_charmouredcaveman` | `armoured_caveman::meet` | ported | C9 |
| F10 | `func_808009D4_charmouredcaveman` | `armoured_caveman::on_deflect` | ported | C10 |
| F11 | – | `armoured_caveman::on_egg_shot -> Option<i32>` (`SHOT`'s egg test and defeat) | helper (cut) | C4 |
| F12 | `chbiggafoot_entrypoint_0` | `biggafoot::info` (and `entry`) | ported | C1 |
| F13 | `func_80800018_chbiggafoot` | `biggafoot::first_update` | ported | C11 |
| F14 | `func_80800100_chbiggafoot` | `biggafoot::update` | ported | C12 |
| F15 | `func_808004B0_chbiggafoot` | `biggafoot::on_remove` | ported | C13 |
| F16 | `func_808004D4_chbiggafoot` | `biggafoot::on_message` | ported | C14 |
| F17 | `func_80800840_chbiggafoot` | `biggafoot::on_dialog_ended<W>(world, actor, dialog: i16)` | ported | C15 |
| F18 | `func_808008D4_chbiggafoot` | `biggafoot::approach_dialog` | ported | C16 |
| F19 | `func_808008FC_chbiggafoot` | `biggafoot::in_stomp_reach -> bool` | ported | C17 |
| F20 | `func_80800980_chbiggafoot` | `biggafoot::face_player` | ported | C18 |
| F21 | `func_808009EC_chbiggafoot` | `biggafoot::triggered -> bool` | ported | C19 |
| F22 | `func_80800A9C_chbiggafoot` | `biggafoot::animation_sounds` | ported | C20 |
| F23 | `func_80800BA4_chbiggafoot` | `biggafoot::start_countdown` | ported | C21 |
| F24 | `func_80800C04_chbiggafoot` | `biggafoot::countdown_tick` | ported | C22 |
| F25 | `func_80800CDC_chbiggafoot` | `biggafoot::countdown_sound` | ported | C23 |
| F26 | – | `biggafoot::throw_projectile` (`AFTER_LOOP`'s body) | helper (cut) | C14 |
| F27 | `chbiggafoot_entrypoint_1` | `biggafoot::projectile::info` (and `entry`) | ported | C1 |
| F28 | `func_80800D38_chbiggafoot` | `biggafoot::projectile::first_update` | ported | C24 |
| F29 | `func_80800D5C_chbiggafoot` | `biggafoot::projectile::update` | ported | C25 |
| F30 | `func_80800E2C_chbiggafoot` | `biggafoot::projectile::on_message` | ported | C26 |
| F31 | `func_80800E98_chbiggafoot` | `biggafoot::projectile::emit_smoke` | ported | C27 |

29 originals: 29 ported; two helpers cut (F11 from F4, F26 from F16).

## 6. The cut

### 6.1 The descriptors

| Kind | update | alt. | draw | remove | handlers | first update | message | respawn |
|---|---|---|---|---|---|---|---|---|
| caveman | F3 | std | `set_standard_draw` | – | std | F2 | F4 | none |
| biggafoot | F14 | std | `draw_with_message_setup` | F15 | std | F13 | F16 | none |
| projectile | F29 | std | std | – | – | F28 | F30 | none |

None has a data block.

### 6.2 The updates

**Caveman** (F3). Present := `PlayerSense::present()`. Outside FADE:
the deflect mask := `keep_out_of_cylinder(…)` ∩ the player bit. Then the
states:

- IDLE: F5; deflected → F10. Present and not the excluded
  transformation and the player within the attack distance → bit 19
  cleared, `play_animation(ATTACK)`.
- TALKING: F5; no turn.
- MEET: F6; stopped → `play_animation(in_meeting ? TALKING : IDLE)`.
- ATTACK: F7; stopped → bit 19 ? F9 : `play_animation(IDLE)`.
- DEFEATED: no turn; F8; stopped → `play_animation(FADE)`,
  `start_fade_out`.
- FADE: no turn; `visible` and `has_blob_shadow` := the alpha is not 0.
- CUTSCENE: F6.

Then, unless the state cleared the turn, and only while present: the
target yaw to the player (unless excluded), `turn_yaw`.

**Biggafoot** (F14). The states:

- WAIT: F20.
  - F21 → `set_input_frozen_of(main, true)`, `play_animation(TURN)`,
    `defer_message(AFTER_LOOP)`, `reset_activity_radius(true)`;
  - else F19 → `in_meeting` cleared, `play_animation(STOMP)`;
  - else F18.
- LISTEN: F20.
- STOMP: past the collidable time → `set_collidable(true)`; stopped →
  `set_collidable(false)`, `start_animation(WAIT)`.
- TURN: the yaw turned to the facing.
- REACT: at the countdown time → F23.
- COUNTDOWN, COUNTDOWN_NEXT: F24.
- RUN_OFF: the yaw to the anchor; speed := the run-off curve × the
  speed; `turn_yaw_by`; `move_actor(RUN_OFF_STEPS)`.

From REACT on, three more steps:
- the stomp wobble's step in the velocity slots;
- the deflect sphere: the caught-player bit → `push_caught_players(9,
  …)`, and the turned box behind him;
- F22.

### 6.3 The message hooks

| Message | Caveman (F4) | Biggafoot (F16) |
|---|---|---|
| `SHOT` | F11: the argument's marker is the egg kind, not a plain egg (`is_egg` false), and its contact shape (`Marker::contact_kind`) is 1. Hit from behind (the angle from the yaw to the egg's position past the behind angle): `spawn_hit_sparks`, `set_collidable(false)`, `play_animation(DEFEATED)`, `reset_activity_radius(true)`, the bouncing reward deferred at the model centre (as the nuts' F30). First defeat := the counter was 0. Its flag set; the dialog: first, last (counter full: the "all beaten" flag set, `set_counter(instance)`, `spawn_collectible`), or other; `start_dialog`; behaviour bit 17 cleared (`BehaviourFlags::set_in_snapshot(false)`); reply 1. **Otherwise it falls through to `STRUCK`** | – (0) |
| `TOUCHED`, `STRUCK` | the argument's marker of kind 0 with the excluded transformation (`has_transformation_in`) → reply 0; else F10, `spawn_hit_sparks` | `STRUCK`: `set_collidable(false)`, `struck` set, a pooled sound; not `warned` → `warned` set, `start_dialog` (struck dialog) |
| `DIALOG_CHOICE` (0x30, 4a g3's; P1-03) | reply the number left (5 − `count_set`) | – (0) |
| `DIALOG_ENDED` | the meeting dialog → `progress::set(meeting flag)`, `in_meeting` cleared, `set_collidable(true)`, `play_animation(IDLE)`; another → `mark_for_deletion` | F17 with the dialog id |
| `DIALOG_AIM_YOURSELF` (0x52, catalogue) | `dialog::camera::set_shot_scaled(the shot, scale)` | the same with its shot |
| `PRE_DRAW` | – (0) | the morph weight := `clamp(wobble x + wobble y, 0, 1)`; `MorphSection::apply_weights` on the drawn model (`bt_render::model::morph`) with `vertices_with`; `standard_pre_draw` |
| `SHOT_END` | – (0) | argument 0x50 → `progress::set(done)`, `mark_for_deletion`, `main_leave_pod`, reply 4; else reply 3 |
| `POD_NODE_REACHED` (0x0E) | – (0) | argument 0x5A: the partner's actor; the first pod time passed (`main_node_camera_passed`) → a pooled sound at its position (`HitWorld::play_in_channel`); reply 3 |
| `AFTER_LOOP` | – (0) | F26 |
| `biggafoot::messages::PROJECTILE_LANDED` (0x0A, a module constant, P1-01; the projectile sends it) | – (0) | `play_animation(REACT)` |

**F26:** `set_input_frozen_of(main, false)`; the throw point := the
position moved along (facing − the throw angle) by the throw distance,
raised by the throw height. `spawn_at_point(PROJECTILE_ID, anchor, yaw
from the anchor to the throw point)`; `None` panics with the unique
message "biggafoot: projectile spawn failed" (P1-11: a guard never hit,
the spawn of 0x44E never returns null; §9's DEVIATIONS row); **the
biggafoot is looked up again** (K5). The partners are set both ways. The projectile's target
:= the throw point, its start := the anchor. Its flight time and `timer`
:= the distance / the flight speed. `main_enter_pod(marker, …)`;
`main_start_node_camera(projectile's marker, …)`.

### 6.4 The biggafoot's first update (F13)

`set_scale(scale × the scale factor)`; the wobble and speed zeroed;
facing := yaw. In a special sequence (`in_special_sequence`): one story
flag set, "done" cleared. The ending cutscene runs: `play_animation(CUTSCENE)`.
Else "done" set → `mark_for_deletion`. Else the home marker's position
(`props_of_id_and_selector`) into the anchor; trigger timer := its
start.

## 7. Idioms

- The caveman's instance and flag number are integers kept in float
  slots: `word_of`/`float_of_word` (T26), never `as f32`.
- "The argument's marker" is D4 (Q-5b2-5). The caveman reads its kind,
  its contact shape (`Marker::contact_kind`, as 5b-1's walker), the player
  behind it and its position.
- The bouncing reward is deferred as 5b-1's `walker_hit.md` F20.
- The pooled sounds are `HitWorld::play_in_channel(category: usize, pan_mode: i32,
  position: &Vec3, script: SoundScriptRef)` (main's method for `func_8010D930`, `bt_audio::sfx::channel_pool::play`; as 5b-1).

## 8. Names

| Original | Name |
|---|---|
| `unk64_19` (caveman) | **hit while attacking** |
| `unk64_20` (caveman) | **in meeting** |
| `unk64_19`, `unk64_20` (biggafoot) | **warned**, **struck** |
| behaviour bit 20 (`Broad51ArmouredFlags::local_0`) | main's `BehaviourFlags::has_blob_shadow` |
| behaviour bit 17 (byte +0x75 & 2) | main's `BehaviourFlags::in_snapshot` (cleared on defeat) |
| actor 0x44E | the biggafoot's **projectile** (what it is, is not in the code) |

## 9. For the specification and the adapter

- **State:** the views of §3; the progress flags and the counter; the
  pods' calls; the partner links; lifecycle 19, 20, 16; behaviour 20, 17.
- **Cases:**
  - the caveman: every instance 0..4 with the counter empty, partly set
    and full; the egg from the front and from behind; a plain egg; the
    deflect from the front;
  - the biggafoot: each dialog end; the countdown through all five
    steps; the throw with the spawn refused (O4: `spawn_at_point` none
    → the C dereferences it; the port panics "biggafoot: projectile
    spawn failed", P1-11);
  - the projectile landing.
- **Draws:** C6 only.
- **DEVIATIONS row (the unit adds; P1-11, Q-5b2-12):** F26's failed
  spawn panics where the console takes a TLB-miss crash (a write through
  null, E2/Q-5b1-14). The path is unreachable: the spawn of 0x44E
  returns null only without a getter or from a constructor that returns
  null, and its constructor (`func_80107C2C`) never does; a full marker
  pool crashes inside the constructor first (`P1-11_CHECKS.md` §1). A
  guard never hit, not a glitch candidate.

## 10. Considered and rejected

- **One "brute" module:** nothing is shared beyond kit calls.
- **The projectile as a module of its own:** 5-0 K2 keeps a kind's
  projectile beside it (`::projectile`).
- **A typed counter for the five flags:** 4b's `progress::counter` and
  `count_set` are the owner's form.

## 11. Open questions

- **Q-5b2-11. Behaviour bit 17** (L1): the caveman clears it on defeat
  (a byte write). No view names it. Planned as a private constant
  written through the word until 4a names it.
  **Answered (2026-12-12, P1-17):** stage F's neutral accessor of
  behaviour bit 17 in 4a's flag table (by position; wave-4 change, part
  A's work item), wrapped by the caveman's private view `set_undefeated`
  (P); the private constant goes.
- **Q-5b2-12. A failed projectile spawn** (O5): the C dereferences the
  result. Planned as a panic; the author may prefer to skip the throw.
  **Answered (2026-12-12, P1-11):** panic with a unique message and a
  DEVIATIONS row (§9): the throw is the biggafoot's (F26), the spawn of
  0x44E never returns null (`P1-11_CHECKS.md` §1), so the panic is a
  guard never hit; no skip.

## 12. Checks

- [x] All 29 functions read in full; each once in §5.
- [x] Draw C6; no stops; O3, O5, O7 cited.
- [x] F4 (83 lines) cut with F11; F16 (83 lines) with F26; F3, F14
      below 80 after the per-state arms.
- [x] Declarations compile (scratch crate).
- [ ] Not checked: C6's and C16's argument types against the assembly;
      the biggafoot's states 8 (no case found) and the countdown's end
      state.
