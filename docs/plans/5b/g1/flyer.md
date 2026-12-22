# Plan: `actors::enemies::ai::flyer` (from `su/coaster/fly.c`, `su/coaster/flydata.c`; decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `WOKEN` → `Message::POSSESSED` (1); `LEFT_BEHIND` → `Message::RELEASED` (2) (the message constants only; a state-change reason `WOKEN` stays). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-1 (2026-12-22):** the callees, messages, flag accessors and module paths are aligned with main (`main` at `3c78a01`); the record of every change, the items main lacks (M1–M7) and the open questions is `claude-workspace/wave5/coord/plancheck/PC_5b-1.md`. By the standing placement rule (author, 2026-12-19: shared code goes below a mapped kind, never into an unmapped module) `ai::common` is `ai::walker::common` and `enemies::burrowing` is `enemies::hillbilly::burrowing`; The author's provisional answers of 2026-12-22 (D-W5-55 to D-W5-61) are applied: one file per kind as the mapping has them, `HandlersRef` places 9 to 13, `impl KindState for Motion` and `BehaviourFlags::burning` in the core.

Read `walker.md` §0 first, and `walker_hit.md` §5 (F16 to F21: the
health core in `ai::walker::common` this unit uses).

## 1. Summary

The flyer is the state machine of the flying enemies: it hovers and
patrols its territory at a height above the floor, notices the player,
winds up and swoops at the point it aimed at, pulls up, returns to where
the swoop began, flinches, is shot down, falls, dies and fades; a
controller can drive it. Its parameters are a row per **flyer kind**
(found by the actor id), three speeds per kind and a list of ice chunks.

