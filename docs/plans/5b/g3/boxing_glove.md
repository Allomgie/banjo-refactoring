# Plan: `actors::enemies::{boxing_glove, stomping_plains_foot, tnt_box}` (from `ch/boxingglove.c`, `ch/dino/foot.c`, `ch/tnt/box.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-3 (2026-12-22):** the callees, messages, flag accessors, bounds and module paths are aligned with main (the checkout of 2026-12-22); the record of every change (old → new), the items main lacks (M1–M6) and the questions PC-5b3-1 to PC-5b3-5 (answered provisionally by D-W5-62 to D-W5-64, 2026-12-22) is `claude-workspace/wave5/coord/plancheck/PC_5b-3.md`. The plan's own questions keep their history: where an Answered line names a (P) item that main now has under another name, main's name in the plan's tables wins. Bounds follow rule 19a as `anemone.md` §0.1 states it; the shared `lob` helper is `actors::enemies::gargoyle::lob`.

Read `anemone.md` §0 first (the group's pattern, flag views, messages).

## 1. Summary

Three traps that strike from a fixed place near the player.

- A **boxing glove** (actor 0x13E) and its **base** (actor 0x36E, found
  by id at the first update and linked both ways as partners) wait
  below the floor. When the timer runs out and the player is within
  reach in height, the glove moves to the player's predicted spot (or
  the player's spot) if no avoided actor (0x34D, up to four recorded at
  the first update) covers it and there is floor below; base and glove
  rise, the glove punches towards the player and both sink. A set game
  flag removes both.
- The **Stomping Plains foot** (actor 0x362) follows the player's track
  point (the predicted position) along the plain and stomps: dust, a
  camera shake, a rumble; a player under it is flattened early in the
  stomp, else hit. The first approach shows an intro text with a pod
  camera shot and a music phase. In a cutscene it stomps in place.
- A **TNT box** (actor 0x119) opens near the player and throws a lit
  **TNT stick** (actor 0x200) in an arc at the player. Shot, the box
  explodes (particles, a flash light, a shake, a rumble, a hit on a
  player close by); the stick explodes where it lands.

