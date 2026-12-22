# Plan: `actors::enemies::{gargoyle, stone_dart_gun, stone_dart_gun::dart}` (from `ch/lava/gargoyle.c`, `ch/stonedartgunhead.c`; decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `WOKEN` → `Message::POSSESSED` (1); `LEFT_BEHIND` → `Message::RELEASED` (2); `OFFSET_QUERY` → `Message::ATTACH_POINT` (0x97) (the message constants only; a state-change reason `WOKEN` stays). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-3 (2026-12-22):** the callees, messages, flag accessors, bounds and module paths are aligned with main (the checkout of 2026-12-22); the record of every change (old → new), the items main lacks (M1–M6) and the questions PC-5b3-1 to PC-5b3-5 (answered provisionally by D-W5-62 to D-W5-64, 2026-12-22) is `claude-workspace/wave5/coord/plancheck/PC_5b-3.md`. The plan's own questions keep their history: where an Answered line names a (P) item that main now has under another name, main's name in the plan's tables wins. Bounds follow rule 19a as `anemone.md` §0.1 states it; the shared `lob` helper is `actors::enemies::gargoyle::lob`.

Read `anemone.md` §0 first (the group's pattern, flag views, messages).

## 1. Summary

Two fixed shooters that turn towards the player and fire a projectile
kind of their own.

- A **gargoyle** (actor 0x401, Hailfire Peaks) sits on a wall. Its head
  bone follows the player within ±75 degrees. With the player in range
  (300 to 3000, in front, noticeable) it plays its spit animation and,
  at 0.18 of it, spits a **fireball** (actor 0x402): a burning ball that
  flies an arc to where the player will be, then falls under gravity,
  lights its surroundings (a flickering point light), hisses, trails
  smoke and bursts on the map, on contact or when shot, or after three
  seconds. Shot by an egg the gargoyle explodes into its skeleton's
  pieces.
- A **stone dart gun head** (actor 0x113) sits on a base prop (0x122)
  whose parameter gives the number of aims per shot and the darts'
  speed. It rises when the player comes within the base's reach (and
  ±400 in height), turns towards the player (or the driver's stick), and
  fires a **dart** (actor 0x123) aimed at the player's chest; it sinks
  back when the player leaves. Struck on its top part it spins (faster,
  then slower, then dazed); shot by an egg it crumbles.

Two K2 modules, each with its projectile kind as a child module
(`gargoyle::fireball`, `stone_dart_gun::dart`): the projectiles have
no placement of their own; only their shooter spawns them.

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. `g:` the gargoyle's rows, `b:`
the fireball's, `h:` the gun head's, `d:` the dart's.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chlavagargoyle_entrypoint_0`, `chlavagargoyle_entrypoint_2`, `chstonedartgunhead_entrypoint_0`, `chstonedartgunhead_entrypoint_1` | – | – | – | the descriptors (§6.1) |
| C2 | g `func_80800000`; first update | lifecycle 24, timer, `target_yaw` | `set_alert(true)`; timer := `next_float_in(5, 8)`; `probe_floor_ahead`; `target_yaw` := yaw | **Draw:** one | – |
| C3 | g `func_80800054`; update | state, timer, `target_yaw`, `target_pitch`, loop sound | §6.2 | **Draw:** SPIT's rest time (undriven only) | all 64 states |
| C4 | g `func_80800394`; message | §6.3 | §6.3 | – | – |
| C5 | g `func_8080064C`; C3 | – | `squared_distance_to_player`; `faces_player(45, 75)`; `is_noticeable(main_player)` | – | true only for a squared distance in [90000, 9000000) |
| C6 | b `func_808006EC`; the fireball's update | `Motion` (§3), position, rotation, light, loop sound | §6.2 | C9's; **Draw:** C7's | – |
| C7 | b `func_8080099C`; C6 | light | `next_int_in(0, 10)`; `set_position(light, point)`; the colour less the flicker in red and green (blue kept); `set_color` | **Draw:** one | – |
| C8 | b `func_80800A2C`; message | §6.3 | §6.3 | **Draw:** two (`ACTIVATED`) | unhandled messages reply 0 |
| C9 | b `func_80800B8C`; C6, C8 | loop sound, light, marker | §6.2 (the burst) | **Draw:** the emitter's spawn, the scripts' | the third parameter is unread (§7) |
| C10 | b `chlavagargoyle_entrypoint_1`; the emitter's last-bounce callback | – | `create_from_script(point, none, 1.0, 1, puff script)` | **Draw:** the script's | – |
| C11 | h `func_80800000`; first update | local (§3), lifecycle 24, marker +0x28 bit 13 | `prop_search::nearest_prop_position_by_id_flat(BASE_ID, position)` (on main; P2-31's `nearest_prop_position_xz`; Q-5b3-10); `distance_xz(position, base point)`; `first_prop_with_id_near(BASE_ID, base point)`; its parameter's `NodeParameter::high()` + 1 and `low()` (P2-31; Q-5b3-10); `set_alert(true)`; `aiming` := true | **Stop:** no base prop (the parameter read through the null prop; O9 case: a gun placed on a map without prop 0x122) | no base point: the point is (0,0,0), the reach is the distance to it |
| C12 | h `func_808000A8`; C20 (`AFTER_LOOP`) | the dart's rotation, `Motion`, position | `spawn_at_actor(DART_ID, gun)` (`None` panics "stone dart gun: dart spawn failed": P1-11, §0.1 of `anemone.md`, §9's DEVIATIONS row); yaw := the gun's; speed := the gun's speed factor × 0.125 × 30; y += 104 × the gun's scale; the sensed player position (4a g3 `position()`) + 60 up; pitch := `normalize_degrees_signed(pitch_between_points(dart, target))` clamped to ±10; `play_one_shot(gun, position, fire sound)` | – | – |
| C13 | h `func_808001B4`; C18 (SPIN_UP, SPIN_DOWN) | yaw, local word 7 | yaw := `normalize_degrees(yaw + direction × spin speed)`; the whole-degree yaw changed → turn sound time := 0.2 | – | the per-frame step has no frame time (the C) |
| C14 | h `func_80800224`; C18, C20 | state, timer, animation timer, local words 5, 6, the kit flag | leaving DAZED → `kit::util::reset_activity_radius(false)`; `play_animation(state)`; per the new state §6.2 | – | – |
| C15 | h `func_80800364`; update | §6.2 | §6.2 | C14's | all 64 states |
| C16 | h `func_80800908`; C20 (`SHOT`) | – | §6.3 (the crumble) | **Draw:** four emitter spawns, four scripts | – |
| C17 | h `func_80800AA4`; message | state | §6.3 | – | – |
| C18 | h `func_80800B6C`; draw | marker +0x28 bit 13 | `set_part_selector(2, 1)`, `(3, 0)`, `(4, aiming ? 1 : 2)`; `set_standard_draw` | – | – |
| C19 | d `func_80800BE8`; first update | `Motion::anchor`, timer | the start point := position; timer := 4 | – | – |
| C20 | d `func_80800C28`; update | state, position, timer, `Motion` | §6.2 | – | all 64 states |
| C21 | d `func_80800D50`; message | – | `SHOT` with an argument marker of kind 0 (a player's) → `play_animation(BURST)`; reply 1 for `SHOT` whatever the kind | – | – |

Exceptions: O9 at C11 (the null base prop, a stop); none of O6, O7.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| gargoyle `target_yaw` (+0x54), `target_pitch` (+0x50) | game state | the head's target yaw relative to the body and its eased yaw (O3 views `head_target`, `head_yaw`) |
| gargoyle local words 0..2 | game state (never written) | `GargoyleLocal { debris_point: Vec3 }` (R-local; read once by `SKELETON_EXPLODED`) |
| fireball local words 0..7 | game state | `Motion` (R-motion, the kind moves itself): `anchor` the arc's start point (O3 view `start`), the speed slot the time flown (O3 view `elapsed`), `velocity`, `vertical` the arc's height (O3 view `arc_height`) |
| fireball +0x14 (the collision filter word) | game state | the point light: an O3 view `light` over the owner's `collision_filter`, on the fireball only (P2-08 (a); Q-5b3-3) |
| fireball `target_yaw`, `target_pitch` | game state | the spin rates (O3 views `yaw_rate`, `pitch_rate`) |
| fireball timer (+0x58) | game state | the flight time (O3 view `flight_time`, T25) |
| gun local words 0, 1, 2, 4, 5, 6, 7 | game state | `DartGunLocal { reach, aims_per_shot, aims, dart_speed, spin_direction, spin_speed, turn_sound_time }` (R-local; word 3 unused) |
| gun marker +0x28 bit 13 | game state | private view `aiming` over 5-0's neutral accessor (Q-5a2-8's demand) |
| dart local words 0..3 | game state | `Motion` (R-motion: the fall runs the move steps): `anchor` the start point, `speed` |
| `D_80800D7C`, `D_80800F20` (gargoyle, fireball), `D_80800F10`, `D_80800FB0` (gun, dart) | initialised data | the descriptors |
| gargoyle: animation table, respawn table, roar, debris script; fireball: hiss, two trail scripts, light colour, burst, embers and puff scripts | initialised data | `GargoyleData::{roar, debris_script, fireball: FireballData {…}}` |
| gun: animation table, fire sound, three shot sounds, turn sound, two crumble scripts; dart: burst script and sound | initialised data | `StoneDartGunData::{fire_sound, shot_sounds, turn_sound, crumble_scripts, dart: DartData {…}}` |

## 4. Types

Declarations: `workers/p5/g5b3/src/gargoyle.rs` (compiled).

- **T1 `GargoyleLocal`** (R-local): `debris_point: Vec3`.
- **T2 `DartGunLocal`** (R-local): `reach: f32`, `aims_per_shot: f32`,
  `aims: f32`, `unused: f32` (word 3, kept for the block's layout),
  `dart_speed: f32`, `spin_direction: f32`, `spin_speed: f32`,
  `turn_sound_time: f32`. The counts are floats in the C (O1 does not
  apply; they are compared as floats).
- **T3 states.** `gargoyle::state::{WAIT 1, SPIT 2, DEAD 3}`;
  `stone_dart_gun::state::{DORMANT 1, RISE 2, AIM 3, FIRE 4, RETRACT 5,
  SPIN_UP 6, SPIN_DOWN 7, DAZED 8}`; `dart::state::{FLY 1, BURST 9,
  FALL 10}` (p).
- **T4 constants:** `GARGOYLE_ID`, `FIREBALL_ID`, `GUN_ID`, `DART_ID`,
  `BASE_ID` (0x122), `HEAD_BONE` (0x12), `HEAD_RANGE` (75), the range
  (300, 3000), the spit mark (0.18), the fireball speed (1100), gravity
  (2000), the life (3), the arc's remap (300..3000 → 100..600), the
  hiss range (1000); the gun's height band (400), the turn step (4), the
  facing tolerance (15), the push column (340, 100), the spin limits (20,
  87, +7.444…, −1.74), the dazed time (20), the dart's reach (150, as
  its square), the crumble's layers (4, 115 apart, scale −0.19), the
  rumble (`play_positional_sound_muffled_underwater(0x413, …)`).
- **T5** (`func_800E3AA4`): on main as
  `bt_render::camera::current::yaw_relative_to(view, angle) -> i32`; the
  gun reaches it as a method of its services trait with that name and
  signature (rule 19a; the former `CameraYawWorld::camera_relative_yaw`).

## 5. Functions (ids F…)

`<W>` is `GargoyleWorld`, `StoneDartGunWorld` (rule 19a bundles over
`GargoyleServices`, `StoneDartGunServices`; the gargoyle's reaches the
light list through main's `LightServices`, the gun `yaw_relative_to` and
the prop search as services methods).
Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chlavagargoyle_entrypoint_0` | `gargoyle::info` (and `entry`) | ported | C1 |
| F2 | `func_80800000_chlavagargoyle` | `gargoyle::first_update` | ported | C2 |
| F3 | `func_80800054_chlavagargoyle` | `gargoyle::update` | ported | C3 |
| F4 | `func_80800394_chlavagargoyle` | `gargoyle::on_message` | ported | C4 |
| F5 | `func_8080064C_chlavagargoyle` | `gargoyle::in_range` | ported | C5 |
| F6 | `chlavagargoyle_entrypoint_2` | `gargoyle::fireball::info` (and `entry`) | ported | C1 |
| F7 | `func_808006EC_chlavagargoyle` | `gargoyle::fireball::update` | ported | C6 |
| F8 | `func_8080099C_chlavagargoyle` | `gargoyle::fireball::flicker` | ported | C7 |
| F9 | `func_80800A2C_chlavagargoyle` | `gargoyle::fireball::on_message` | ported | C8 |
| F10 | `func_80800B8C_chlavagargoyle` | `gargoyle::fireball::burst(world, actor, at: &Vec3)` | ported | C9 |
| F11 | `chlavagargoyle_entrypoint_1` | `gargoyle::fireball::puff` (the emitter's callback) | ported | C10 |
| F12 | – | `gargoyle::turn_head`, `spit_fireball` (F3's head part, F4's `AFTER_LOOP` arm) | helpers (cut) | C3, C4 |
| F13 | `chstonedartgunhead_entrypoint_0` | `stone_dart_gun::info` (and `entry`) | ported | C1 |
| F14 | `func_80800000_chstonedartgunhead` | `stone_dart_gun::first_update` | ported | C11 |
| F15 | `func_808000A8_chstonedartgunhead` | `stone_dart_gun::fire_dart` | ported | C12 |
| F16 | `func_808001B4_chstonedartgunhead` | `stone_dart_gun::spin` | ported | C13 |
| F17 | `func_80800224_chstonedartgunhead` | `stone_dart_gun::set_state` | ported | C14 |
| F18 | `func_80800364_chstonedartgunhead` | `stone_dart_gun::update` | ported | C15 |
| F19 | `func_80800908_chstonedartgunhead` | `stone_dart_gun::crumble(world, actor, attacker: MarkerId)` | ported | C16 |
| F20 | `func_80800AA4_chstonedartgunhead` | `stone_dart_gun::on_message` | ported | C17 |
| F21 | `func_80800B6C_chstonedartgunhead` | `stone_dart_gun::draw` | ported | C18 |
| F22 | `chstonedartgunhead_entrypoint_1` | `stone_dart_gun::dart::info` (and `entry`) | ported | C1 |
| F23 | `func_80800BE8_chstonedartgunhead` | `stone_dart_gun::dart::first_update` | ported | C19 |
| F24 | `func_80800C28_chstonedartgunhead` | `stone_dart_gun::dart::update` | ported | C20 |
| F25 | `func_80800D50_chstonedartgunhead` | `stone_dart_gun::dart::on_message` | ported | C21 |
| F26 | – | `stone_dart_gun::aim`, `fire`, `turn_to(world, actor, target_yaw)`, `turn_sound` (F18's AIM and FIRE arms, the shared turn, the closing loop sound) | helpers (cut) | C15 |

24 originals (11 + 13): all ported; helpers F12, F26 cut. The mapping
lists `light/fader.c` as a merge partner of the gargoyle; it is not
taken: the fade is 4d's `fade_out_light` (C9 calls it).

## 6. The cut

### 6.1 The descriptors

| Kind | update | alt. | draw | remove | handlers | first update | message | data |
|---|---|---|---|---|---|---|---|---|
| gargoyle (0x401) | F3 | std | `set_standard_draw` | – | std | F2 | F4 | `GargoyleLocal`; respawn table |
| fireball (0x402) | F7 | std | `set_standard_draw` | – | std | – | F9 | `Motion` |
| gun head (0x113) | F18 | std | F21 | – | std | F14 | F20 | `DartGunLocal` |
| dart (0x123) | F24 | std | `set_standard_draw` | – | std | F23 | F25 | `Motion` |

### 6.2 The updates

**Gargoyle** (F3). First `push_players_out_of_actor_scaled(actor,
position)` (4b g2 C12). Unless suspended (presentation 2), by state:

- WAIT: driven → `in_range` and `button_frames(actor, 1)` nonzero →
  `play_animation(SPIT)`; else `step_timer_or_expire(timer)` and
  `in_range` → SPIT (the order of the two tests is the C's: the timer
  steps only on the undriven path, `in_range` only after it expired).
- SPIT: the animation's timer; `is_stopped` → timer := 4 (driven) or
  `next_float_in(5, 8)` (**Draw**), WAIT, `stop_loop_sound`. Else at or
  below 0.35 → `update_loop_sound_in_range(on, 2500, roar)` and its
  pitch `remap_clamped(t, 0, 0.35, 0.8, 0.9)`; at or above 0.65 → the
  same with `remap_clamped(t, 0.65, 1, 0.9, 0.8)`; between →
  `stop_loop_sound`. Then, in both branches, `has_passed(0.18)` and
  `in_range` → `defer_message(0)` (the fireball comes in `AFTER_LOOP`)
  and `play_packed_positional_sound` (the spit).
- DEAD and other states: nothing.

Then F12 `turn_head`, every frame (suspended too):
`bone_overrides_of(marker, 2)` some → `head_target` :=
`normalize_degrees(clamp(normalize_degrees_signed(yaw_towards_point(
position, the main player's position) − yaw), −75, 75))`; `head_yaw` :=
`turn_towards_damped(head_yaw, head_target, 0.5, 1, 7)`;
`add_bone_override(overrides, HEAD_BONE, −1, (0, head_yaw, 0))`.

**Fireball** (F7):

- The player's distance (`distance_to_player`).
- `count_up_to_limit(elapsed, 3)` → F10 at the position; return.
- The previous position. `lob::step` (§0.1), which does: within the
  flight time (`elapsed ≤ flight_time`): `start += velocity × dt`; position := `start` with y +
  `arc_height × sin_degrees(remap_clamped(elapsed, 0, flight_time, 0,
  180))`. After it: `velocity.y −= 2000 × dt`, `position += velocity ×
  dt` (the arc's velocity carries on, so the ball falls from the arc).
- F8 at the position (**Draw**).
- The hiss: `update_loop_sound(on: distance < 1000)`, its pitch
  `remap_clamped(distance, 1000, 0, 0.8, 1.1)`.
- On even frames (the frame parity test): two trail scripts at the
  position with the scale.
- `map_ray_hit(previous, position, filter 0x20020, scaled_model_radius)`
  → `start` := position + 50 up; the light there; `start` := the
  reflected move (`reflect(position − previous, normal)`, then position −
  that); F10 at the position.
- yaw += `yaw_rate × dt`, pitch += `pitch_rate × dt` (also after a
  burst: the actor goes at the frame's end).

**Burst** (F10): an emitter of 6 (`bt_render` `add`), its last-bounce
callback F11; `run_script(emitter, at, at, scale, burst script)`;
`spawn(6)`; `create_from_script(at, at, scale, 2, embers)`; two
`play_packed_positional_sound` at the position; `stop_loop_sound`;
`fade_out_light(light, 1.5, 5)` (4d); `mark_marker_for_deletion`.

**Gun head** (F18). First 4b g2's `push_players_out_of_actor_column(
actor, 340, 100)`; `aiming` := true. By state:

- DORMANT: `player_within_cylinder(position, reach (truncated), 400,
  −400)` → RISE.
- RISE: `has_passed(0.856)` → AIM.
- AIM (F26 `aim`): not within the cylinder → RETRACT. Driven → F26
  `turn_to(yaw + stick x × 4)` (the driver's stick from `kit::joy`'s
  lifecycle 28..27; `bt_input`'s `stick`); else `turn_to(yaw_to_player)`.
  Then driven: `button_frames(actor, 1)` and the timer at or below 0 →
  FIRE. Undriven: the timer at or below 0, `facing_target(15)` and
  `noticeable` → `aims += 1`; `aims_per_shot ≤ aims` → `aims := 0`,
  FIRE.
- FIRE (F26 `fire`): three `play_one_shot_at` at the marks 0.45, 0.7,
  0.989. Driven: the animation's timer at least 0.2, the timer at or
  below 0 and the button → FIRE again (restarts the animation); the
  stick turn as in AIM. Then `has_passed(0.999)` → AIM; else
  `has_passed(0.052)` → `defer_message(0)` (the dart comes in
  `AFTER_LOOP`).
- RETRACT: `has_passed(0.999)` → DORMANT.
- SPIN_UP: `aiming` := false; F16; `spin_speed += 7.444…`; above 87 → 87,
  SPIN_DOWN.
- SPIN_DOWN: `aiming` := false; F16; the timer at or below 0 →
  `spin_speed −= 1.74`; below 0 → DAZED.
- DAZED: `aiming` := false; the timer at or below 0 → DORMANT.

Then F26 `turn_sound`: `turn_sound_time > 0` → `update_loop_sound(on,
turn sound)`, its pitch `remap_unchecked(spin_speed, 0, 87, 0.7, 1.0)`,
`turn_sound_time −= dt`. Last `step_timer(timer)`.

**Set state** (F17), after `play_animation`: FIRE → timer 0.75; AIM and
RETRACT → the animation's timer := 0.856 (`set_timer`); SPIN_UP →
`spin_direction` := −1 when `yaw_relative_to(yaw) < 180` else 1,
`spin_speed` := 20, timer := 1.16, `kit::util::reset_activity_radius(true)`;
DAZED → timer := 20.

**Dart** (F24):

- FLY: `add_assign_direction(position, pitch, yaw, speed × dt)`; the
  squared distance from the start point above 22500 →
  `start_animation(FALL)`.
- FALL: `step_timer(timer)` expired, or `move_actor(motion,
  FALL_STEPS)` (4b `MoveSteps`, the C's word) reported anything →
  `play_animation(BURST)` (the C's `||`: the move is skipped in the
  frame the timer expires).
- BURST: `create_from_script(position, none, scale, 2, burst script)`;
  `play_one_shot(burst sound)`; `mark_for_deletion`.

### 6.3 The message hooks

| Message | Gargoyle (F4) | Fireball (F9) | Gun head (F20) |
|---|---|---|---|
| `AFTER_LOOP` (0x3D) | F12 `spit_fireball`: `spawn_at_point(FIREBALL_ID, position, 0)` (`None` panics "gargoyle: fireball spawn failed": P1-11, §0.1 of `anemone.md`, §9's DEVIATIONS row); then the group's `lob::launch` (§0.1) with the main player's position and the gargoyle's arc, which does: `flight_time` := distance / 1100; 4c's `predicted_anchor_position(main_player, flight_time)` into the target; the distance again; `flight_time` := it / 1100; `arc_height` := `remap_clamped(distance, 300, 3000, 100, 600)`; `velocity` := `set_direction_from_angles(pitch_and_yaw_between_points(fireball, target), 1100)` | – (0) | F15 |
| `SHOT` (0x40) | a point 400 behind (`set_xz_direction(yaw − 180, 400)` + position); `explode_skeleton(actor, point, 0x902, the marker's animation)`; `set_respawn_state(2)`; DEAD | F10 at the position | F19 with the argument as a marker (`argument_marker`, D4 of 5b-2) |
| `TOUCHED` (0x3E) | – (0) | `start` := the main player's position; F10 at the position | – (0) |
| `STRUCK` (0x3F) | – (0) | – (0) | the state outside 6..9 and the own marker's `struck_part` (4b g2 N8) is 1 → SPIN_UP |
| `Message::POSSESSED` (0x01, on main's catalogue; sender: Bottles' revenge (`ch/evilspirit.c`, wave 6, 6-3); Q-63-1) | timer := 4, WAIT | – (0) | – (0) |
| `Message::RELEASED` (0x02, on main's catalogue; as above) | WAIT | – (0) | – (0) |
| `ACTIVATED` (0x95) | – (0) | scale 0.5; `yaw_rate`, `pitch_rate` := `next_float_in(180, 360)` (**Draw** each); `start` := position; `elapsed` := 0; a light (`allocate`), flags 3, radii `scaled_model_radius × 10`, `× 15`, lit, at the position (Q-5b3-3) | – (0) |
| `Message::ATTACH_POINT` (0x97, global by Q-63-3; **missing** in the catalogue: the first porter adds it, `PC_5b-3.md` M1) | `set_vector`: forward r and up 2r, r = `scaled_model_radius` | – (0) | – (0) |
| `SKELETON_EXPLODED` (0x0F) | `set_skeleton_sound_set(of_marker(the reply pointer), 2)`; `create_from_script(position, debris_point, 1.0, 2, debris script)`; two `play_packed_positional_sound` | – (0) | – (0) |

**Crumble** (F19): the attacker's position (`prop_position_f32(
attacker)`); a point 70 × scale above the position; four layers: an
emitter by `run_script(new, point, attacker's position, scale, first
crumble script)`, its floor (`set_min_y(position.y − 5)`), `spawn(8)`,
`create_from_script(point, attacker's position, scale, 1, second
script)`; the point 115 higher, the scale 0.19 smaller.
`play_positional_sound_muffled_underwater(0x413, 0.7, 0x7D00, position, 1250, 2500)`;
`mark_for_deletion`.

Every handled message replies 1. The gun's `STRUCK` replies 1 also when
it does nothing.

## 7. Idioms

- **The burst's target is unread.** F10's third parameter is never
  read: both positions it passes are the burst point. The callers still
  write `start` (TOUCHED: the player's position; the ray hit: the
  reflected point, and the light is moved to 50 above the position
  first). F10 takes one point; the callers keep their stores (they are
  state the oracle sees until the actor goes).
- **O8 at the ray hit.** `reflect(start, start, normal)` and `subtract
  (start, position, start)` write their own input: the value-returning
  `bt_core` variants (`start = reflect(start, normal)`).
- **The gun's redundant test** (`STRUCK`): "outside 6..9" and "not 6
  and not 7" are one test; written once (the result is the same for
  all 64 states).
- **The gun's spin has no frame time** (F16 and the spin limits are per
  frame); kept per frame.
- **The light in the filter word** (Q-5b3-3): reached through a private
  O3 view, not a field of `Motion`.
- **The lob is shared** with the eyeball plant's seed (`lob::launch`,
  `lob::step`, §0.1): the same calls in the same order, only the
  constants differ (`FIREBALL_LOB`: speed 1100, range 300..3000).
  This unit creates the helper as `actors::enemies::gargoyle::lob`
  (`gargoyle/lob.rs`, PC-5b3-1, D-W5-64), so it ports before
  the eyeball plant.

## 8. Names

| Original | Name |
|---|---|
| actor 0x401, 0x402, 0x113, 0x123, prop 0x122 | **gargoyle**, **fireball**, **stone dart gun** (head), **dart**, **base** |
| the gargoyle's loop sound, the fireball's | **roar**, **hiss** |
| gun local word 0 (the base's distance) | **reach** |
| gun local words 1, 2 | **aims per shot**, **aims** |
| gun marker +0x28 bit 13 | **aiming** (p: the draw shows part 4's first variant while set) |
| gun states 6..8 | **spin up**, **spin down**, **dazed** (p) |

## 9. For the specification and the adapter

- **State:** both local blocks, both `Motion`s; `target_yaw`,
  `target_pitch` (gargoyle, fireball); the timers; the fireball's +0x14;
  lifecycle 24, 29, 28..27; presentation 2; the gun's marker bit 13; the
  loop sounds; the light list; the bone overrides.
- **Cases:** every state of the three state kinds; the gargoyle driven
  and not; the player at 300 and 3000 (both edges of C5); the fireball
  through its arc, falling, timing out, hitting the map, touched, shot;
  the gun with no base prop (the stop, O9); the gun struck in each
  state and with another part; the dart's timer and move outcomes in
  FALL; the dart shot by a player and by another kind.
- **Draws:** C2, the SPIT's rest time, F8's flicker, the fireball's
  spin rates; the particles of F10, F11, F19, F24.
- **DEVIATIONS row (the unit adds; P1-11 as for Q-5b2-12):** the failed
  fireball spawn (F12) and dart spawn (C12) panic where the console
  writes through null (a TLB-miss crash); unreachable while the
  descriptors 0x402 and 0x123 have the standard constructor, which never
  returns null (`P1-11_CHECKS.md` §1). Guards never hit.

## 10. Considered and rejected

- **The projectiles as modules of their own:** they are spawned only by
  their shooter, which also sets their flight (the gargoyle writes the
  fireball's `Motion`, the gun the dart's speed and angles).
- **A `Motion` for the gun head:** it never moves; its words are
  counters and the spin (R-local).
- **The fireball's light in `Motion`:** all eight words are in use;
  the C keeps it in the filter word (Q-5b3-3).

## 11. Open questions

- **Q-5b3-10 (demand against 4d L7's `GridWorld` and 4a group 2's
  `NodeParameter`). Two prop helpers have no owner's item.** The gun's
  first update calls `_gccubesearch_entrypoint_13` (the position of the
  prop of an id nearest a point by the xz distance; the point cleared
  and 0 returned when none) and `_gspropctrl_entrypoint_12` (the
  parameter word's bits 31..23; P4-05 names bits 22..0 `low()`).
  Recommendation: `GridWorld::nearest_prop_position_xz(id, point) ->
  Option<Vec3>` and `NodeParameter::high()`; planned with those names.
  **Answered (2026-12-12, P2-31):** as planned: `nearest_prop_position_xz`
  goes into 4d L7's block and `NodeParameter::high()` into 4a g2's (both
  (P), wave-4 changes, part A's work items).
- Q-5b3-3 (§0.5): the fireball's light in the collision filter word;
  answered there (P2-08 (a): an O3 view over `collision_filter`).

## 12. Checks

- [x] All 24 functions read in full; each once in §5.
- [x] Draws listed (C2, C3, C7, C8 and the particles); one stop (C11).
- [x] F3 cut (F12), F18 cut (F26).
- [x] Declarations compile (scratch crate).
- [ ] Not checked: whether the constructor clears the gargoyle's local
      block (the debris point is then zero); what the collision code
      does with the fireball's filter word holding a light id
      (Q-5b3-3); the asm review's note on F18 agrees with the C read
      here except that it calls the spin a tilt (the C rotates the yaw).
