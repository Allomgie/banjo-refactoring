# Plan: `bt_game_content::actors::npc::canary_mary` (from `ch/handcart.c`, part 2 of 2; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-8 (2026-12-22):** §2 names in full (tool 17 = plan
> 17; the 10 CCL twins are still mapped to `cloud_cuckooland`; this
> unit moves them in its commit, Q-PC8-1, D-W5-97); §2.1 gives main's items of the calls (where a row's word
> differs, §2.1 wins); 0x0D is the catalogue's `Message::RELEASE_HELD`
> (D-W5-97, provisional; it overrides P1-03's module constant, for the
> author: Q-PC8-2); this unit lands with U1 (Q-PC8-3); record
> `claude-workspace/wave5/coord/plancheck/PC_5c-8.md`.

Group 5c-8, unit U2. Progress note, group report and all open questions:
`canary_mary_race.md`. Types T1 to T24 are U1's.

## 1. Summary

Canary Mary in Glitter Gulch Mine: caged in Canary Cave (talks through
the cage, is freed by Banjo or the Detonator, flies out), waits at the
start in the mine, challenges the player, races along her own path with a
rubber band against the hand cart, reports the result and the reward
(jiggy after the first race, Cheato page after the rematch), and finally
leaves for Cloud Cuckooland.

