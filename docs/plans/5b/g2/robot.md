# Plan: `actors::enemies::robot` (from `ch/factory/robot.c`; decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `LEFT_BEHIND` → `Message::RELEASED` (2). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-2 (2026-12-22):** aligned to main as checked out in worker w7 (the names below are main's) and to 5b-1's checked API; the changes (old → new), the items main lacks (M1…) and the open points (PC-5b2-…) are in `claude-workspace/wave5/coord/plancheck/PC_5b-2.md`.

Read `minjo.md` §0 first (the group's pattern, flag views, messages).

## 1. Summary

Grunty Industries' robots: three kinds in one TU that work together.

- The **head** is a scanning turret. It sweeps its yaw left and right.
  When it sees the player it turns its head bone towards them and raises
  an alarm (a timer of a few seconds).
- The **controller** (the group) belongs to a head by variant. While the
  alarm runs it spawns **walkers** (by a deferred message to itself), up
  to a capacity read from its yaw. In the reward room (map 0x101) it
  counts six kills down, shows the counter and moves the reward
  collectible up or down.
- A **walker** rises out of the floor or is placed. It wanders inside
  its territory or chases the player. At close range it zaps the player
  with an electric arc (4d's `electric_zap`) with a flickering light. It
  dies in an explosion and leaves the controller's list.

5-0 K2: one module, three kinds, items with the kind's prefix (`head_`,
`walker_`, `controller_`). The partner links (+0x3C, Q-5-5) tie a head
to its controller, and a walker to its controller.

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. `h:`, `w:`, `c:` mark the kinds.
"List" is the controller's member list (T3).

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chfactoryrobot_entrypoint_0`, `chfactoryrobot_entrypoint_1`, `chfactoryrobot_entrypoint_2` | – | – | – | the descriptors (§6.1) |
| C2 | h `func_80800024`; first update | head local | the sweep's start state; the aim zeroed | – | – |
| C3 | h `func_80800058`; update | §6.2 | §6.2 | – | all 64 states |
| C4 | h `func_80800264`; C3 | `timer`, head local | the player seen (`noticeable_player_within`, `player_in_territory`): the alarm := its time, `reset_activity_radius`; the alarm sound's fade-in (`fade_in_loop_sound`) by the fade timer | – | – |
| C5 | h `func_80800360`; message | §6.3 | §6.3 | – | – |
| C6 | h `func_80800424`; C5 (`PRE_DRAW`) | head local | the head bone's pose from the aim (`bt_render` skeleton override); the model's bone matrices set from the instance's handle (`bt_render::model::settings::set_bone_matrices`, `func_800DF72C`; the handle lookup `func_800AE080` has no port item of its own: the services method `bone_list(id: BoneMatricesId) -> BoneListRef` as main's `ChunkIceEnv` names it, D-W5-64; the plan check); `standard_pre_draw` | – | – |
| C7 | h `func_80800508`; C5 | partner | `target_instance(controller id, variant)` → the controller; the partners both ways; the territory copied; `record_home` | – | no controller: nothing |
| C8 | h `func_808005D4`; C5 (`SHOT`) | – | the explosion: exploder settings, particles, `HitWorld::play_in_channel` (`func_8010D930`) | – | – |
| C9 | h `func_808006DC`; C3 | head local | the aim's yaw and pitch towards the player, clamped (±80, ±60 by constants), damped toward the target | – | – |
| C10 | w `func_808007C4`; first update | walker data, `Motion`, `alert`, `timer` | placed (the private view `placed` over main's `PresentationFlags::overlay_resident`, presentation bit 5, D-W5-56): state WANDER with the wander speed := `next_float_in` stored as `i16`; spawned: state RISE, the anchor raised by the rise height, `alert` cleared, `timer` 1 | **Draw:** one when placed | the wander speed's conversion is `as i16` of a value 100..200 (no wrap) |
| C11 | w `func_80800920`; update | §6.2 | §6.2 | **Draw:** C11's light colour (one per frame while the arc runs); C18's, C20's | all 64 states |
| C12 | w `func_80800DC4`; on remove | the two sources, the light | `stop_source` on both; the light removed, its handle cleared | – | – |
| C13 | w `func_80800E40`; message | §6.3 | §6.3 | – | – |
| C14 | w `func_80800FFC`; draw | arc timer, frame index, the light, `burning` (`BehaviourFlags::burning`, D-W5-61) | arc running and not suspended: the frame index := `next_int_in(0, 4)`; part selector 3 := that index while the arc runs, else 0; the tint saved (`tint_as`); burning: white tint; else a live light: its colour as the tint; `set_standard_draw`; the tint restored when changed | **Draw:** one while the arc runs | – |
| C15 | w `func_80801160`; C10, C11, C13, C16–C19 | §6.4 | §6.4 | as §6.4 | every state |
| C16 | w `func_80801278`; WANDER to WAIT | `Motion`, walker data, `chases` | the movement and perception step (§6.2) | **Draw:** the chase's length | **[D] asm-only in the mapping; returns 1 on every path:** the callers' tests are always true (planned: no result, the callers' bodies run unconditionally; Q-5b2-13) |
| C17 | w `func_8080183C`; C13 (`ACTIVATED`) | walker data | the two loop sources cleared; the light created (`LightId`), its colour; `acquire_route`; C30 (join) | – | – |
| C18 | w `func_80801954`; the head bone overrides in C14's model | walker data | the head bone's yaw from the smoothed yaws | – | – |
| C19 | w `func_80801A80`; WANDER | arc timer, chase flag, `timer` | arc running: false; driven: ran := `button_frames(0)` ≠ 0; else chasing: false, else ran := the timer's step; ran → C15(LOOK), arc timer 0, true | – | – |
| C20 | w `func_80801B3C`; WAIT | `timer` | driven: `button_frames(0)` ≠ 0, else false; that or the timer's step → C15(WANDER); returns the button's answer | – | – |
| C21 | w `func_80801BB0`; WANDER | arc timer, the light | arc running: true; driven and button 1 pressed: the light on, arc timer := `next_float_in`, true; else false | **Draw:** one | – |
| C22 | w `func_80801C50`; C13 (`ICE_CHUNKS`) | – | `set_pointer(Some(ReplyRef::IceChunks(RobotData::ice_chunks)))` (an `IceChunksRef`); reply 2 | – | – |
| C23 | w `func_80801C7C`; RISE end | anchor, wander speed | `random_point_in_territory_above(group − 1, …, the ground height + the lift)` into the anchor; wander speed := `next_float_in` as `i16` | **Draw:** one (and 4b's) | the territory group's −1 for group 0 is −1 (4b's domain) |
| C24 | c `func_80801D08`; first update | state, has reward | state 0 → state 1 (the territory word's field written directly); has reward := `current_map` is the reward room | – | – |
| C25 | c `func_80801D7C`; update | §6.2 | §6.2 | **Draw:** C25's spawn pauses | all 64 states |
| C26 | c `func_8080219C`; on remove | the texture animator | set: destroy it (`bt_render::sprite::frame_animator`), id := 0 | – | the id is a raw `u8` (O4: 0 means none, as the original tests) |
| C27 | c `func_808021D4`; C28 (`PRE_DRAW`) | – | `standard_pre_draw`; the model's animated texture: both frames from the animator | – | – |
| C28 | c `func_80802240`; message | §6.3 | §6.3 | – | – |
| C29 | c `func_808025D4`; C28 (`ACTIVATED`), C30 | controller data | §6.5 | – | the capacity clamp 1..4 of the yaw's integer |
| C30 | w `func_80802398`; C17 | list | suspended: false; `target_instance(controller id, variant)` false: false; the controller (partner) not set up (`kind_latch`): C29 on it, set up; the walker's marker appended; count + 1; true | – | **the list holds four:** a fifth member would write past it; the port panics "robot group full" (P1-11: a glitch candidate, §9's DEVIATIONS row). The ROM walk places no walker that joins a group (the only placed walkers, on map 0x162, have no controller), and the controller spawns only below its capacity (`P1-11_CHECKS.md` §2) |
| C31 | w `func_80802470`; C13, C15 | list, remaining | placed (`placed` over `overlay_resident`): false; no partner: false; killed and the controller has a reward: remaining − 1, at 0 §6.5's finale; partner := none; the walker's marker swap-removed from the list: true; not found: false | – | – |

Exceptions: **O9:** none. **O6:** C10, C23 store `i16` conversions
(the porter keeps the order).

## 3. State

| Original | Class | Becomes |
|---|---|---|
| head local block | game state | `RobotHead { sweep_yaw, fade_timer, aim_yaw, aim_pitch }` (the slots C2, C4, C9 use) |
| walker data block 0 (0x40) | game state | `RobotWalker` (T2) |
| walker local block | game state | `Motion` |
| controller data block 0 (0x18) | game state | `RobotGroup` (T3) |
| controller local +0x10 (actor +0x28) | game state | `RobotControllerLocal { texture_animator: u8 }` |
| lifecycle 20 (controller) | game state | `set_up` (private view over `kind_latch`; also the reward sound's once-flag in REWARD_RISE) |
| `D_80802928`, `D_80802970`, `D_808029B8`, their tables | initialised data | the descriptors' data |
| `D_80802890` (light colours), `D_80802A8C`, `D_80802A9C`, `D_80802AAC` (sounds), `D_80802AEC`, `D_80802AF4` (animator frames), the explosion and ice data | initialised data | `RobotData::{light_colours, rise_sound, hum_loop, arc_loop, reward_sound, texture_frames, …}` |

## 4. Types

Declarations: `workers/p5/g5b2/src/robot.rs` (compiled).

- **T1 `RobotHead`** (the local block): `sweep_yaw: f32`, `fade_timer:
  f32`, `aim_yaw: f32`, `aim_pitch: f32`, pad.
- **T2 `RobotWalker`** (0x40): `rise_from: ShortVec3` (+0; the ground y
  at +2), `wander_speed: i16` (+6), `hum: Option<SourceId>` (+8), `arc_sound:
  Option<SourceId>` (+9), `frame_index: i16` (+0xA), `smoothed_yaws: [f32;
  2]` (+0xC), `light: Option<LightId>` (+0x14), `zapped_by_driven: bool`
  (+0x18, a halfword, O1), `arc_cooldown: f32` (+0x1C), `arc_timer: f32`
  (+0x20), `wander_timer: f32` (+0x24), `animation_speed: f32` (+0x28),
  `heading: [f32; 2]` (+0x2C), `steer: SteerResult` (+0x34).
- **T3 `RobotGroup`** (0x18): `members: [Option<MarkerId>; 4]`, `count:
  u8` (+0x10), `capacity: u8`, `has_reward: bool`, `remaining: u8`,
  `just_reset: bool` (+0x14).
- **T4 states.** `head_state::{SWEEP_LEFT 1, SWEEP_RIGHT 2, PAUSE_LEFT 3,
  PAUSE_RIGHT 4, AIM 5}` (p); `walker_state::{RISE 1, WANDER 2, LOOK 3, …,
  WAIT 5, IDLE 6, DEAD 7}` (p: 3 and 4 by their animations);
  `controller_state::{WAIT 1, PAUSE 2, HEADLESS 3, REWARD_WAIT 4,
  REWARD_RISE 6, REWARD_FALL 7, WAVE_PAUSE 8, WAVE 9, DONE 10}`.
- **T5 data and constants:** `HEAD_ID`, `WALKER_ID`, `CONTROLLER_ID`,
  `REWARD_ROOM`, `REWARD_CATEGORY`, `REWARD_COUNT`, `COUNTER_ID`, the
  flags (finished, intro seen), the dialogs, the arc's numbers, the
  sweep's numbers, the spawn clearance.

## 5. Functions (ids F…)

`<W>` is `RobotWorld` (K3; adds `CollectiblesWorld` (D2), 4d's
`electric_zap`, the pods, and `TannoyWorld` for 5d-1's
`tannoy::announce(world)` (P1-07: the bundle `SoundWorld +
CutsceneWorld`)). Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chfactoryrobot_entrypoint_0`, `chfactoryrobot_entrypoint_1`, `chfactoryrobot_entrypoint_2` | `robot::{head_info, walker_info, controller_info}` (and `_entry`) | ported (3) | C1 |
| F2 | `func_80800024_chfactoryrobot` | `robot::head_first_update` | ported | C2 |
| F3 | `func_80800058_chfactoryrobot` | `robot::head_update` | ported | C3 |
| F4 | `func_80800264_chfactoryrobot` | `robot::head_watch` | ported | C4 |
| F5 | `func_80800360_chfactoryrobot` | `robot::head_on_message` | ported | C5 |
| F6 | `func_80800424_chfactoryrobot` | `robot::head_pose` | ported | C6 |
| F7 | `func_80800508_chfactoryrobot` | `robot::head_link_controller` | ported | C7 |
| F8 | `func_808005D4_chfactoryrobot` | `robot::head_explode` | ported | C8 |
| F9 | `func_808006DC_chfactoryrobot` | `robot::head_aim` | ported | C9 |
| F10 | `func_808007C4_chfactoryrobot` | `robot::walker_first_update` | ported | C10 |
| F11 | `func_80800920_chfactoryrobot` | `robot::walker_update` | ported | C11 |
| F12 | `func_80800DC4_chfactoryrobot` | `robot::walker_on_remove` | ported | C12 |
| F13 | `func_80800E40_chfactoryrobot` | `robot::walker_on_message` | ported | C13 |
| F14 | `func_80800FFC_chfactoryrobot` | `robot::walker_draw` | ported | C14 |
| F15 | `func_80801160_chfactoryrobot` | `robot::walker_enter_state` | ported | C15 |
| F16 | `func_80801278_chfactoryrobot` | `robot::walker_move` (no result: Q-5b2-13) | ported (from the assembly) | C16 |
| F17 | `func_8080183C_chfactoryrobot` | `robot::walker_activate` | ported | C17 |
| F18 | `func_80801954_chfactoryrobot` | `robot::walker_head_override` | ported | C18 |
| F19 | `func_80801A80_chfactoryrobot` | `robot::walker_wander_done -> bool` | ported | C19 |
| F20 | `func_80801B3C_chfactoryrobot` | `robot::walker_wait_done -> bool` | ported | C20 |
| F21 | `func_80801BB0_chfactoryrobot` | `robot::walker_arc_ready -> bool` | ported | C21 |
| F22 | `func_80801C50_chfactoryrobot` | `robot::walker_reply_ice_chunks -> i32` | ported | C22 |
| F23 | `func_80801C7C_chfactoryrobot` | `robot::walker_pick_wander_point` | ported | C23 |
| F24 | `func_80801D08_chfactoryrobot` | `robot::controller_first_update` | ported | C24 |
| F25 | `func_80801D7C_chfactoryrobot` | `robot::controller_update` | ported | C25 |
| F26 | `func_8080219C_chfactoryrobot` | `robot::controller_on_remove` | ported | C26 |
| F27 | `func_808021D4_chfactoryrobot` | `robot::controller_pre_draw` | ported | C27 |
| F28 | `func_80802240_chfactoryrobot` | `robot::controller_on_message` | ported | C28 |
| F29 | `func_808025D4_chfactoryrobot` | `robot::controller_reset` | ported | C29 |
| F30 | `func_80802398_chfactoryrobot` | `robot::join_group -> bool` | ported | C30 |
| F31 | `func_80802470_chfactoryrobot` | `robot::leave_group<W>(world, walker, killed: bool) -> bool` | ported | C31 |
| F32 | – | `robot::walker_arc` (the arc block before the walker's states) | helper (cut) | C11 |
| F33 | – | `robot::controller_wave` (the WAIT and WAVE spawn tests) | helper (cut) | C25 |

33 originals: 33 ported (F16 from the assembly where the decomp is
doubtful); two helpers cut.

## 6. The cut

### 6.1 The descriptors

| Kind | update | alt. | draw | remove | handlers | first update | message | data |
|---|---|---|---|---|---|---|---|---|
| head (0x3BD) | F3 | std | `draw_with_message_setup` | – | std | F2 | F5 | local `RobotHead` |
| walker (0x3BE) | F11 | std | F14 | F12 | std | F10 | F13 | block 0 `RobotWalker` (0x40) |
| controller (0x3BF) | F25 | std | `draw_with_message_setup` | F26 | – | F24 | F28 | block 0 `RobotGroup` (0x18) |

### 6.2 The updates

**Head** (F3): the sweep states turn the yaw between the two limits and
pause at each. AIM: F9. F4 every frame; the alarm's timer starts the
controller's waves.

**Walker** (F11). Nothing while suspended. First the two loop sources:
- the arc loop runs while the arc timer runs (`update_source_in_range`);
- the hum loop always runs, at the animation speed's pitch.

F32 next:
- step the arc cooldown; "arc done" := the arc timer's step;
- while the arc runs:
  - cooldown 0, the player touches the zap sphere (`player_touches_sphere`)
    and `send_interrupt(main, the zap)` (`func_800F7B9C`, the player's state machine; an `InterruptReply`) answers 2 → cooldown := the
    driven or the AI time; zapped by driven := driven; arc timer := its
    time; `electric_zap(actor, the player's anchor)`;
  - every frame the light's position and a drawn colour;
- else on "arc done": the light off.

The states:
- RISE: the position lerped from the rise point to the anchor by the
  timer. At the end: `kit::util::assign_territory_here`, `SteerResult::reset`,
  `acquire_route`, `record_home`, C15(WANDER), `alert` set.
- WANDER: F16; the rise sound; stopped → C15(LOOK), `timer` :=
  `next_float_in`, F23.
- LOOK: F16; F21; F19.
- 4: F16; the rise sound; stopped → C15(WAIT), `timer` := the driven or
  the AI range.
- WAIT: F16; F20.
- IDLE: nothing.

After the states: not driven, zapped by a driver, the arc idle and the
anchor within the arc reach → the light on, arc timer := `next_float_in`.

**F16** (the movement and perception step, from the assembly). It
starts and stops the chase:
- the player seen: the chase lock (`kit::chase`), a chase of a drawn
  2 to 4 seconds;
- it steers with `kit::route` toward the anchor (the wander point, or
  the player while chasing), with `turn_after_step` and the move.
The porter writes its contract from the assembly (Q-5b2-13).

**Controller** (F25). `push_out_of_sphere(main, position, …)` first. The
states:
- WAIT: no partner → `start_animation(HEADLESS)`. The head's alarm runs
  and not just reset:
  - `show_first_time_text`;
  - below capacity and no member within the spawn clearance (a cylinder
    around the controller; F33) → `defer_message` (spawns through
    `AFTER_LOOP`), `start_animation(PAUSE)`, `timer` := `next_float_in`.
- PAUSE: the timer runs out → WAIT.
- REWARD_WAIT: present, in the territory, and the main player's floor
  flags hold the reward plate bit →
  - `main_enter_pod_with_node_camera`, REWARD_RISE, `set_up` cleared,
    `timer` 1;
  - `tannoy::announce`, `start_dialog`.
- REWARD_RISE: the reward point moves up by `remap(timer)`
  (`CollectiblesWorld::move_collectible`, D2); below the sound time the reward sound once
  (`set_up` as the once-flag); the timer runs out → WAVE.
- REWARD_FALL: the point moves down; at the end DONE, the "finished"
  flag set.
- WAVE_PAUSE: `show_counter(COUNTER_ID, remaining)`; the timer runs out
  → WAVE.
- WAVE: `show_counter`; count below min(capacity, remaining) and not
  just reset → `defer_message`, WAVE_PAUSE, `timer` := `next_float_in`.

Every frame: just reset := false.

### 6.3 The message hooks

| Message | Head (F5) | Walker (F13) | Controller (F28) |
|---|---|---|---|
| `SHOT` | the partner's partner cleared; F8; `set_respawn_state(3)` | C15(DEAD) | – |
| `PRE_DRAW` | F6 | – | F27 |
| `RESPAWN_STATE` | argument 0 → F7 | argument 0 → `set_collidable(true)`, `set_handlers_enabled(true)` | – |
| `ACTIVATED` | F7 | F17 | F29 |
| `TOUCHED` | – | arc cooldown := the driven or AI time; zapped by driven := driven | – |
| `EXPLODED` | – | section 3 := 0, impact sound; `set_respawn_state(3)` else delete | – |
| `REMOVING_ALL` | – | F31(false) | – |
| `RELEASED` (0x02; sender: Bottles' revenge, §0.4 of `minjo.md`) | – | not refreshed → `set_respawn_state(1)` | – |
| `ICE_CHUNKS` | – | F22 | – |
| `AFTER_LOOP` | – | – | `spawn_at_point(WALKER_ID, position, 0)`; spawned: its variant := the controller's |
| `DIALOG_ENDED` | – | – | `main_release_pod` |
| `RESOURCES_ACQUIRED` | – | – | the texture animator created; its mode, speed, frames |
| `RESOURCES_RELEASED` | – | – | the animator destroyed, id 0 |

### 6.4 The walker's `enter_state` (C15)

`play_animation(state)` first, then by the state:
- DEAD: F31(true), `alert` cleared, the death particles,
  `HitWorld::play_in_channel` (the pooled sound, `func_8010D930`), `explode` with its options;
- the wander states: their timers and speeds (from the C).

### 6.5 The controller's reset and finale

**Reset (F29).** With a reward:
- `reset_activity_radius(true)`, remaining := 6;
- the state := finished ? DONE : REWARD_WAIT;
- the reward placed above the controller.

Without a reward and no head of its variant: HEADLESS, `set_active(false)`.

Then: capacity := `clamp(yaw as i32, 1, 4)`, count := 0, just reset :=
true, the list cleared. With a reward, the intro flag clear and the
entrance's number 3 → `main_enter_pod_with_node_camera`, and the intro
flag set.

**Finale (F31).** The last kill:
- `main_enter_pod_with_node_camera` on the controller;
- the controller to REWARD_FALL, `set_up` cleared, `timer` 1;
- the jingle (`bt_audio::music::tracks`' `start_track_at`, `func_800FC660`: a services method);
- `start_dialog` (the finale dialog).

## 7. Idioms

- The texture animator's id and the light are handles of `bt_render`.
  `Option<LightId>`; the animator's raw `u8` stays (C26).
- A walker reaches its controller through the partner link only;
  `target_instance` sets it.
- Spawning through `AFTER_LOOP` is a deferred message the controller
  sends itself; the walker spawns there.

## 8. Names

| Original | Name |
|---|---|
| `RobotData_80800920` +0x18 | **zapped by driven** |
| +0x1C, +0x20 | **arc cooldown**, **arc timer** |
| controller +0x10..+0x14 | **count**, **capacity**, **has reward**, **remaining**, **just reset** |
| `FactoryRobotFlags1436::initialized` | the controller's **set up** (`kind_latch`) |
| `unk78_5` (walker) | presentation bit 5: **placed** in this kind, a private view over main's `overlay_resident` (D-W5-56) |
| actors 0x3BD, 0x3BE, 0x3BF | **head**, **walker**, **controller** (p: the in-game name is not confirmed) |

## 9. For the specification and the adapter

- **State:** the three kinds' blocks; partners; the light; the sources;
  the animator id; lifecycle 20, 24, 29; presentation 2, 5; behaviour
  24; the progress flags.
- **Cases:**
  - the controller with and without a reward and with and without a
    head, every state;
  - a join over capacity (the panic "robot group full");
  - the last kill;
  - the walker's arc against a driven and an AI walker.
- **Draws:** C10, C11, C14, C16, C21, C23, C25.
- **Assembly:** F16 (Q-5b2-13).
- **DEVIATIONS row (the unit adds; P1-11, Q-5b2-14), a glitch
  candidate:** F30's join into a full list panics "robot group full"
  where the console writes a fifth member past the four-word list. Not
  placed: no map places a walker that joins a group, and the
  controller's own spawns stay below the capacity (`P1-11_CHECKS.md` §2;
  a double join of one walker was not traced).

## 10. Considered and rejected

- **Three modules:** the kinds share the list functions (F30, F31), the
  data and the partner protocol. 5-0 K2's multi-kind module with
  prefixes.
- **`Vec<MarkerId>` for the list:** the list is four slots plus a count.
  The overflow is the original's, and the panic names it.

## 11. Open questions

- **Q-5b2-13. `func_80801278` always returns 1** (the mapping's
  asm_review): the callers' tests are dead. Planned: no result. The
  porter ports the body from the assembly and confirms that no path
  returns 0.
  **Answered (2026-12-12, P2-10):** as planned [D]: the porter reads
  the assembly in `oracle_build/us`; F16 has no result while no path
  returns 0.
- **Q-5b2-14. A group over capacity** (C30): placed walkers join
  without the capacity test, so a fifth member is possible. Planned as
  the O5 panic; the author decides whether a full list should refuse
  instead.
  **Answered (2026-12-12, P1-11):** panic "robot group full" with a
  DEVIATIONS row marked as a glitch candidate (§9): the placement walk
  shows no group over four (`P1-11_CHECKS.md` §2); no refusal.

## 12. Checks

- [x] All 33 functions read (F16 as the decomp has it; the mapping's
      review gives its contract); each once in §5.
- [x] Draws listed; no stops; O1, O4, O5, O6 cited.
- [x] F11, F25 cut with F32, F33; F16 (142 lines in the decomp) is one
      step from the assembly: the porter cuts it by its parts (sense,
      chase, steer).
- [x] Declarations compile (scratch crate).
- [ ] Not checked: F16 against the assembly; the head's sweep states'
      names (p) and the walker's states 3 and 4.