Shape: `Flyer` (0x1C bytes, block 0); `Motion` in the local block (the
anchor is the swoop's target, the velocity is what the moves integrate);
`update` (428 lines in the C) is the frame's head, a `match` with one
private function per state and the banking tail; `enter_state` is the
one place that sets a state up (no request message: the flyer changes
state directly). Tables: `FlyerData` in `Content::enemies.flyer`.

## 2. Contract (ids C…)

Unless a row says otherwise: no stop, no wrap, no draw. "Part" is
`Flyer`, "row" the kind's `FlyerKindRow`. "Driven" is
`lifecycle.player_driven()`.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, wraps, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `sucoasterfly_entrypoint_0`; 4 members' descriptors | – | – | – | the table: none, struck, shot, hit, none (the touch handler is not in it) |
| C2 | `sucoasterfly_entrypoint_1`; 4 members | makes block 0; part: kind, steer, target speed, clearance | `or_default::<S>`, `FlyerData::kind_of`, `SteerResult::reset`, C23 (50 above, 1500 below; without a hit the floor is 400 below) | **Stop:** the height above the floor is converted after kind, steer and speed are stored. **Wrap:** 16 bits. O9: the cast's stub puts the hit 3e9 below | result always 1 (Q-5b1-3) |
| C3 | `sucoasterfly_entrypoint_3`; the update hook; Zubba, fire imp | `suspended`, timer, yaw, roll, state | `delta`; nothing more while suspended; `step_timer`; `update_expression(actor, None)` with block 1; the state (§6.1); then the bank (`signed_angle_difference`, `remap_clamped`, `turn_towards_damped` into the roll); then `push_players_out_of_actor_sphere` unless in the respawn cycle and not returning | **Draws:** per state, at the C's places. A frame delta of 0 divides a float by zero (no stop) | all 64 states; §9 |
| C4 | `sucoasterfly_entrypoint_4`; the message hook | §6.3 | §6.3 | – | every message of §6.3 and one other |
| C5 | `sucoasterfly_entrypoint_5`; the fire imp | – | – | – | as `walker::C5` |
| C6 | `func_80800EF0_sucoasterfly`; C9 only | state | a player's marker and SWOOP: C10 (PULL_UP) | – | – |
| C7 | `func_80800F44_sucoasterfly`; slot 1, C9 | state, `suspended` | unless in FLINCH or suspended: `has_animation_entry(FLINCH)`, C10 | – | [D] the suspended test is written as a chain of masks in the matching C: bit 2 of +0x78 |
| C8 | `func_80800FA8_sucoasterfly`; slot 2, C9 | `Motion::velocity` | `is_egg`: `eggs::common::last_move` (P2-161: the last step's move) of the egg's actor, scaled by one over `delta`, cut to the knock's top length; a player's marker: `velocity_of`, and below the speed bound `player_position_of`, the direction away from the player at the push's length, raised; else zero. C10 (FALL), then the vector is added to the velocity | – | each kind of other marker; the two bounds |
| C9 | `func_80801108_sucoasterfly` [asm_review]; slot 3 | health | `hit_reward`, `hit_damage`, `hit_health_counter`; `common::hit_counts`; counter 0: ends for damage 0 from an actor, a damage of 0 or less becomes 1; the loss is 100 over the damage; `lower_health`; "beaten": counter 2 at 0; `show_hit`; `settle_counters`, with a reaction: counter 2, reward, `drops_reward`: `drop_reward`; then C6, C7 or C8; beaten: `play_hit_sound(FlyerData::hit_sound)` | **Stop:** the division by a damage of 0 for counter 1 or 2, before any store (O9: counter 1, damage 0; the port's division panics at the same place). **Wrap:** the health byte | as `walker_hit.md` C6 without filter and knock back |
| C10 | `func_808014AC_sucoasterfly`; everywhere, 4 members do not call it | §6.2 | `play_animation(state)`, then per state | **Draw:** PATROL one `next_int_in`. **Stop:** WIND_UP, and SWOOP when not entered from WIND_UP: `float_to_short` of the position into `return_point`, component by component (O9: x = 3e9 stores nothing, z = 3e9 stores x and y) | every state 0 to 63, previous state WIND_UP and other |
| C11 | `func_8080181C_sucoasterfly` | `Motion::speed`; part: target speed | `max_f32`, `delay_factor`, `approach` | – | speed above and below the target |
| C12 | `func_808018BC_sucoasterfly`; C13 | as C11 | driven: `joy::stick_strength_or_yaw(actor, no yaw, 0)`; then as C11 with the target times the stick | – | the kit's yaw parameter is absent here: 4a group 3's F37 needs `Option<&mut f32>` (noted in `walker.md` §0.3's sense: for the 4a plan check) |
| C13 | `func_808019A0_sucoasterfly`; five states | `Motion`; yaw | C20, C12, `set_xz_direction` (velocity), `clamp_f32` (the climb), `move_actor(CRUISE_STEPS or DRIVEN_CRUISE_STEPS)`; blocked (`HIT_WALL` or `ROUTE_BLOCKED`: P2-157, the bit 0x4 read before as an actor; applied by name, the porter confirms the mask in `oracle_build/us`: APPLY_DECISIONS #22) and not driven: `Actor::set_target_yaw(yaw + 180)`, C10 (TURN) | – | – |
| C14 | `func_80801A80_sucoasterfly`; C3 (SWOOP), C10 | `Motion::anchor` | `main_player`, `add_aim_offset(slot, &mut anchor)` | – | [D] the C declares no result; the anchor is passed as it is (see Q-5b1-15) |
| C15 | `func_80801AB0_sucoasterfly`; HOVER, PATROL | `chases`, driven, `bounces` | `false` without `chases`; `true` at once when driven; `in_cycle`; `is_turn_frame`; `noticeable_player_within(position, the notice radius)`; `player_in_territory`; `may_chase`; then C10 (NOTICE), `true` | – | each early exit |
| C16 | `func_80801B90_sucoasterfly`; NOTICE, WIND_UP, SWOOP | `away_from_home` | never when driven; lost when `player_in_territory` or (only then asked) `may_chase` fails: C10 (PULL_UP when away from home, else HOVER) | – | – |
| C17 | `func_80801C44_sucoasterfly` | row | nothing for a cue without a sound; `has_passed(cue.time / 256)`, C18 | – | – |
| C18 | `func_80801CD0_sucoasterfly` [asm_review]; C17, C10 (FALL) | row | `player_or_camera_position_in_play`, `distance_squared`; one `next_float_in(-0.05, 0.05)`; `set_default_pitch` (the draw plus the row's), `set_default_sound`, `set_default_volume`, `play_one_shot(actor, position, cue_sound)` | **Draw:** one, inside the range only | the range's square on both sides |
| C19 | `func_80801DD0_sucoasterfly`; HOVER, PATROL (driven) | yaw | `yaw_to_player`, `is_angle_within(…, 20)`, `joy::button_frames(actor, 1) == 1`, `has_animation_entry(WIND_UP)`, C10 (WIND_UP or SWOOP) | – | – |
| C20 | `func_80801E5C_sucoasterfly`; C13 | part: clearance; territory | driven: `main_player_anchor`, raised. With a valid floor record: `floor_height` plus clearance; else C23 plus clearance; either only if `territory_volume_at` of that point in the actor's group and volume is not -1; else the actor's height | – | each of the four results |
| C21 | `func_80802080_sucoasterfly`; message 0x29 | row | as `walker::C38` with the flyer's three numbers | – | – |
| C23 | `func_80801FE4_sucoasterfly`; C2, C20 | position, `collision_filter` | `map_segment_hit(from, to, normal, filter)` | – | `Some(height of the hit)`, `None` |
| C24 | `sucoasterflydata_entrypoint_0` | `FlyerData::kinds` | – | – | an unknown id gives kind 0 |
| C25 | `sucoasterflydata_entrypoint_1` | – | – | – | kind 0 to 4 (Q-5b1-9) |
| C26 | `sucoasterflydata_entrypoint_2`; C4 | – | – | – | kinds 1 and 2 share a list; `None` and count 0 above 4 |
| C27 | `sucoasterflydata_entrypoint_3`, `sucoasterflydata_entrypoint_4`, `sucoasterflydata_entrypoint_5` | – | – | – | 0 above 4 |

Merged into `ai::walker::common` (rows of `walker.md`): `sucoasterfly_entrypoint_2`
(C2 there), `_6` (C24), `func_80802128_sucoasterfly` (C39),
`func_8080215C_sucoasterfly` (C23).

Exceptions: **O6 / O7, C10 [O9]:** `return_point` is written in place by
`bt_core`'s `float_to_short` (the stop lies between the components), not
built and assigned. **O8, C3 (HOVER, PATROL driven):** the kit writes
through a pointer to the actor's `target_yaw`; copied out, passed,
stored back at once (as `walker_hit.md` C15).

## 3. State

| Original | Class | Becomes |
|---|---|---|
| the 0x1C bytes at the start of data block 0 | game state | `Flyer` |
| `D_80800290_sucoasterflydata` (five rows of 0x28 bytes) | initialised data | `FlyerData::kinds` |
| `D_80800358` to `D_8080043C_sucoasterflydata` (four lists) | initialised data | the rows go to `bt_game`'s loader (Q-5b1-8's answer); `FlyerData::ice_chunks: Vec<IceChunksRef>` holds the four references (as `walker.md` §3) |
| `D_80802294`, `D_808022AC`, `D_808022BC_sucoasterfly` (sound scripts) | initialised data | `FlyerData::{hit_sound, crash_sound, cue_sound}` |
| `D_80802280_sucoasterfly` (five function pointers) | a table of functions | `hit_handlers::<W, S>()` |
| the 15 speeds of `flydata.c`'s three `switch`es | literals of the code | three private `const [i32; 5]` |

## 4. Types

Declarations: `workers/p5/g5b1/src/ai/flyer.rs` (compiled).

- **T1 `Flyer`** (5-0 T23; fixed): `steer: SteerResult` (+0x00),
  `target_speed: f32` (+0x0C), `block: u8` (+0x10), `flags: FlyerFlags`
  (+0x11), `return_point: ShortVec3` (+0x12), `clearance: i16` (+0x18).
  The last two bytes have no reader (O10: the adapter keeps them).
- **T2 `FlyerFlags(u8)`** [O1, O3]: `kind()` bits 7..4, `away_from_home`
  bit 3.
- **T3 `FlyerHost`**: `Embeds<Flyer> + Default`, blanket.
- **T4 `FlyerKind(u8)`** (5-0 T24) [O2], `COUNT`; **T5 `FlyerCue`** [O2:
  enum of four]: `Flap`, `WindUp`, `Cry`, `Death`; **T6 `FlyerKindRow`**:
  `actor_id: u16`, `expression_model: i16`, `cues: [CueSound; 4]`
  (+0x04; the walker's `CueSound`), `hover_seconds`, `patrol_seconds:
  i16` (+0x24, +0x26); **T7 `FlyerData`**.
- **T8 `flyer::state`**: `HOVER` 1, `TURN` 2, `PATROL` 3, `NOTICE` 4,
  `WIND_UP` 5, `SWOOP` 6, `PULL_UP` 7, `RETURN` 8, `HOME_IN` 9, `FLINCH`
  10, `FALL` 11, `DIE` 12, `DEAD` 13, `VANISH` 14, `LEAVE` 15, `AWAY` 16.
- **Constants** (literals of the code): the six `MoveSteps`
  (`CRUISE_STEPS`, `DRIVEN_CRUISE_STEPS`, `SWOOP_STEPS`,
  `DRIVEN_SWOOP_STEPS`, `HOME_IN_STEPS`, `FALL_STEPS`), the turn's three
  numbers (two sets), the notice radius, the cue range, the fall's
  acceleration and top speed, the bank's bounds.
- **A view main lacks** (with Q-5b1-7; `PC_5b-1.md` M5): lifecycle bit
  25, named by its storage (`lifecycle_bit_25`, D-W5-9) in the core's
  `flags.rs` and wrapped in the flyer's private view `flying()`,
  `set_flying(bool)`: set when the flyer respawns, cleared
  when it is shot down; no reader in the group.

Catalogue: `Flyer` (aliases `CoasterFlightRoute`, `FlyData`,
`CoasterFlyLocal`, `FlightClearance1570`), `FlyerKindRow`
(`CoasterFlyRecord62`, `FlyInfo`), `FlyerData`.

## 5. Functions (ids F…)

`<W, S>` is `<W: FlyerWorld, S: FlyerHost>`; `world: &mut W, actor:
ActorIndex` first unless shown. Fixed unless (p).

| Id | Original | Rust item (`flyer::`) | Kind | Row |
|---|---|---|---|---|
| F1 | `sucoasterfly_entrypoint_0` | `hit_handlers::<W, S>() -> MarkerHandlers<W>` | ported | C1 |
| F2 | `sucoasterfly_entrypoint_1` | `start::<W, S>(…) -> bool` | ported | C2 |
| F3 | `sucoasterfly_entrypoint_2` | `common::on_remove` | merged | – |
| F4 | `sucoasterfly_entrypoint_3` | `update::<W, S>(…)` | split (§6.1) | C3 |
| F5 | `sucoasterfly_entrypoint_4` | `on_message::<W, S>(…, message: Message, argument: i32) -> i32` | ported | C4 |
| F6 | `sucoasterfly_entrypoint_5` | `member::<W, S>(world: &W, actor) -> &S`, `member_mut` | ported | C5 |
| F7 | `sucoasterfly_entrypoint_6` | `common::draw` | merged | – |
| F8 | `func_80800EF0_sucoasterfly` | `on_touched::<W, S>(world, marker: MarkerId, other: Option<MarkerId>)` (private) | ported | C6 |
| F9 | `func_80800F44_sucoasterfly` | `on_struck::<W, S>(…) -> i32` | ported | C7 |
| F10 | `func_80800FA8_sucoasterfly` | `on_shot::<W, S>(…) -> i32` | ported | C8 |
| F11 | `func_80801108_sucoasterfly` | `on_hit::<W, S>(world, marker, attacker: Option<MarkerId>, hit: HitMatch)` | ported over `common` | C9 |
| F12 | `func_808014AC_sucoasterfly` | `enter_state::<W, S>(…, state: AnimationIndex)` | ported | C10 |
| F13 | `func_8080181C_sucoasterfly` | `adjust_speed::<W, S>(…)` (private) | ported | C11 |
| F14 | `func_808018BC_sucoasterfly` | `adjust_speed_by_stick::<W, S>(…)` (private) | ported (a copy of F13 that differs in the stick) | C12 |
| F15 | `func_808019A0_sucoasterfly` | `cruise::<W, S>(…)` (private) | ported | C13 |
| F16 | `func_80801A80_sucoasterfly` | `aim_at_main_player::<W>(…)` (private) | ported | C14 |
| F17 | `func_80801AB0_sucoasterfly` | `look_for_target::<W, S>(…) -> bool` (private) | ported | C15 |
| F18 | `func_80801B90_sucoasterfly` | `target_lost::<W, S>(…) -> bool` (private) | ported | C16 |
| F19 | `func_80801C44_sucoasterfly` | `play_cue_on_time::<W, S>(…, cue: FlyerCue)` (private) | ported | C17 |
| F20 | `func_80801CD0_sucoasterfly` | `play_cue::<W, S>(…, cue: FlyerCue)` (private) | ported | C18 |
| F21 | `func_80801DD0_sucoasterfly` | `attack_on_button::<W, S>(…) -> bool` (private) | ported | C19 |
| F22 | `func_80801E5C_sucoasterfly` | `cruise_height::<W, S>(…) -> f32` (private) | ported | C20 |
| F23 | `func_80801FE4_sucoasterfly` | `floor_below::<W>(…, above: f32, below: f32) -> Option<f32>` (private) | ported (O6: the height is returned) | C23 |
| F24 | `func_80802080_sucoasterfly` | `acquire_expression::<W, S>(…)` (private) over `common::acquire_expression_with` | ported | C21 |
| F25 | `func_80802128_sucoasterfly` | `common::release_expression` | merged | – |
| F26 | `func_8080215C_sucoasterfly` | `common::hold_gaze` | merged | – |
| F27 | `sucoasterflydata_entrypoint_0` | `FlyerData::kind_of(&self, actor_id: ActorId) -> FlyerKind` | ported | C24 |
| F28 | `sucoasterflydata_entrypoint_1` | `FlyerData::row(&self, kind: FlyerKind) -> &FlyerKindRow` | ported | C25 |
| F29 | `sucoasterflydata_entrypoint_2` | `FlyerData::ice_chunks_of(&self, kind: FlyerKind) -> Option<IceChunksRef>` | ported | C26 |
| F30 | `sucoasterflydata_entrypoint_3` | `FlyerKind::patrol_speed(self) -> i32` | ported | C27 |
| F31 | `sucoasterflydata_entrypoint_4` | `FlyerKind::chase_speed(self) -> i32` | ported | C27 |
| F32 | `sucoasterflydata_entrypoint_5` | `FlyerKind::swoop_speed(self) -> i32` | ported | C27 |

32 originals: 28 ported (one split; F14 is a copy of F13 that differs),
4 merged into `common`. Helpers (p): `update_hover`, `update_patrol`,
`update_notice`, `update_wind_up`, `update_swoop`, `update_pull_up`,
`update_return`, `update_home_in`, `update_fall`, `update_die`,
`steer_step`, `bank_into_turn(…, previous_yaw: f32, delta: f32)`,
`arrival_distance(world: &W, actor) -> f32`.

**The bound (rule 19a; plan check 2026-12-22).** `ai::flyer` declares
`FlyerServices: AiServices` (`AiServices` of `ai::walker::common`, see
`walker.md` §5) with the flyer's further callees, each under main's
name and signature (`walker.md` §0.3), and the bundle `FlyerWorld:
FlyerServices` with a blanket impl. Reached: as the walker without
`CameraWorld`, with `ResourceWorld`'s floor functions of group 1.

## 6. The cut

### 6.1 `update`

Head (C3), then `match`: HOVER → `update_hover`; TURN (inline: cue,
`turn_yaw`, at 6 degrees `enter_state(PATROL)`); PATROL, NOTICE,
WIND_UP, SWOOP, PULL_UP, RETURN, HOME_IN → their functions; FLINCH
(inline: `hold_gaze`, the `Cry` cue, and when the animation stopped
`enter_state` (RETURN when away from home, else PATROL) and
`set_playback_type(Loop)`); FALL → `update_fall`; DIE → `update_die`;
DEAD, VANISH, LEAVE, AWAY → `hold_gaze`; `_ => {}`. Then
`bank_into_turn`, then the push.

- **`steer_step`** replaces the block that stands in PATROL, NOTICE,
  WIND_UP and RETURN: `delay_factor`, `steer(result, {yaw, target_yaw},
  the factor times the step's length, the patrol options, None)`, the
  block byte. O7: the callers do the turn-frame test and their own store
  of the target yaw first (PATROL has none, NOTICE and WIND_UP the yaw
  to the player, RETURN the yaw to the return point); the helper starts
  at `delay_factor`.
- NOTICE and WIND_UP are **copies that differ** (the cue, the exits):
  two functions.
- `arrival_distance` is the product RETURN and HOME_IN both start with
  (`delta`, then the product: read `delta` first, as the C).
- SWOOP's order: `main_player`, `add_aim_offset` into a local point, the
  cue, the overlap test (C14 when the flyer is not yet near), the target
  yaw (driven: `joy::steer_by_stick` and the clamp to 30 degrees either
  side of the yaw; else `yaw_towards` the anchor), `turn_yaw`, C16, C11,
  the velocity towards the anchor at the speed, `move_actor`; blocked:
  RETURN; passed the anchor (the yaw to it is off by more than the
  bound): PULL_UP.

### 6.2 `enter_state`

After `play_animation`: HOVER: the timer from the row, target speed 0.
TURN: both speeds 0. PATROL: the timer from the row, the target speed
from one integer draw between patrol and chase speed, times
`delay_factor` (the factor is read first, as the C evaluates). NOTICE:
`yaw_to_player`, the patrol speed, speed 0. WIND_UP: the return point.
SWOOP: the return point unless it comes from WIND_UP, C14, the yaw to
the anchor, `away_from_home`, both speeds the swoop speed. PULL_UP:
target speed 0. RETURN: the yaw to the return point, `away_from_home`
cleared, the patrol speed, speed 0. HOME_IN: the chase speed times its
factor. FALL: `vertical` 0, `reset_activity_radius(true)`,
`flying` and `alert` cleared, the territory volume and group cleared,
`chases` and `blocks_routes` cleared, `AI_DRIVEN` cleared, draw mode 2,
`set_collidable(false)`, the `Cry` cue. DIE: `play_one_shot` with the
crash sound. Other states: nothing more.

### 6.3 `on_message`

Result 1 unless said (messages 1 and 2, `WOKEN` and `LEFT_BEHIND`:
sender: Bottles' revenge (`ch/evilspirit.c`, wave 6, 6-3); names settled with 6-3 (P4-09); 0x4D is the catalogue's `Message::FELL_OUT`). `WOKEN`: `enter_state(HOVER)`. `LEFT_BEHIND`:
unless in FALL, and when both `refresh_territory_volume` and
`set_respawn_state(RELOCATING)` fail: `start_fade_out_and_delete`,
`enter_state(LEAVE)`, `alert` cleared. `RESPAWN_STATE` with argument 0:
`flying` set, draw mode 1, `enter_state(PATROL)`. 0x29 / 0x2A: C21 /
`release_expression`. 0x4D: `reset_activity_radius(false)`; 0 when
`set_respawn_state(WAITING)` fails (P2-158, checked: neither writes the
`Motion` block; the activity bits, 4a g3 C22; the respawn record, the
actor's bits, health, position and yaw, 4a g2 C33, C34a). `LOOK_ANGLES`: 0 without an
expression, else `common::answer_look_angles`. `ACTIVATED`:
`acquire_route`. `ICE_CHUNKS`: the pointer reply and the count. Other:
0.

## 7. Idioms

- The C's `OD(n)` floats are `Motion`'s fields: 0 to 2 the anchor, 3 the
  speed, 4 to 6 the velocity, 7 `vertical` (P2-159).
- C16's `lost` counter is a `bool`.
- C9 keeps the health's index as the C does through `common`'s
  functions; no pointer arithmetic.
- F1: the first and the last slot are `None`.

## 8. Names

| Original | Name |
|---|---|
| "coaster fly" | the **flyer**; **flyer kind**, its **row** |
| slots 0 to 3 | **cues** `Flap`, `WindUp`, `Cry`, `Death` |
| +0x0C | **target speed**; +0x12 the **return point**; +0x18 the **clearance** |
| the three `switch` tables | **patrol**, **chase**, **swoop speed** |
| byte +0x11 bit 3 | **away from home** |
| states | §4 T8 |

## 9. For the specification and the adapter

- **State:** as `walker.md` §9 with `Flyer`; the floor record for C20;
  the territory for C15, C16, C20.
- **Thresholds:** HOVER and PATROL: the timer at 0, the stick at the
  deflection bound (HOVER) and at exactly 0 (PATROL); TURN 6 degrees;
  NOTICE 20; SWOOP: the overlap at the reach, the clamp at 30 on both
  sides, the pass bound; PULL_UP: the speed at its bound and at exactly
  0; RETURN and HOME_IN: the distance at the arrival distance (with
  `delta` and the target speed fixed in a file of its own, since both
  are factors of the bound); FALL: the top speed; C8's two bounds; C18's
  range; C20's zone results.
- **Stops (O9):** C2, C9, C10 as their rows say.
- **Stubs:** as `walker.md`; `add_aim_offset` hands out a point and a
  reach; `move_actor` a drawn `MoveResult`; `map_segment_hit` hit or miss
  with a height.
- **Adapter derives:** the handlers' table; the 1 of C2; C5's pointer;
  the list's address (C26).
- **Unit tests:** `kind_of`; `ice_chunks_of` for kinds 1 and 2 (the same
  list).

## 10. Considered and rejected

- **A request message as the walker's:** the flyer has none; its
  members never veto a state.
- **Sharing `enter_state` or the state machine with the walker:** other
  states, other storage, no shared statements beyond `common`.
- **`Vec3` for the return point:** the original keeps whole units and
  converts through a stop point (O10, O9).
- **`Option<Vec3>` anchor:** the anchor is the physics' and the kit's
  point; it always has a value.

## 11. Open questions

- **Q-5b1-15. `add_aim_offset` with an unset point.** 4c's plan says
  `func_800F5BF0` *adds* the player's position and aim offset to the
  point; SWOOP passes a local the C never sets and C14 the anchor as it
  is. If it adds, the swoop's overlap test reads an uninitialised stack
  value in the original (the port cannot; category G) and the anchor
  accumulates. Planned: as 4c's contract with a zeroed local; the
  porter checks 4c's unit and the oracle and reports.
  **Answered (provisional, 2026-12-22):** as planned; the porter reports.
- Q-5b1-7 also covers `flying` (lifecycle bit 25) and the states
  `VANISH` and `AWAY`.
  **Answered (provisional, D-W5-57, 2026-12-22):** accepted (`VANISH`, `AWAY`; `flying` is a private view over the core's neutral `lifecycle_bit_25`, which this unit adds).

## 12. Checks

- [x] All 32 functions read in full; each once in §5.
- [x] Stops C2, C9, C10; wraps C2, C9; draws C3 (the states), C10, C18;
      the rest checked "none" (the float divisions do not stop).
- [x] Thresholds in §9; fixed context for the arrival distance.
- [x] O1, O2, O6, O8, O14 cited; the stop-point exception has its input.
- [x] `update` cut; repeated block `steer_step` with O7; no signature
      above five parameters.
- [x] Declarations compile (scratch crate).
- [ ] Not checked: the assembly of C7, C9, C18; C14 against 4c's unit;
      who reads lifecycle bit 25; the kit's `Option` for C12 (4a's plan
      check).
