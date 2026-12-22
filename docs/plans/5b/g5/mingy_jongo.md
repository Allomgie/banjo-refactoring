# Plan: `actors::bosses::mingy_jongo` (from `ch/evilmumbo.c`, target 1; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-5 (2026-12-22):** names aligned to main at `3c78a01` (record `claude-workspace/wave5/coord/plancheck/PC_5b-5.md` §4): `MingyPlayerWorld`'s stand-ins → main's player, control-mask, UI and dialog items (§2, §6, N3), `Message::DIALOG_AIM_YOURSELF` (0x52) and `Message::DIALOG_FRAME_SHOT` (0x57), `drawn_this_frame`, `map_segment_hit`, `prop_search::props_with_id`, `play_packed_positional_sound`, `play_positional_sound_later` (the "quake"), the pod and dialog-camera items, the narrow services (§5), the spawned ids into `bt_game_content::actor_ids`. Missing on main: territory bit 22's accessor (M4) and the messages 0x1C, 0x9F (M5); `impl KindState for Motion` comes with 5b-1 U1 (M1). PC_5b-5 §5, §7.

Read with `klungo.md` §0 (the group's shared part). The TU's other
three kinds are `mingy_jongo_parts.md`.

## 1. Summary

Mingy Jongo (kind 0x37C), the Cloud Cuckooland boss disguised as
Mumbo. He waits in Mumbo's skull; a player who can talk face to face
starts the intro scene: he greets, his disguise peels off (a frame
count in presentation bits), he unmasks and transforms into the robot,
and the arena prop rises. The fight: he turns to the sensed player and
casts homing spells (`AFTER_LOOP`: spell 0x37D from his hand, a flash
0x380, the arena prop 0x37E once), pauses, vanishes and reappears at
another spawn point (props 0x226). Each shot in a vulnerable state
breaks off a part (eight; the exploder flings it, `EXPLODED` chooses the
pieces); below five parts he casts faster. At zero he is beaten, drops
the jiggy 0x47 (not in replay), explodes and leaves; in replay the
session's entry is left. A retry (flag 0x408) starts at the arena with
a line.

One K2 module with two cooperating state machines: the **state**
(territory bits 15..10, 21 values) and the **scene step** (`scene`, 11
values: the camera and dialog side).

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chevilmumbo_entrypoint_0` | – | – | – | the descriptor (update F22, alt. `follow_path`, draw `func_801018A4`, remove F23, handlers, first update F24, spawn, message F25) |
| C2 | `func_80800000`; F3, F22 | camera mode | mode `FORCED` and the main player not in class 2 (`in_class_2`, `func_800F6C88`): `set_player_camera_target(main, position + 100 up, 0.25)` false → mode `PLAYER`, F3 | – | – |
| C3 | `func_808000BC`; F25, F10 | camera mode | 1, 2 → F4, then as 0, 3: mode `FORCED`, `force_camera(main, 20)`; then F2 | – | the C falls through from 1, 2 (kept) |
| C4 | `func_80800098` | – | `leave_pod()` (main's `main_leave_pod(keep_view) -> i32`) | – | **[D]**: `leave_pod`'s argument missing; no return (Q-5b5-5) |
| C5 | `func_80800144`; F25, F22, F13 | camera mode | 3 → `clear_forced_camera(main)`, then 0 → `enter_pod(marker, 3, 0)` (main's `main_enter_pod(target, PodOwner, PodFlags) -> bool`), then 1 → `main_set_pod_camera_kind(1)`, mode `DIALOG`, `dialog::camera::aim_at(marker)`, `dialog::camera::place_at_player`, then 2 → `main_set_dialog_shot(shot, variant)` (main takes two words; the porter checks the second against the call) | – | falls through in order (kept); others nothing |
| C6 | `func_808001F4`; F10, F13, F25 | camera mode | 0, or 3 after `clear_forced_camera`: `enter_pod(marker, 3, flags)`; 0, 2, 3: mode `NODE`; 0..3: `main_start_node_camera(track, node, flags)` | – | **the C passes its fourth argument as the track** (all callers 0: `None`) |
| C7 | `func_80800290`; F10, F13, F25 | camera mode | 3 → `clear_forced_camera`; 1, 2 → F4; mode `PLAYER` | – | – |
| C8 | `func_80800300`; F13 (2) | – | 4c's drone walk on the main player: `main_player_reset_drone_walk`, the two option bytes (`main_player_set_drone_byte_04`, `_05`), the arrival callback `main_player_set_drone_on_arrival(Some(forward_player_notice), marker)` (`func_8010D5DC`), `main_player_walk_to(the ROM point, pace 200)` | – | **[D]**: 200 passed as bits; callback stub |
| C9 | `func_80800354`; many | talking | `start_dialog_without_choice(text, 0x46 for 0xCEB else 7, Some(position), marker, no close hook, no page hook, options)` (`func_800C05B8`); options 0 → 0x77 revealed, else 0x10; `talking` := 1 | – | Q-5b5-13 (the raw dialog call) |
| C10 | `func_808003DC`; F22, F25 | scene, health, retry | §6.3 | – | – |
| C11 | `func_80800670`; F13 (12) | position | draws spawn points (`next_int_in(0, count)`) until one differs from the position and lies ≥ 250 from the target; position := it | **stop** when no spawn point qualifies (endless loop; O9): the port panics "mingy jongo: no spawn point qualifies" when no point meets the test (checked over the points without drawing, so the draws stay the C's whenever one qualifies) (P1-12, a glitch candidate; Q-5b5-16) | count 0 draws index 0 |
| C12 | `func_80800774`; F13, F24 | model, revealed | `set_model_keeping_animation(0x816, the marker's +0x16)`; `revealed` := 1; `set_presets(0x77)` | – | – |
| C13 | `func_808007C4`; everywhere | state, parts, timer, bits | §6.4 | – | – |
| C14 | `func_80800C50`; F25 (`SHOT`) | parts, `parts_lost`, health, last part | §6.5 | – | `next_unit() != 0` as the coin (two draws possible) |
| C15 | `func_80800E50`; F22 | yaw | the difference to the target yaw beyond ±3 → yaw += 0.1·d, `false`; else `true` | – | – |
| C16 | `func_80800ECC`; F10, F14, F25 | ids 8..0 | health < 5: the spell count stays (4 if 0); else 4; then `TURNING` (true) or `CASTING` | – | – |
| C17 | `func_80800F60`; F19 | point, rotation | `map_segment_hit(point ± 50)` (`func_800BEF00`): a hit → point y := the lower end (**not the hit**), `slope_pitch_and_roll(rotation, hit, yaw, 1)` | – | the C sets the lower end (kept) |
| C18 | `func_80800FF8`; F22 (16) | vertical speed | `drawn_point(12)`; `run_script`; `set_velocity_cone((i32) yaw…)`; spawn 8; target pitch += step; `chance(0.2)` → step negated | – | the yaw's conversion |
| C19 | `func_808010C4`; F22 (16) | – | `drawn_point(12)`; F17; a decal script with `(i16)` angles; one particle; a one-shot | – | the angle conversions |
| C20 | `func_808011B8`; F21 | – | `create_from_script(position, 1)` | – | **[D]**: takes the actor as an integer |
| C21 | `func_808011F4`; F22 (10, 12) | – | `add(4)`; a point at timer·720° by 30; `run_script`; spawn 4; `chance(0.4)` → F20 | – | – |
| C22 | `func_8080129C`; update | all | §6.2 | – | all 64 states |
| C23 | `func_808023E8`; on remove | – | an expression → `release_expression(slot 1)` | – | – |
| C24 | `func_8080241C`; first update | block 0, position, scale, flags | §6.1 | – | – |
| C25 | `func_80802618`; message | – | §6.6 | – | default 0; handled 1; `SHOT_END` 4/3 |

Exceptions: O9 on C11; [D] on C4, C8, C20 (Q-5b5-5).

## 3. State

| Original | Class | Becomes |
|---|---|---|
| data block 0 (0x97 bytes) | game state | `MingyJongo` (T1, R-block) |
| local block words 0..4 | game state | `MingyLocal` (T2, R-local) |
| data block 1 | game state | 4a g1's expression (slot 1, model 16) |
| ids 8..0 | game state | the peel's frame count (3) and the spells left (8, 16): 5-0's `kind_value` (**wraps** as nine bits: the decrement in 8 from 0 gives 511) |
| lifecycle 20, 19, 16 | game state | `revealed` (`kind_latch`), `retry_flag` (D1), `visible` (4a) |
| behaviour 30, 29; 3..0 | game state | `talking`, `steps_sound`: private views over main's `talk_latched` (bit 30, a framework bit, D-W5-8) and `kind_behaviour_bit_29` (Q-5b5-14); the draw mode (`draw::set_draw_mode`) |
| presentation 23..20; 13..12, 11..9 | game state | `parts_lost` over main's `kind_index`; the peel: private views over main's `blink_state` (13..12) and `blink_step` (11..9) (Q-5b5-14) |
| territory 22 | game state | set at the reveal: a neutral accessor by position (Q-5b5-14); **missing on main** (PC_5b-5 M4: `TerritoryFlags::territory_bit_22` / setter, added by this unit) |
| timer (+0x58), target yaw/pitch, alpha | game state | the framework's fields |
| positions, framings, sounds, step times, scripts, the exploder lists | initialised data | `MingyData` (K6) |

## 4. Types

Declarations: `workers/p5/g5b5/src/mingy_jongo.rs` (compiled).

- **T1 `MingyJongo`**: `spawn_points: [Vec3; 10]`, `hand` (+0x78),
  `parts: [PartShown; 10]` (+0x84, O2: passed on as part selectors),
  `staff_glow`, `disguise_shown` (O1), `scene: Scene` (O2), `spawn_count`,
  `health_shown` (O1), `health: u8`, `last_part: LostPart` (O2: 0..8),
  `camera: CameraMode` (O2), `retry` (O1).
- **T2 `MingyLocal`**: `target`, `vertical_speed`, `drop_to`.
- **T3 `MingyViews`**: the private names of the bits (§3).
- `PartShown::{HIDDEN, SHOWN, BROKEN, STUMP}`, `Scene::{…}` (§8),
  `CameraMode::{PLAYER, NODE, DIALOG, FORCED}`; `state::*` (21).
- `MingyData`: the arena centre, the home and walk points, the dialog
  framing and position, the sounds, the step times.

## 5. Functions (ids F…)

`<W>` is the narrow `MingyServices: ActorWorld + ContentWorld` (5-0
§3.5, amendment 2026-12-20; rule 19a for direct calls), shared with
`mingy_jongo_parts.md`'s kinds or one per module; what it reaches is the
stand-ins' list `BossWorld` + `SessionWorld` + `DialogCameraWorld` +
`MingyPlayerWorld` (now main's items, §2, §6) + `MingyViews` (private
views over main's flag accessors, not a world trait). F*n* ↔ C*n*.

| Id | Original | Rust item | Kind |
|---|---|---|---|
| F1 | `chevilmumbo_entrypoint_0` | `info` | ported |
| F2 | `func_80800000` | `track_forced_camera` | ported |
| F3 | `func_808000BC` | `force_player_camera` | ported |
| F4 | `func_80800098` | `leave_pod` | ported |
| F5 | `func_80800144` | `frame_for_dialog(world, actor, Shot)` | ported (**own**, Q-5b5-2) |
| F6 | `func_808001F4` | `start_node_shot(world, actor, node, flags, track)` | ported (own) |
| F7 | `func_80800290` | `end_camera` | ported (own) |
| F8 | `func_80800300` | `walk_player_in` | ported |
| F9 | `func_80800354` | `say(world, actor, text, options)` | ported |
| F10 | `func_808003DC` | `set_scene(world, actor, Scene)` | ported (helper `leave_scene`) |
| F11 | `func_80800670` | `move_to_spawn_point` | ported |
| F12 | `func_80800774` | `reveal` | ported |
| F13 | `func_808007C4` | `enter_state` | ported (helper `leave_state`) |
| F14 | `func_80800C50` | `lose_part` | ported |
| F15 | `func_80800E50` | `turn_to_target -> bool` | ported |
| F16 | `func_80800ECC` | `start_casting(world, actor, turn_first: bool)` | ported |
| F17 | `func_80800F60` | `settle_on_floor(world, actor, &mut point, &mut rotation)` | ported (I16 out-parameters) |
| F18 | `func_80800FF8` | `sparks` | ported |
| F19 | `func_808010C4` | `scorch` | ported |
| F20 | `func_808011B8` | `puff` | ported |
| F21 | `func_808011F4` | `swirl` | ported |
| F22 | `func_8080129C` | `update` | ported (helpers §6.2) |
| F23 | `func_808023E8` | `on_remove` | ported |
| F24 | `func_8080241C` | `first_update` | ported |
| F25 | `func_80802618` | `on_message` | ported (helpers §6.6) |

25 originals, all ported; none merged, deferred or dropped.

## 6. The cut

One file `actors/bosses/mingy_jongo.rs` (the TU's other kinds are
submodules, `mingy_jongo_parts.md`).

### 6.1 The first update (F24)

Position := home; jiggy 0x47 collected (`CollectiblesWorld::is_spawned`), no cutscene (`ending_cutscene_runs`), no replay (`in_replay_mode`) →
`show_map_intro_text(true)`, delete. Else: spawn points from
`prop_search::props_with_id(0x226, at most 10)` (`_gccubesearch_entrypoint_9`; the props'
short positions as floats); scale 0.5; the parts' start values; the
expression (slot 1, model 16); not in a cutscene → `defer_message(0)`;
flags 0xA32, 0xA33 cleared; health 8; bar hidden; `retry_flag` := flag
0x408. In a cutscene → `IN_CUTSCENE`; flag 0x408 → F12, `RETRY_WAIT`,
`retry`, position := the arena centre; else `IDLE`.

### 6.2 The update (F22)

`drawn_this_frame` → `hand` := `drawn_point(11 or 10 by part 1)`; the player
sense: a state and not transformation 0x11 → `target` := its position;
target yaw := yaw to the target; `main_player_push_out_of_cylinder` (4c,
`func_8008FB10`, by the scale); the expression update. Then one helper
per group, a `match` with a do-nothing arm:

- **`update_disguise`** (1–6, 17): 1 and 2 keep draw mode 2 and the
  disguise; cues at 0.3 or 0.7; 1: scene 0 and `main_player_has_transformation_in(1)` and
  `can_talk_face_to_face(position, yaw, 500, 90, 6)` → `GREETING`; 2:
  scene `INTRO` and passed 0.999 → scene 0, draw mode 1, peel (frame 3,
  direction 3), ids 0, territory bit 22 → `PEELING`; 3: the cue at 0.2;
  the ids count to 100 setting the frame (3, 2, 1, 0 by 20s, then
  direction 1); afterwards random direction changes (`chance(0.3)` with
  frame < 3, else `chance(0.05)` with frame > 0); passed 0.999 → draw
  mode 1, F9(0x11DF), F5(3, 1), `UNMASKED`; 5: stopped → disguise off,
  `ROBOT_INTRO`, position := the arena centre; else cues at 0.87, 0.76
  or the step times; 6: passed 0.79 → staff glow; `chance(0.2)` toggles
  part 9 (1/2); stopped → `unlock_frontend_entry(0x2B)`, flag 0x408,
  `CASTING`; else the step cue; 17: not talking, the sensed player at
  height ≥ −70, `main_player_can_talk_on_button(1, 0)`, `main_player_stable` →
  theme 1, `main_player_set_control_lock_at(1, …)`, F6(0xB, 0x20), F9(0x11E2), flag 0xA33.
- **`update_battle`** (7–14, 19): 7: F15; scene `CASTING_SHOT` → steps
  off, F15 done → scene 0, `CASTING`; else steps on, passed 0.999 →
  scene `CASTING_SHOT`; 8: at 0.25 `defer_message(2)`, at 0.52
  `defer_message(1)` and the cast cue, at 0.3 the other cue
  (**`cast_cue`**: the packed word with a random pitch and volume,
  `play_packed_positional_sound`); stopped → not a retry: scene
  `BATTLE_LINE`, `IN_SCENE`; else spells left → `PAUSING`, none →
  `RESTING`; then F15; 13: by the scene (2: flag 0x6AD clear → scene
  `REVEAL_LINE`; 6: flag 0xA33 → scene `RETRY_LINE`); 9: scene 0, the
  timer counts down, then `CASTING` (health ≥ 5) or `VANISHING`; F15;
  19: the same, both ways `VANISHING` (the C's identical branches); 10:
  timer += dt, stopped → `HIDDEN`, alpha 0; else alpha :=
  `(i32) remap(timer, 0.66, 0.95, 255, 0)`, the cue at 0.19; timer <
  0.95 → F21; 11: timer += dt ≥ 1 → `APPEARING`; 12: stopped →
  `set_alpha_clamped(255)`, F16(false); else alpha := remap(0, 0.8 → 0,
  255); timer < 0.75 → F21; 14: falls by `vertical_speed` (gravity
  2500) to `drop_to.y`; landed and stopped → `replace_progress_flag(0x423,
  true)` was clear → `ARENA_SCENE`, else `VANISHING`.
- **`update_defeat`** (15, 16, 18): 18 and 15 the cues; 16 by the scene:
  0 → the loop between 0.25 and 0.6, at 0.6 `explode(position, 0)`,
  `drawn_this_frame` → past 0.38 every other frame (`masked(1)`) F18, at 0.9
  F19; at 0.8 theme 0; timer −= dt; stopped and timer ≤ 0 → scene
  `DEFEATED`; 7 → flag 0xA32 clear → scene `LEAVE`. 16 falls into 20
  (nothing).
- **`walk_sounds`** (after the states): by the animation id (0x36E,
  0x480, 0x36C) the step cues (0x36E only with `steps_sound`).
- Tail: state ≥ 7 and peel frame 3 → part 9 := 2; `health_shown` →
  `ui::show_counter(0xFB, health, 0)` (`func_800D2498`); F2.

### 6.3 The scene step (F10)

**`leave_scene`** by the old step (1: `set_main_player_control_lock(0)`; 4:
`set_look_limits(60, 0)`; 8: the main player's `ControlMaskStack::pop`, theme 10, F16(true)),
then the new step stored and entered: 1 `main_player_set_control_lock_at(2, …)`,
the main player's `ControlMaskStack::push(0x3F)`, F6(7, 0x20); 10 F9(0x11E0); 6 flag 0xA33, not
`retry` → F6(1, 0x20); 8 F9(0x11E3); 4 collidable off, no replay → the
jiggy (`spawn_collectible(0x47, …, marker)`), F6(15, 0x20), timer 2;
replay → F10(`EXPLOSION`); 9 F6(9, 0x20), `explode(position − 100 up,
3)`; 5 replay → `leave_replay_entry`; else F7, `set_main_player_control_lock(0)`;
delete; 7 flag 0xA32, F6(3, 0x20).

### 6.4 Entering a state (F13)

**`leave_state`** by the old state (6: F12, ids 0,
`show_intro_text(0x18B9, 8, 1, 0)`, theme 1; 4, 9, 19: steps off; 12:
class 1; 11: collidable on, visible); `play_animation(state)`; then by
the new state: 21 the parts, position := the arena centre, F12, steps
on; 2 F8; 1 look limits 0, 0; 5 F6(5, 0x20); 4, 7, 13 steps on; 8 the
cast cue, ids − 1 (**wraps**); 10 class 2, timer 0.677, duration 0.75,
a cue; 9 timer 0 or 0.5 by the health; 19 timer 2 or 3, steps off; 14
`drop_to` := position, vertical speed 500, one of two cues
(`chance(0.5)`); 18 F6(0xD, 0x30), F9(0x11E5); 12 a cue, F11, yaw to the
target, duration 0.75; 11 timer 0, collidable off, not visible; 15 a
cue, `main_player_set_control_lock_at(2, …)`, bar hidden, F5(3, 1), F9(0x11E1), target
pitch := yaw, `vertical_speed` := 4.5; 16 a cue, timer 7; 20 a camera →
F7; theme 0.

### 6.5 Losing a part (F14)

`parts_lost` + 1, health − 1; by the count 1..8 the parts set broken or
stumped and `last_part` (1, 2 and 3, 6 by `next_unit() != 0` or the
other side; the same pairs again at 3 and 6 by which one is already
broken); health > 0 → `PART_LOST` and `explode(position, 3)`; else
`BEATEN`. Counts beyond 8 change nothing but the state.

### 6.6 The message hook (F25)

`PLAYER_NOTICE` → F10(`INTRO`); `PLAYER_DIED` → no replay: reply 0;
else F9(0xCEB); `PARTY_DEFEATED` → `STOPPED`; `DIALOG_ENDED` →
**`dialog_ended`** (0x11DF → `TRANSFORMING`; 0x11E2 → bar shown, F16(true),
`set_main_player_control_lock(0)`, theme 10, F3; 0x11E0 → `retry_flag`, bar shown,
F10(`ARENA_RAISED`); 0x11E1 → F5(2, 1), F10(0), `EXPLODING`, F6(0x11,
0x20); 0x11E3 → `reset_main_camera`, F10(0), F3; 0x11E5 → F3,
`VANISHING`; 0xCEB → answer 1 `restart_replay_entry`, else
`leave_replay_entry`), then `talking` := 0; `SHOT_END` → 1: F5(3, 1),
reply 4; 3: F7, 4; 0xF: F10(`EXPLOSION`), 4; 9: F10(`ARENA_LOWERED`), 4;
others 3; `DIALOG_AIM_YOURSELF` → `set_shot_scaled(framing, scale)`, state < 5
→ `set_shot_position(the ROM point)`; `DIALOG_FRAME_SHOT` →
`dialog_camera_takes(shot)` → F5(shot) (**reply 1 either way**,
Q-5b5-2); `SHOT` → 7, 8, 9, 19: F14; 10 with timer < 0.75, 12 with
timer > 0.25: F14; `AFTER_LOOP` → **`spawn_helper`**: 2 with `drawn_this_frame`:
the flash 0x380 at Mingy (`spawn_at_actor`), its partner := his marker;
1: the spell 0x37D at `hand` (`drawn_this_frame`) or position + 100 up, partner;
0: the arena prop 0x37E at the origin, partner (the C writes through
each result unchecked; `None` panics "mingy jongo: flash spawn failed",
"mingy jongo: spell spawn failed", "mingy jongo: arena prop spawn
failed", a guard never hit: P1-11 as for Q-5b2-12, §9); the three ids
are constants in `bt_game_content::actor_ids` (5-0 §4.3), added by this
unit; `EXPLODED` → **`configure_exploder`** (the exploder is the
reply pointer's actor; visible; by `last_part` 0..8 the sections, speeds,
bounces, dust, model, sounds; 7 sets `last_part` 8, 8 also a delayed positional sound,
`cutscene::play_positional_sound_later` (`func_800C9C70`; the planner's
"quake"), and not visible); `PRE_DRAW` → **`prepare_draw`**
(clear the part selectors, `standard_pre_draw`; revealed: selector 0x21
:= peel frame + 1 and the ten parts, 0x16 := 1; else the disguise's
selectors 5, 6 and 4).

## 7. Idioms

- **Two state machines call each other** (F10 ↔ F13, F16): keep the call
  order; the scene step is not a sub-state of the state.
- **The camera helpers fall through their `switch`** (F3, F5, F6): one
  arm per entry point, each continuing with the next; write the chain as
  explicit calls in order.
- **F11 can loop forever** (O9): keep the loop, the stop is the input;
  the port panics before it when no point qualifies (P1-12, C11).
- **The spells left wrap in nine bits** (F13 state 8 from 0).

## 8. Names (ids N…)

- N1 states: 1 `IDLE`, 2 `GREETING`, 3 `PEELING`, 4 `UNMASKED`, 5
  `TRANSFORMING`, 6 `ROBOT_INTRO`, 7 `TURNING`, 8 `CASTING`, 9
  `PAUSING`, 10 `VANISHING`, 11 `HIDDEN`, 12 `APPEARING`, 13
  `IN_SCENE`, 14 `PART_LOST`, 15 `BEATEN`, 16 `EXPLODING`, 17
  `RETRY_WAIT`, 18 `ARENA_SCENE`, 19 `RESTING`, 20 `STOPPED`, 21
  `IN_CUTSCENE` (p).
- N2 scenes: 0 `NONE`, 1 `INTRO`, 2 `BATTLE_LINE`, 3 `CASTING_SHOT`, 4
  `DEFEATED`, 5 `LEAVE`, 6 `ARENA_RAISED`, 7 `ARENA_LOWERED`, 8
  `RETRY_LINE`, 9 `EXPLOSION`, 10 `REVEAL_LINE` (p).
- N3 the views of T3 (p); `MingyPlayerWorld`'s stand-in names are main's
  items (plan check 5b-5; Q-5b5-13: the owners' names win):
  `boss_intro_ready` → `main_player_has_transformation_in`,
  `player_ready_for_retry` → `main_player_stable`, `end_boss_mode` →
  `set_main_player_control_lock`, `start_boss_mode` →
  `main_player_set_control_lock_at`, `player_on_ground` →
  `main_player_can_talk_on_button`, `release_player` / `hold_player` →
  `ControlMaskStack::pop` / `push`, `show_boss_health` →
  `ui::show_counter`, `start_dialog_raw` →
  `dialog::start_dialog_without_choice`, `push_main_player_out` →
  `main_player_push_out_of_cylinder`, the drone walk →
  `main_player_reset_drone_walk`, `main_player_set_drone_byte_04`,
  `main_player_set_drone_on_arrival`, `main_player_set_drone_byte_05`,
  `main_player_walk_to`.

## 9. For the specification and the adapter

- The adapter maps block 0 (bytes as the C), the local words, the ids
  bits, the named flag bits.
- Stop point: F11 with no qualifying spawn point (the input: fewer than
  two props far enough from the target). **DEVIATIONS row (P1-12, a
  glitch candidate; Q-5b5-16):** "mingy jongo: no spawn point
  qualifies" where the console loops forever.
- **DEVIATIONS row (P1-11 as for Q-5b2-12):** the three spawns of the
  `AFTER_LOOP` helper panic on `None` where the console writes through
  null; unreachable while the descriptors have the standard
  constructor (`P1-11_CHECKS.md` §1). Guards never hit.
- Callback stubs: the drone walk's arrival callback, the pre-draw.
- The [D] items of C4, C8, C20 are compared on the assembly.

## 10. Considered and rejected

- **Merging the camera helpers into 5c-5's `dialog_shot`**: a fourth
  mode (the forced player camera), other pod owners and a constant reply
  (Q-5b5-2).
- **One state machine**: the scene step is stored separately and
  compared by the oracle.

## 11. Open questions (ids Q…)

- **Q-5b5-13 (demand against 4c, 4d L4, 4b). Callees without a Rust
  name:** `func_80090178`, `func_80090248`, `func_80090708`,
  `func_80090734`, `func_8008FA60`, `func_800F4CC0`, `func_800F4CEC`
  (the main player in a boss fight), `func_800D2498` (the boss's health
  bar), `func_800C05B8` (the raw dialog start), `func_8008FB10` (push
  the main player out), and the drone walk's lower functions
  `func_8008F8B0`…`F990` (4c lists only their facades). Planned with the
  stand-in names of `MingyPlayerWorld` (provisional).
  **Answered (2026-12-12, P2-28):** as planned: the stand-in names go
  into the owners' blocks (4c, 4d L4, 4b) as (P) (wave-4 change, part
  A's work item); the owners' names win at port time.
- **Q-5b5-14 (against 4a §4.2). Bits without an owner's view:**
  behaviour bit 29 (`steps_sound`), presentation 13..12 and 11..9 (the
  peel), territory bit 22 (4a: a constructor option, R-bit, which Mingy
  sets); behaviour bit 30 (4a: a constructor option read by the
  resource set-up; 5-0's neutral accessor for the kinds) is `talking`
  here. Recommendation: 5-0's neutral accessors for 29, 13..9 and 22,
  private names here; planned so.
  **Answered (2026-12-12, P1-17):** neutral accessors by position in
  4a's flag table (behaviour 29, 30; presentation 13..12, 11..9;
  territory 22 in P1-17's merged list); Mingy wraps them in private
  views.
- **Q-5b5-16. F11's endless loop** (O9). Recommendation as planned.
  **Answered (2026-12-12, P1-12):** panic with a unique message ("mingy
  jongo: no spawn point qualifies") and a DEVIATIONS row marked as a
  glitch candidate (§9).

## 12. Checks

- [x] 25 functions; contract rows; [D], wraps, stop named.
- [x] Declarations compiled.
- [x] The camera helpers compared with 5c-5's (they differ).
- [ ] Not checked: the [D] items' assembly; the exploder lists' values
  (R-1.10); the exact options of `func_800C9C70` (4b's owner).