The unit also holds the Canary Mary code both races share (10 merged
functions, both aliases; R-param over U1's `Race`): her sounds, path
following with roll, rubber band, falling to the floor, turning to the
player, keeping the player out, the two finish shots, her draw and
on-remove hooks.

Glitter Gulch Mine's own: first update, update, message hook, the
set-state function and its pair setter, the start placement.

## 2. Contract (ids C…)

"Partner" is the vehicle (`partner` +0x3C). GGM's update and set-state
look the partner up only when there is one (`Option`); the message hook
and the race states use it without a test (panic, G11).

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80802690` (C14, U3) | r/w sound cooldown | `func_800D8FF8`, `func_801022E4`; 0x7D: `subaddieaudioquick_3(call, 0.1)`, cooldown ≤ 0: `func_800DC298(0.03)`, then `func_800C0638`, then `subaddieaudioquick_2(chirp)`, cooldown := 1.5; 0x89, 0x8A: `_4(call, marks 0/1)`; 0x85: `_4(step, marks 2)`; 0x80: `_4(call, marks 3)`, `_3(step, 0.9)` | none | other animations: nothing | none | – | – | – |
| C2 | `func_8080282C` (C3) | w position, yaw | U1 C3; `gccubesearch_1(0x385 or 0x384)`, `func_800EE88C` | none | lost flips the side; a missing prop panics | none | – | – | – |
| C3 | `func_808028F0` (kind: first update) | w lifecycle 19, path, position | see F3 below | none | a missing prop panics | none | – | – | – |
| C4 | `func_80802B74` (kind: on remove; U3) | r state, block 1 | state 16: `func_800904C8(0x28)`; block 1 present: `suexpression_8(actor, 1)` | none | – | none | – | – | – |
| C5 | `func_80802BC8` (C6, C14; U3) | r speed, targets; r/w previous yaw, roll, turned in; w roll angle | `func_80105A9C(speed × 10)`, `func_80105834`, `func_800F1DCC` ×3 | none | roll := (target − roll) × 0.02 (not an ease: the C assigns) | none | – | – | – |
| C6 | `func_80802CE8` (C7, C15; U1 `Race::set_mary_state`) | r/w state; w visible, flags, speed, timer | leaving 19: visible; 23: U1 F17(partner); 15: `func_80090708(0)`. `func_80102424`. Entering: see F6 below. Then U1 F23 | none | – | none | the shared states | – | – |
| C7 | `func_808031D0` (C3, C14, C15; `Race::set_mary_and_vehicle_state`) | – | C6; partner present: U1 F24 | none | – | none | – | – | – |
| C8 | `func_80803218` (C14; U3) | r both progresses, rematch, speed; w speed | `func_80105AE8(rival)` only when the rival has a follower (else 1.0), `func_80105AE8(own)`, `func_800D8FF8`; give-up: `Race::set_mary_and_vehicle_state(16)` and stop | none | – | none | – | `RUBBER_BAND[rematch]` | – |
| C9 | `func_80803448` (C14; U3) | r/w position y | `func_800D8FF8`, `func_800EE7F8` ×2, `func_800BEF00(mask 0x20020)` | none | a hit below the actor counts as a miss | none | – | – | – |
| C10 | `func_80803514` (C14; U3) | w target yaw; r/w yaw | `func_8010CD28`, `func_800F1DCC`; outside ±10°: `func_80101F24`, `func_801022E4`, 0x80 in (0.75, 0.88): `func_80102B2C(6)`; 0x85 in (0.76, 0.99) or (0.25, 0.51): yaw ± 6 against the difference | none | – | none | – | – | – |
| C11 | `func_80803698` (C14; U3) | – | `sudeflect_1(position, 180, 0, 65, 0x1E)` | none | – | none | – | – | the answered mask |
| C12 | `func_808036D0` (C14; U3) [the first argument unused] | w vehicle's armed | `func_80105998(vehicle, R::FINISH_SHOT.at)`; passed: armed := false, U1 F15(vehicle, node, 5, vehicle's marker) | none | – | none | – | – | – |
| C13 | `func_80803730` (C14; U3) | w vehicle's armed | `func_80105998(mary, at)`; passed: armed := false, U1 F15(vehicle, node, 5, Mary's marker) | none | – | none | – | – | – |
| C14 | `func_80803794` (kind: update and alternative update) | see F14 | `suexpression_10(block 1, marker, none)`; by state (F14); then C1; partner on track 2/4: U1 F18, F9 | none | – | none | – | – | – |
| C15 | `func_80803FC4` (kind: message) | see F15 | see F15 | none | messages ≥ 0x30 other than 0x52 answer 0 | none | dialog id: the argument's high half as `i16`; cue: the low 16 bits | – | – |
| C16 | `func_8080436C` (kind: draw; U3's twin) [D: K&R, its own two arguments handed on] | – | `func_801018A4(actor, list)` | none | – | – | – | – | – |
| C17 | `chhandcart_entrypoint_2` (4a's kind table) | – | – | none | – | – | – | the descriptor (5-0 K2) | – |

**F3 (first update) in words:** rematch := the first reward collected.
While the ending cutscene runs: on map 0xC7 place at the start (cutscene
side) and C7(`CUTSCENE`); else delete and stop. Else, freed (flag 0x066):
in Canary Cave (0xDB) delete and stop; by the loaded progress: 0 place
(not rematch); 1 the path at 0x385 (rematch) or 0x384 (the found
position dropped), U1 F2(none), C7(`COUNTDOWN`); 2 place (rematch),
C7(`REPORT`), rematch: the path at 0x389, U1 F7. Then without flag 0x507:
the path at 0x388 (the found position written to Mary's position),
`start_path(speed)`, C7(`WALK_TO_START`). Not freed: outside Canary Cave
delete and stop; else the path at 0x384, C6(`CAGED`). Last: the
expression (slot 1, model 0x36) and its look limits (45, 15).

**F6 (set state) entering:** `CAGED` leave the cube grid; `FREED` by the
transformation mask: Banjo says `FREED_BY_BANJO`, the Detonator
`FREED_BY_DETONATOR`, else C6(`FLY_OUT`) at once; `FLY_OUT` speed 40,
start the path, C5, `set_dialog_camera(0x6B, 0)`, the pod with node
camera (own marker twice, node 0, flags 0x28B0); `HIDDEN` invisible;
`WALK_TO_START` flag 0x507, speed 40, node shot 0x1F (flags 0x28B0, own
marker); `SETTLE` timer 1; `COUNTDOWN` fixed shot 0 (5, the partner's
marker), says `COUNTDOWN` (options 3), start the path; `RACING` theme
phase 0x15, speed by rematch; `PLAYER_WON` result won, input frozen;
`PLAYER_WON_SETTLED` and `MARY_WON_LANDING`: the track camera that
follows Mary (or the vehicle) while that racer's progress is below 0.93,
else fixed shot 1; `MARY_WON` result lost, theme phase 0, let the rider
off, advance; `LEAVING_RACE` timer 0.5; `LEFT_BEHIND` the dialog by the
first reward, frame the dialog (3, 1), says (3), theme phase 0, track
0x17; `REPORT` input free, control lock at Mary, frame the dialog (2, 1),
says the result's dialog (0 when there is no result); `DEPARTING` speed
40, start the path, C5, node shot 0x1B (0x20B0, own marker).

**F14 (update) by state:** `CAGED`: the cage trigger flag set and the
player not busy → C6(`FREED`); else while the cage stands: talk face to
face (500, 70, classes 6) as Banjo or the Detonator: the first time
(`func_800DA9E4` on flag 0x42A answers false) `CAGE_FIRST`, after that on
the talk button `CAGE_REPEAT`. `FLY_OUT`: C5; path end → flag 0x066,
cutscene (0xC7, 0x1A). `WALK_TO_START`: C5; end → release the follower,
C7(`LANDING`). `LANDING`, `MARY_WON`, `MARY_ARRIVING`: C9 and
`has_passed(0.999)` → next. `LANDED`, `MARY_WON_LANDING`,
`MARY_ARRIVED`: `is_stopped` → next. `SETTLE`: timer, then end the
cutscene and C7(`IDLE`). `IDLE`: C11, C10; not talking: as Banjo the
challenge (`CHALLENGE`/`_REMATCH` on the talk button once flag 0x508 is
set; else face to face: flag 0x508, frame the dialog (2, 0),
`INTRO_AFTER_FREEING` or `INTRO`); as another form the Detonator's
dialogs by flag 0x054. `COUNTDOWN`: C10, C11, C5. `RACING`: C8, C5, the
partner passes 0.05 → armed, track camera (the vehicle's), C12, Mary's
path end → C7(`MARY_WON`). `PLAYER_WON`, `PLAYER_WON_SETTLED`: C8, C5,
C13, (won: player stable → `PLAYER_WON_SETTLED`), path end →
`MARY_ARRIVING`. `MARY_WON`, `MARY_WON_LANDING`: C12 (landing: C11),
the partner's path end → finish sounds and let the rider off; then the
landing tests above. `MARY_WON_WAITING`: C12, C11, C10; the partner's
path end → let the rider off (no sounds), `LEAVING_RACE`. `LEAVING_RACE`: timer, then U1 F7. `REPORT`: C10, C11.
`DEPARTING`: speed +50·dt up to 150, C5; path end → release the follower,
level 0x18 open: cutscene (0x136, 0x55); else U1 F17(partner), the
partner's partner := none, delete Mary.

**F15 (message):** `POD_NODE_REACHED` (0x0E, P1-03) U1 F43 → 3; `DIALOG_STEP`: `WON` spawns
the first reward, `WON_REMATCH` the Cheato page (4, 4), each at the
partner's reward point (mode 1, Mary's marker) → 1; `Message::RELEASE_HELD` (0x0D, main's catalogue: the collectible registry sends it to the parent of a reward it spawns, Mary here, with the packed item as the argument, whose low half (1 jiggy, 4 Cheato page) is the cue, and the new collectible's marker as the reply pointer; was P1-03's module constant `DIALOG_CUE`, plan check 5c-8, Q-PC8-2): cue 1
node shot 0x1D, cue 4 node shot 0x19 (flags 0x2000, track = the reply
pointer) → 1; `DIALOG_ENDED` by dialog (freed → flag 0x57A and
`FLY_OUT`; intro, lost → end the camera, `IDLE`; countdown → `RACING`;
left behind → progress 0, warp, interrupt 0x28; rematch offer → end the
camera, `IDLE`, rematch on both; farewell → end the camera,
`DEPARTING`), then talking := false → 1; `DIALOG_AIM_YOURSELF` (0x52, main's catalogue; was `DIALOG_CAMERA`): framing 0 for
animation 0x7D, else 1, scaled by Mary's scale → 1; `PRE_DRAW`: standard
pre-draw, part selector 3 := 1 in `CAGED`/`FREED`, else 0 → 1; else 0.

### 2.1 Main items of the calls (plan check 5c-8, 2026-12-22)

Reach as U1 §2.1 (rule 19a; the services trait is U1's `RaceServices`).
The calls U1 §2.1 already lists (local data, frame time, `of_marker`,
the flags, path following, theme phase and tracks, interrupts, vector
arithmetic, `play_one_shot`, `first_prop_with_id_near`, `is_spawned`,
`ending_cutscene_runs`, `current_map`, `find_path_at_node_prop`,
`play_animation`, `start_dialog`, the pre-draw and draw) take the same
items; the others:

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| animation id, marks, end (C1, C10, C14) | `func_801022E4`, `func_80101F24`, `func_80101E14`, `func_80101DDC` | `animation::playback::{animation_id, timer, has_passed, is_stopped}` (`AnimationWorld`) | services of those names |
| her sounds (C1) | `_subaddieaudioquick_entrypoint_3`, `_4` | `kit::audio::{play_one_shot_at(world, actor, position, sound, time), play_one_shot_at_any(…, times)}` (`AnimationWorld + SoundWorld`) | services of those names |
| the chance (C1) | `func_800DC298` | `Rng::chance(chance) -> bool` | services `chance(&mut self, chance: f32) -> bool` (as U1's draws) |
| a dialog runs (C1) | `func_800C0638` | `subsystems::dialog::Conversation::active` | `DialogWorld::dialog_active()` |
| delete (C3, C14) | `func_800FFAB0` | `Framework::mark_for_deletion(actor)` | direct |
| the expression (C3, C4, C14) | `_suexpression_entrypoint_7`, `_8`, `_12`, `_10` | `Actor::{acquire_expression(tables, slot, model), release_expression(slot)}`, `ExpressionBlock::set_look_limits(yaw, pitch)`; `expression::update_expression(world, actor, target)` (wide bound) | the first three direct; services `update_expression` |
| the player's locks and state (C6, C14) | `func_80090708`, `func_80090734`, `func_80090658`, `func_8008FD70`, `func_80090270`, `func_80090248` | `main_player::{set_main_player_control_lock(ControlLock), main_player_set_control_lock_at(ControlLock, Option<&Vec3>), set_input_frozen(bool), main_player_transformation_mask() -> TransformationMask, main_player_busy() -> bool, main_player_stable() -> bool}` | services of those names |
| leave the cube grid (F6 `CAGED`) | `_subaddieDll_entrypoint_0` | `kit::util::leave_cube_grid(world, actor)` (wide bound) | services `leave_cube_grid` |
| `set_dialog_camera(0x6B, 0)` (F6) | `func_800C01A8` | `subsystems::dialog::set_dialog_camera(world, shot: i16, argument: i32)` (`DialogWorld`) | services (that signature) |
| the pod with node camera (F6) | `_capod_entrypoint_13` | `pod::main_enter_pod_with_node_camera(track, target, node, flags: PodFlags) -> bool` | services (that signature) |
| turn to the player (C10) | `func_8010CD28`, `func_80102B2C` | `player_sense::yaw_to_player(framework, actor) -> f32`; `Actor::turn_yaw_by(max_step)` | direct |
| keep the player out (C11) | `_sudeflect_entrypoint_1` | `subsystems::physics::deflect::keep_out_of_cylinder(world, centre, y_max, y_min, radius, mask: KeepOutMask) -> KeepOutMask` (`DeflectWorld`) | services (that signature) |
| talk (F14) | `_subaddiedialog_entrypoint_3`, `_6`; `func_800DA9E4` | `kit::talk::{can_talk_face_to_face(world, point, yaw, range, angle, classes: TalkClasses) -> bool, talk_button_face_to_face(…) -> i32}`; `GameFlags::replace` | services of those names; services `replace_progress_flag(&mut self, flag: GameFlag, on: bool) -> bool` (the landed name) |
| cutscenes, level (F14) | `_glcutDll_entrypoint_6`, `_17`, `_gclevel_entrypoint_3` | `cutscene::director::{start_cutscene(map, cutscene), end_cutscene}`; `world::manager::level::level_is_open(world, LevelId) -> bool` | services of those names |
| release the follower (F14) | `func_80105634` | `paths::follower::release_path_follower` | services |
| the reward (F15) | `func_800D1000`, `func_80101080` | `collectibles::registry::spawn_collectible(world, item, position, mode, parent: Option<MarkerId>)` (`CollectibleServices`); `MessageReplies::pointer() -> Option<ReplyRef>` | services `spawn_collectible`; `pointer` direct (`ReplyRef::Marker`) |
| the dialog framing (F15) | `_gcdialogcamera_entrypoint_3` | `dialog::camera::set_shot_scaled(world, framing: &[f32; 4], scale)` | services (that signature) |
| part selector (F15 `PRE_DRAW`) | `func_800DF744` | `ModelRenderWorld::set_part_selector(part, value)` | services `set_part_selector(&mut self, part: i32, value: i32)` |
| messages (F15) | – | `Message::{POD_NODE_REACHED, DIALOG_STEP, DIALOG_ENDED, DIALOG_AIM_YOURSELF (0x52; the plan's DIALOG_CAMERA), PRE_DRAW, RELEASE_HELD (0x0D; P1-03's DIALOG_CUE, Q-PC8-2)}` | direct |
| dialog numbers (N2) | – | `subsystems::dialog::DialogId` constants (D-W5-84) | direct |
| the yaw for the talk checks (§7) | – | `bt_core::math::float::truncate_to_i32` | direct |

## 3. State (ids T…)

- Block 0: `CanaryMaryState` (U1 T8): cooldown +0, previous yaw +4, roll
  +8, path +0xC (u16, passed on as `i16`), turned in +0xE, progress +0xF.
- Block 1: the expression (4a's `suexpression`), acquired in F3.
- The local block `RaceLocal` (speed, word 3).
- Fields: timer +0x58 (T25), target pitch/yaw, partner; lifecycle 19
  (rematch; 4a's `kind_latch_2`, P1-17), 16 (visible); behaviour 30
  (talking; `BehaviourFlags::talk_latched`, main's name).
- Progress: flags 0x066, 0x507, 0x508, 0x054, 0x57A, 0x42A, the cage's
  0x000 and 0x001 (flag set 0); U1's counters.

## 4. Types

No new type: U1's T1 to T24, `dialogs` (N2). `R::RUBBER_BAND` (T9) is
indexed by rematch.

## 5. Functions (ids F…)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_80802690_chhandcart`, `func_80801E2C_chclockworkmouse` | `play_mary_sounds::<R>(world, mary)` | fn | C1 | fixed |
| F2 | `func_8080282C_chhandcart` | `place_mary_at_start(world, mary, near_side: bool, cutscene: bool)` | fn | C2 | preferred |
| F3 | `func_808028F0_chhandcart` | `mary_first_update` (hook) | hook | C3 | fixed signature |
| F4 | `func_80802B74_chhandcart`, `func_80802170_chclockworkmouse` | `mary_on_remove(world, mary)` | hook | C4 | fixed |
| F5 | `func_80802BC8_chhandcart`, `func_808021C4_chclockworkmouse` | `mary_follow_path(world, mary)` | fn | C5 | fixed |
| F6 | `func_80802CE8_chhandcart` | `set_mary_state(world, mary, AnimationIndex)`; helpers `leave_state`, `enter_state`, `enter_freed`, `enter_report` | fn | C6 | fixed |
| F7 | `func_808031D0_chhandcart` | `set_mary_and_vehicle_state(world, mary, AnimationIndex)` | fn | C7 | fixed |
| F8 | `func_80803218_chhandcart`, `func_80802724_chclockworkmouse` | `rubber_band::<R>(world, mary, rival)` | fn | C8 | fixed |
| F9 | `func_80803448_chhandcart`, `func_8080297C_chclockworkmouse` | `fall_to_floor(world, mary) -> bool` | fn | C9 | fixed |
| F10 | `func_80803514_chhandcart`, `func_80802A48_chclockworkmouse` | `turn_to_player(world, mary)` | fn | C10 | fixed |
| F11 | `func_80803698_chhandcart`, `func_80802BCC_chclockworkmouse` | `keep_player_out(world, mary)` | fn | C11 | fixed |
| F12 | `func_808036D0_chhandcart`, `func_80802C04_chclockworkmouse` | `vehicle_finish_shot::<R>(world, vehicle)` | fn | C12 | fixed |
| F13 | `func_80803730_chhandcart`, `func_80802C64_chclockworkmouse` | `mary_finish_shot::<R>(world, mary, vehicle)` | fn | C13 | fixed |
| F14 | `func_80803794_chhandcart` | `mary_update` (hook); helpers `update_caged`, `update_idle_talk`, `update_race_states`, `update_after_race`, `update_departing` | hook | C14 | fixed signature |
| F15 | `func_80803FC4_chhandcart` | `mary_message` (hook); helpers `on_dialog_ended`, `on_dialog_step`, `on_dialog_cue`, `on_dialog_camera`, `on_pre_draw` | hook | C15 | fixed signature |
| F16 | `func_8080436C_chhandcart`, `func_8080364C_chclockworkmouse` | `mary_draw` (draw hook) | hook | C16 | fixed |
| F17 | `chhandcart_entrypoint_2` | `canary_mary_entry()`, `canary_mary_info()` | kind | C17 | fixed |

## 6. The cut

- The mapping (Q-PC8-1, D-W5-97): this unit's commit moves the 10 CCL
  twin rows of `ch/clockworkmouse.c` to `actors::npc::canary_mary` and
  adds that TU to the heading. It lands in one integration with U1
  (Q-PC8-3).
- F6 (about 160 lines) splits into leave/enter and the two long entries;
  F14 (210 lines) into one helper per group of states; F15 (100 lines)
  into one helper per message. The hooks keep the dispatch.
- F8 is generic over `R`: the GGM and CCL rubber bands are the same
  three branches; every literal is a `RubberBand` field (T9; CCL's
  catch-up headroom differs from its slow slack, hence two fields).
- F12 and F13 are two functions (the vehicle's progress or Mary's), both
  with `R::FINISH_SHOT`.

## 7. Idioms

- F5's roll: the CCL original multiplies the two factors in the other
  order; one multiplication's operands swap (§6.1).
- Dialog ids by name (`dialogs`, N2); state numbers by U1's `state`.
- `func_800DA9E4` (replace the flag, answer the old value) stays one call
  (the C's order: the flag is set before the dialog starts).
- The talk checks pass Mary's yaw converted to an integer: the C converts
  with truncation (`truncate_to_i32`).

## 8. Names (ids N…)

| Id | Item | Name |
|---|---|---|
| N1 | module | `actors::npc::canary_mary` (mapping) |
| N2 | `dialogs` (`DialogId` constants, D-W5-84) | `CAGE_FIRST` 0xF7E, `CAGE_REPEAT` 0xFA7, `FREED_BY_BANJO` 0xF7F, `FREED_BY_DETONATOR` 0xFA9, `INTRO` 0xFB7, `INTRO_AFTER_FREEING` 0xF80, `CHALLENGE` 0xFAD, `CHALLENGE_REMATCH` 0xFAE, `DETONATOR_FIRST` 0xFB0, `DETONATOR_REPEAT` 0xFB1, `DETONATOR_REPEAT_REMATCH` 0xFB2, `COUNTDOWN` 0xCEC, `LEFT_BEHIND` 0xF83, `LEFT_BEHIND_REMATCH` 0xF88, `LOST` 0xF82, `LOST_REMATCH` 0xF87, `WON` 0xF84, `WON_REMATCH` 0xF89, `REMATCH_OFFER` 0xF85, `FAREWELL` 0xFAF |
| N3 | messages | P1-03's table: `POD_NODE_REACHED` 0x0E (P, global); 0x0D is the catalogue's `Message::RELEASE_HELD` (plan check 5c-8: the brief's rule "never a second name", as D-W5-12 and D-W5-75; it overrides P1-03's module constant `canary_mary::messages::DIALOG_CUE`, which is not declared; for the author: Q-PC8-2) |

## 9. For the specification and the adapter

- F15's argument: the dialog in the high half (read as `i16`), the cue in
  the low 16 bits (4a g3's message convention).
- F1's chance draw happens only while the cooldown is out (one RNG draw
  per such frame of animation 0x7D); the specification counts it.
- F16 [D]: the oracle's stub sees the hook's own two arguments.

## 10. Considered and rejected

- **Merging F6, F14, F15 with CCL's:** they differ in states (the cage,
  the departure's level check, CCL's intro state 17), literals and
  structure (CCL's `MARY_WON` only stores the result). Separate (§6.7).
- **Merging F7 with CCL's pair setter:** CCL's has no partner test;
  observable when the partner is missing. Separate; `Race` names both.

## 11. Open questions

All in `canary_mary_race.md` §11. This unit raises Q-5c8-3 (the cue
message, answered by P1-03) and follows Q-5c8-1 (a) (P1-15); Q-PC8-1
  to -3 (plan check, answered provisionally by D-W5-97) concern it.

## 12. Checks

- K1 (U1): the 17 originals here.
- The merged rows' bodies against both originals at porting (K4).
- `cargo check` (`workers/p5/g5c8`).