Three K2 modules; the glove's base is `boxing_glove::base`, the stick
`tnt_box::stick` (each lives only through its owner).

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. `g:` glove, `b:` base, `f:`
foot, `t:` box, `k:` stick.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chboxingglove_entrypoint_0`, `chboxingglove_entrypoint_1`, `chdinofoot_entrypoint_0`, `chtntbox_entrypoint_0`, `chtntbox_entrypoint_1` | – | – | – | the descriptors (§6.1) |
| C2 | g `func_80800018`; update | state, timer, latch | §6.2 | C7's | all 64 states |
| C3 | g `func_80800168`; first update | timer, local home, visible, partner | timer 1; home := position.y; not visible; the base := `first_of_id(BASE_ID)`; partners both ways; C10 | – | no base: **panic** (the C dereferences; Q-5b2-12's case) |
| C4 | b `func_808001CC`; the base's update | position.y, timer | RISE: `step_timer_or_expire`, y := home − the drop by the timer; SINK: the same, reversed; moving or a loop sound → `update_loop_sound(…, moving, hum)` | – | the result of `step_timer_or_expire` unread |
| C5 | b `func_808002AC`; the base's first update | position.y, visible, home, timer | home := y; y := home − the drop; not visible; timer 1 | – | [D] K&R, no return (the slot's result is unread) |
| C6 | g `func_808002E0`; C2 | state, timers, positions, visible, collidable, yaw | §6.3 (`enter_state`) | **Draw:** one (WAIT) | – |
| C7 | g `func_808004F8`; C2, C6 | – | `progress_flag(DONE_FLAG)` → `mark_for_deletion(glove)`, `mark_marker_for_deletion(base)`, true | – | – |
| C8 | g `func_80800544`; C6 | – | no recorded sphere holds the point (`bt_core::math::geometry::is_point_in_circle_xz`, `func_800F0064`), and `GeometryWorld::map_segment_hit` from home + 200 to home − 50 at the point with the glove's collision filter | – | – |
| C10 | g `func_80800630`; C3 | data block 0 | `actors_of_id(AVOIDED_ID, 4)`: each one's position and scale × 150 into the next sphere | – | fewer than four: the rest stay zero |
| C11 | f `func_8080000C`; first update | state, timer, tint, scale | `CutsceneWorld::ending_cutscene_runs` (glcut's) → CUTSCENE_WAIT, timer 1.4; `set_tint_components(the foot's tint)`; `set_scale(scale × 4)` | – | – |
| C12 | f `func_80800084`; update | track point (local), state, timer, alpha | §6.2 | – | all 64 states; **the alpha's conversion** (curve × 255 truncated) |
| C13 | f `func_808002A8`; message | latch | §6.3 | – | `SHOT_END` replies 3 |
| C14 | f `func_80800310`; draw | alpha | alpha saved; full alpha; `set_standard_draw`; alpha restored | – | – |
| C15 | f `func_8080035C`; C13 (`STRUCK`) | collidable | the toucher's marker kind 0 (a player): STOMP and the animation below 0.4 → `send_interrupt(main, FLATTEN)`, else `hit_from_marker(main, 0xA, the foot's marker)` (`func_800F79DC`); `set_collidable(false)` either way | – | the argument as a marker (D4 of 5b-2: missing → panic) |
| C16 | f `func_80800408`; C18 | – | noticeable and the player's z within the lane | – | – |
| C17 | f `func_80800480`; C12 | flag 0xC5, latch, state, timer | the main player absent or not noticeable → true. Flag unset: the player's z below the intro line → flag set, latch, INTRO, timer 21.5, `main_enter_pod_with_node_camera(marker, 0, 1, 0x10)`, `set_theme_phase(1)`; true. Else false | – | – |
| C18 | f `func_8080055C`; C12 (TRACK) | position x/z, yaw | C16 → x/z := the track point's, yaw := `normalize_degrees(yaw_to_player + 180)`; true | – | – |
| C19 | f `func_808005C4`; C20 | position x/z | not latched and not in a cutscene: the target is halfway between the track point and the player at a fixed low height (`geometry::lerp`); beyond 100 (squared) → a step of the frame time × 500 towards it (`set_length`) on x/z | – | – |
| C20 | f `func_808006BC`; C12 (STOMP, CUTSCENE_STOMP) | – | `play_one_shot_at(lift, 0)`; below 0.4 → C19; at 0.4: `play_one_shot`, dust (`create_from_script`), `start_shake`, `request_constant` (rumble) | – | the result (stomped this frame) is unread: not returned (O6) |
| C21 | t `func_80800018`; first update | radius, components 16 | radius := placement × 10 + 800; components bit 16 set (stage F's neutral accessor, P1-17) | – | Q-5b3-7 (components bit 16) |
| C22 | t `func_80800044`; update | state, timer | §6.2 | – | all 64 states |
| C23 | t `func_8080015C`; C24 (`SHOT`) | – | the blast point (80 above); three `create_from_script`; C27; C30(1.2); `play_one_shot` (blast); `start_shake_at`; rumble; `player_touches_actor(scale × 300)` → `shoot(main, −1, 2, 5, position)`; `set_respawn_state(3)` refused → `mark_for_deletion` | **Draw:** C27's | – |
| C24 | t `func_808002FC`; message | – | `SHOT` → C23; `AFTER_LOOP` → C28; reply 1 | – | – |
| C25 | t `func_80800358`; draw | – | `set_standard_draw`; drawn: `set_draw_distance_of`, `set_render_mode(3)`, `set_env_alpha(alpha)`, the lid model drawn at the position with `drawn_rotation`, a quarter of the scale | – | – |
| C27 | t `func_808003F0`; C23 | – | an emitter of 8; eight particles in a ring (every 45 degrees, a drawn distance) moving out of the centre | **Draw:** eight | – |
| C28 | t `func_808004F8`; C24 (`AFTER_LOOP`) | the stick's `Motion`, yaw, position, tint | §6.4 | – | the spawn is not checked by the C: `None` panics "TNT box: stick spawn failed" (P1-11, §0.1 of `anemone.md`; §9's DEVIATIONS row) |
| C29 | k `func_80800624`; the stick's update | rotation, `Motion`, position | §6.4 | C31's | – |
| C30 | t `func_80800824`; C23, C29 | – | a light: allocated, positioned, coloured, radii 400 and 800 × the scale; `fade_out_light(1.4, 5)` | – | – |
| C31 | k `func_808007B0`; C29 | – | a fuse spark (`run_script`) whose asset alternates by the frame's parity; `spawn(1)` | **Draw:** the particle's | – |

Exceptions: O6 at C20 (unread result not returned); none of O7, O9.
(C9 and C26 are not used.)

## 3. State

| Original | Class | Becomes |
|---|---|---|
| glove, base local word 4 (+0x28) | game state | `Home { height }` (R-local; both kinds) |
| glove data block 0 (four spheres) | game state | `AvoidedSpheres([Sphere; 4])` with `Sphere { centre: Vec3, radius: f32 }` |
| glove lifecycle 20 | game state | `has_risen` (5-0's `kind_latch`, private view): the first rise skips the spot search |
| glove, base +0x3C | game state | `partner` (Q-5-5) |
| foot local words 0..2 | game state | `FootLocal { track: Vec3 }` (R-local) |
| foot lifecycle 20 | game state | `intro_running` (private view over `kind_latch`) |
| box components bit 16 | game state | main's `ComponentFlags::set_has_draw_offset` (Q-5b3-7's (P) name goes; D-W5-64) |
| box activity 31..16 | game state | `radius()` (stage F) |
| stick local block | game state | `Motion`: anchor the target, velocity the throw (R-motion) |
| the descriptors, sounds, the curve, particle scripts, light colour, flame and spark tables | initialised data | `BoxingGloveData`, `StompingPlainsFootData`, `TntBoxData` |

## 4. Types

Declarations: `workers/p5/g5b3/src/traps.rs` (compiled).

- **T1 `Home { height: f32 }`** (local, R-local; glove and base);
  **`Sphere`**, **`AvoidedSpheres`** (data block 0, 0x40 bytes).
- **T2 `FootLocal { track: Vec3 }`**.
- **T3 states.** `boxing_glove::state::{WAIT 1, RISE 2, PUNCH 3,
  SINK 4}` (the base plays the same numbers); `stomping_plains_foot::
  state::{WAIT 1, INTRO 2, TRACK 3, STOMP 4, CUTSCENE_WAIT 5,
  CUTSCENE_STOMP 6}`; `tnt_box::state::{WAIT 1, OPEN 2}`.
- **T4 constants:** `GLOVE_ID`, `BASE_ID`, `AVOIDED_ID` (0x34D), the drop
  (70), the reach in height (500), the move time (1.5), `DONE_FLAG`
  (game flag 0); the foot's `INTRO_FLAG` (0xC5), the lane and intro
  line, the track look-ahead (0.8 s), `FLATTEN` (interrupt 0x5A),
  `HIT_KIND` (0xA), the stomp mark (0.4), the rest times (1.4 and the
  literal near it, kept as written), the shadow size (8.5); the box's
  `STICK_ID`, the stick's spin rates, gravity (3800), the arc pitch
  (45), the move steps, the blast radii.

## 5. Functions (ids F…)

`<W>` is `BoxingGloveWorld`, `FootWorld`, `TntBoxWorld` (K3). Fixed
unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chboxingglove_entrypoint_0` | `boxing_glove::info` (and `entry`) | ported | C1 |
| F2 | `chboxingglove_entrypoint_1` | `boxing_glove::base::info` (and `entry`) | ported | C1 |
| F3 | `func_80800018_chboxingglove` | `boxing_glove::update` | ported | C2 |
| F4 | `func_80800168_chboxingglove` | `boxing_glove::first_update` | ported | C3 |
| F5 | `func_808001CC_chboxingglove` | `boxing_glove::base::update` | ported | C4 |
| F6 | `func_808002AC_chboxingglove` | `boxing_glove::base::first_update` | ported | C5 |
| F7 | `func_808002E0_chboxingglove` | `boxing_glove::enter_state` | ported | C6 |
| F8 | `func_808004F8_chboxingglove` | `boxing_glove::remove_if_done -> bool` | ported | C7 |
| F9 | `func_80800544_chboxingglove` | `boxing_glove::spot_free(world, actor, point: &Vec3) -> bool` | ported | C8 |
| F10 | `func_80800630_chboxingglove` | `boxing_glove::record_avoided` | ported | C10 |
| F11 | `chdinofoot_entrypoint_0` | `stomping_plains_foot::info` (and `entry`) | ported | C1 |
| F12 | `func_8080000C_chdinofoot` | `…::first_update` | ported | C11 |
| F13 | `func_80800084_chdinofoot` | `…::update` | ported | C12 |
| F14 | `func_808002A8_chdinofoot` | `…::on_message` | ported | C13 |
| F15 | `func_80800310_chdinofoot` | `…::draw` | ported | C14 |
| F16 | `func_8080035C_chdinofoot` | `…::struck(world, actor, toucher: MarkerId)` | ported | C15 |
| F17 | `func_80800408_chdinofoot` | `…::player_in_lane -> bool` | ported | C16 |
| F18 | `func_80800480_chdinofoot` | `…::run_intro -> bool` (true: the frame is the intro's) | ported | C17 |
| F19 | `func_8080055C_chdinofoot` | `…::track -> bool` | ported | C18 |
| F20 | `func_808005C4_chdinofoot` | `…::follow` | ported | C19 |
| F21 | `func_808006BC_chdinofoot` | `…::stomp` | ported | C20 |
| F22 | `chtntbox_entrypoint_0` | `tnt_box::info` (and `entry`) | ported | C1 |
| F23 | `chtntbox_entrypoint_1` | `tnt_box::stick::info` (and `entry`) | ported | C1 |
| F24 | `func_80800018_chtntbox` | `tnt_box::first_update` | ported | C21 |
| F25 | `func_80800044_chtntbox` | `tnt_box::update` | ported | C22 |
| F26 | `func_8080015C_chtntbox` | `tnt_box::explode` | ported | C23 |
| F27 | `func_808002FC_chtntbox` | `tnt_box::on_message` | ported | C24 |
| F28 | `func_80800358_chtntbox` | `tnt_box::draw` | ported | C25 |
| F29 | `func_808003F0_chtntbox` | `tnt_box::blast_ring(world, centre: &Vec3)` | ported | C27 |
| F30 | `func_808004F8_chtntbox` | `tnt_box::throw_stick` | ported | C28 |
| F31 | `func_80800624_chtntbox` | `tnt_box::stick::update` | ported | C29 |
| F32 | `func_808007B0_chtntbox` | `tnt_box::stick::fuse_spark` | ported | C31 |
| F33 | `func_80800824_chtntbox` | `tnt_box::flash(world, point: &Vec3, scale: f32)` | ported | C30 |
| F34 | – | `tnt_box::blast(world, point, scale)` (the particles, flash, sound, shake and rumble the box and the stick share) | helper (merged code, p) | C23, C29 |

33 originals: 33 ported; one helper (F34, p: the two blasts differ in
the debris script, the flash scale and the shake's point; the porter
keeps F34 only if those three are parameters, else two bodies).

## 6. The cut

### 6.1 The descriptors

| Kind | update | alt. | draw | remove | handlers | first update | message | data |
|---|---|---|---|---|---|---|---|---|
| glove (0x13E) | F3 | std | `set_standard_draw` | – | – | F4 | – | block 0 `AvoidedSpheres` |
| base (0x36E) | F5 | std | `set_standard_draw` | – | – | F6 | – | – |
| foot (0x362) | F13 | std | F15 | – | std | F12 | F14 | – |
| box (0x119) | F25 | std | F28 | – | std | F24 | F27 | respawn table |
| stick (0x200) | F31 | std | `set_standard_draw` | – | std | – | – | – |

### 6.2 The updates

**Glove** (F3):

- WAIT: F8 → the frame ends. Risen before and (the main player's
  control lock is set, or no player is noticeable) → the frame ends.
  The timer ran out (`step_timer_or_expire`) and (the player below home
  + the reach, or never risen) → F7(RISE).
- RISE: the timer ran out → F7(PUNCH).
- PUNCH: stopped → F7(SINK).
- SINK: the timer ran out → F7(WAIT).

**Foot** (F13). A present main player: the track point :=
`predicted_position(main, 0.8)` with the foot's own height. The states:

- WAIT: not F18, not intro-running, the timer ran out → TRACK.
- INTRO: the timer ran out → `show_intro_text`, STOMP,
  `set_collidable(true)`.
- TRACK: intro-running or F19 → STOMP, `set_collidable(true)`.
- STOMP: F21; at 0.6 `set_collidable(false)`; stopped → WAIT, timer the
  rest time.
- CUTSCENE_WAIT: `step_timer` ran out → CUTSCENE_STOMP.
- CUTSCENE_STOMP: F21; stopped → CUTSCENE_WAIT, timer 1.4.

Then the alpha from the curve over the animation timer
(`set_alpha_and_stop_fade`), and the shadow (`shadow::place_shadow`, `chbadshad`'s entry 1,
size 8.5).

**Box** (F25):

- WAIT: the timer above 0 → minus the frame time (the C subtracts). At
  or below 0: driven → `button_frames(actor, 1) == 1`, else
  `noticeable_player_within(position, placement × 10)` → OPEN.
- OPEN: at 0.3 `defer_message(0)` (the throw comes in `AFTER_LOOP`);
  stopped → WAIT, timer 0.8.

### 6.3 `enter_state` (F7) and the foot's messages

| State | F7 |
|---|---|
| WAIT | timer := `next_float_in(2, 3)`; `play_animation`; the base `start_animation`; the base not visible |
| RISE | risen before: the target := `predicted_position(main, 1.5)`; not F9 → the player's position; not F9 → **return** (no change). Glove and base x/z := the target. Never risen: risen := true. Both timers 1.5; `play_animation`; base `start_animation`; the base visible |
| PUNCH | `play_one_shot` (punch); `play_animation`; base `start_animation`; `set_collidable(true)`; visible; the yaw towards the player (`yaw_towards_point`; none: unchanged) |
| SINK | both timers 1.5; `play_animation`; base `start_animation`; `set_collidable(false)`; not visible; F8 |

Foot (F14): `STRUCK` → F16, reply 1; `SHOT_END` → intro-running
cleared, `set_theme_phase(0)`, reply 3; others 0.

### 6.4 The stick

**F30 (throw).** `spawn_at_actor(STICK_ID, box)`; the stick's anchor :=
the player's position (`PlayerSense::position`); the stick raised by
180; the range := `max_f32(scaled_model_radius(box), distance_xz)`;
the drop := the stick's height above the anchor, at most the range less
10 below; the yaw `yaw_towards(stick, anchor)`; the speed from the
range and the drop under the stick's gravity; the velocity
(`set_direction(45, yaw, speed)`); the box's tint copied
(`tint_as`, `set_tint`); `play_one_shot` (throw) at the stick.

**F31 (stick update).** The spin (pitch and roll by rates × frame
time); F32; `move_actor(motion, STICK_STEPS)` hit a wall (the result's
`HIT_WALL` bit) → F34 at 80 above (flash scale 1), the shake at the
stick, the hit `main_player_hit(5, HitSource::Point(position))` (`func_80090494`) when
`player_touches_actor(160)`, `mark_for_deletion`, done. Else outside
`in_map_bounds` → `mark_for_deletion`. Else velocity.y −= gravity ×
frame time.

## 7. Idioms

- The glove and its base share `Home` in their local blocks (the same
  word); the base has no state of its own beyond its animation, which
  the glove drives (`start_animation(partner, state)`).
- The glove's "risen" flag is kept in the latch (bit 20): the first rise
  happens in place.
- The box's and the foot's manual timer countdowns stay as the C has
  them (`timer -= frame_time` while above 0), not `step_timer`.

## 8. Names

| Original | Name |
|---|---|
| actor 0x13E, 0x36E, 0x34D | **boxing glove**, **glove base**, **avoided actor** (p) |
| actor 0x362 | **Stomping Plains foot** |
| actor 0x119, 0x200 | **TNT box**, **TNT stick** |
| the foot's local words 0..2 | **track point** |
| interrupt 0x5A | `FLATTEN` (p, from the code's comment and the stomp) |

## 9. For the specification and the adapter

- **State:** local words (glove/base home, foot track, stick `Motion`);
  block 0 of the glove; partners; lifecycle 16, 20; activity 31..16;
  components 16; flags 0 and 0xC5; the music phase; the light list.
- **Cases:** every state; the glove with zero to four avoided actors and
  with no floor; a set done flag; the foot in and out of the lane, in a
  cutscene, touched by a non-player; the box's stick with the drop below
  −range; a stick leaving the map.
- **Draws:** C6, C23/C27, C31.
- **DEVIATIONS row (the unit adds; P1-11 as for Q-5b2-12):** C28's
  failed stick spawn panics where the console writes through null (a
  TLB-miss crash); unreachable while the stick's descriptor (0x200) has
  the standard constructor, which never returns null
  (`P1-11_CHECKS.md` §1). A guard never hit.

## 10. Considered and rejected

- **One module "traps" with three kinds:** three kinds with no shared
  code; one module each (the plan is one unit by size).
- **`step_timer` for the manual countdowns:** the C subtracts only while
  positive and never clamps; a different call would change the stored
  value.

## 11. Open questions

- **Q-5b3-7. Components bit 16** (`+0x94`): the TNT box sets it at its
  first update; 4a lists bit 16 as a constructor option (R-bit, no
  view). Planned as a demand on 4a group 1 for a setter (provisional
  `set_component_option_16(bool)`); the owner names it.
  **Answered (2026-12-12, P1-17):** one neutral accessor with a setter
  for components bit 16 in 4a's flag table, named by position (wave-4
  change, part A's work item); `set_component_option_16` (P) until 4a
  names it.
- **PC-5b3-5 (plan check 5b-3). Components bit 16 on main** has two
  views of the same bit: `has_draw_offset` (the draw reads it) and
  `shadow_at_spawn` (no reader, Q-g2-8). Applied as
  `set_has_draw_offset`, the reading of its only reader.
  **Answered (provisional, D-W5-64, 2026-12-22):** as applied: the TNT
  box calls `ComponentFlags::set_has_draw_offset(true)`;
  `set_component_option_16` goes.

## 12. Checks

- [x] All 33 functions read in full; each once in §5.
- [x] Draws listed; no stops.
- [x] No function above 60 lines (the foot's update 50).
- [x] Declarations compile (scratch crate).
- [ ] Not checked: F34's merge (p); the foot's curve table (data); the
      reading of `func_800F0064` as "within the sphere" (4c's [D]).
