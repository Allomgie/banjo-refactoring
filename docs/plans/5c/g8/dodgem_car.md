# Plan: `bt_game_content::subsystems::minigame::dodgems::car` (from `ch/dodgemcontrol.c`, part 2 of 3; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-8 (2026-12-22):** §2 names in full (tool 28 = plan
> 28); §2.1 gives main's items of the calls (where a row's word differs,
> §2.1 wins); the stick's strength is main's `stick_heading_with` form
> (P2-25's option with `Option<&mut f32>`); this unit lands in one
> integration with U4 (Q-PC8-3, D-W5-97); record
> `claude-workspace/wave5/coord/plancheck/PC_5c-8.md`.

Group 5c-8, unit U5. Progress note, group report and all open questions:
`canary_mary_race.md`. Types T1 to T9 and the services trait `DodgemsServices`
(was the bundle `DodgemsWorld`) are U4's (`dodgems.md`).

## 1. Summary

A dodgem car (actor 0x305), spawned and placed by the controller (U4),
whose partner it is. In a dome car 0 is the player's (the player rides
it: model, interrupts, the rider placed every frame), the rivals are AI;
in multiplayer every car below the player count is driven by a pad. The
car drives with a speed along its yaw plus a decaying push, turns
towards its target yaw at a rate by mode, bounces off the arena's walls,
and bumps other cars: the faster car resolves the bump (sound, rumble,
the other's hit animation, speeds and pushes, spin, separation). The AI
chases the player in a dome (or roams when two rivals are near the
player), chases a lit light in multiplayer, and avoids cars ahead,
behind and the arena's edge. The rivals loop a taunt during the intro.

## 2. Contract (ids C…)

"Speed" is the local word 3, "step" words 4 to 6, "target" word 7 (T11),
"push", "spin", the timers block 0 (T10). The retarget timer is the
actor's target pitch word (+0x50, a float), the target yaw +0x54. "Top",
"acceleration", "turn rate" are C25, C24, C26. `direction(yaw, length)`
is bt_core's `set_xz_direction`. The controller is `of_marker(partner)`
(no test: G11). Every angle test is strict.

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800044` (C14) | r position, rotation | `set(0, 20, 5)`, `rotate_y(yaw)`, `add_assign(position)`, `copy(rotation)`, `main_player_place`, `main_player_set_rotation` | none | – | none | – | – | – |
| C2 | `func_808000B8` (C9 to C12) | r ROM `turn_interrupts` | `main_player_send_interrupt` | none | – | none | turn 0 to 3 | – | the reply |
| C3 | `func_80801084` (C19 ×4) | r/w both points | `is_point_in_circle_xz(a, radius, b)`; inside: `copy` ×2; x and z equal: `next_float_in(−5, 5)` added to b's x, then z; `set_length(a − b, length + 5)`, `subtract`, `add` | none | the copies are taken before the nudge; b := old a − push, a := old b + push; both y restored | none | – | – | the answer (no caller reads it) |
| C4 | `func_8080207C` (kind: message) | r `kind_value` | `PRE_DRAW`: `standard_pre_draw`, `set_part_selector(3, part)`, `set_part_selector(4, part)` (main's names; was `set_model_part`) → 1; else 0 | none | – | none | index 0 to 3 | – | – |
| C5 | `func_80802104` (C6 ×8, C19) | r/w rumble cooldown | not above 0: cooldown 1.5; car 0 or `player_driven`: `start_rumble(index, 0.5, 1.0)` (main's name; was `rumble`) | none | – | none | – | – | – |
| C6 | `func_80802180` (C14) | r/w position, yaw, speed, step, push, spin, bump cooldown | see F6 | none | the front-z wall uses offset 75 (the others 48.75) | none | – | – | – |
| C7 | `func_808026D0` (C8 to C12) [D: K&R, the first call without the car: the register still holds it] | – | `set_playback_type(Once)`, `set_controller_direction(Forward)`, `start_controller` | none | – | none | – | – | – |
| C8 | `func_80802720` (C13) [D: as C7] | – | `set_controller_animation(DRIVE)`, `set_duration(10000000.0)`, C7 | none | – | none | – | – | – |
| C9 | `func_80802764` (C19) [D: as C7] | r lifecycle 20 | `HIT_FRONT`, `set_duration(0.9)`, C7; riding: C2(0) | none | – | none | – | – | – |
| C10 | `func_808027C4` (C19) | as C9 | `HIT_BACK`, C2(1) | none | – | none | – | – | – |
| C11 | `func_80802824` (C19) | as C9 | `HIT_RIGHT`, C2(2) | none | – | none | – | – | – |
| C12 | `func_80802884` (C19) | as C9 | `HIT_LEFT`, C2(3) | none | – | none | – | – | – |
| C13 | `func_808028E4` (C14) | r yaw, target yaw, lifecycle 20 | see F13 | none | the order of `set_duration` and the direction differs in one arm (kept) | none | – | – | the interrupts' replies |
| C14 | `func_80802D04` (kind: update) | r/w block 0, local, state; r lifecycle 20, 29 | see F14 | none | the AI's acceleration is per frame (no frame time) | none | – | – | `update_loop_sound`'s answer |
| C15 | `func_80803200` (C14) | r cars; w avoid timer, steer hold, target yaw, speed | per other car: point := position + direction(yaw − 145, 325); the car within 110 (xz): avoid timer 1, `next_unit` below 0.5 → target yaw := yaw − 65, else + 65; speed below top → + acceleration; steer hold 0.25. Then the same with yaw + 145 | none | – | none | – | – | – |
| C16 | `func_8080349C` (C14) | as C15; r target | per other car, when the avoid timer is above 0 or the target differs from its index (as floats): point at yaw + 20, 325; within 150: avoid timer 1, target yaw := yaw − 65, speed above top × 0.25 → − 2 × acceleration, hold 0.25. Then yaw − 20 with + 65 | none | the timer set by one car opens the test for the next (Q-5c8-11) | none | – | – | – |
| C17 | `func_8080372C` (C18) | r yaw; w target yaw | `signed_angle_difference` ×2 | none | ties take the second | none | – | – | – |
| C18 | `func_808037C8` (C14) | r position; w target yaw, speed, steer hold | `next_float_in(0.6, 0.75)` = f; outside ±720·f in x or z: `yaw_towards(the ROM point D_80804FA0)` = y [D], C17(`next_float_in(15, 70)` + y, y − `next_float_in(15, 70)`), speed above top × 0.5 → − acceleration, then below top × 0.5 → + acceleration, hold 0.25; inside: below top × 0.75 → + acceleration | none | – | none | – | – | – |
| C19 | `func_808039B8` (C6) | r/w both cars' positions, speeds, pushes, spins; w own bump cooldown, retarget timer | see F19 | none | the two speed factors are the C's literals 0.8999938965 and 0.6999969482 | none | – | – | – |
| C20 | `func_8080422C` (C14, C21, C22) [D: K&R, `func_80101FDC` called with the car only: the state is still in the second register] | – | `start_animation(car, state)`; states 5 to 7 `set_playback_type(Loop)`, else `Once` | none | – | none | – | – | – |
| C21 | `func_808042A4` (U4 C27) | r `kind_value`, position, partner | `of_marker` (no test, G11); `Taunt`: rivals 1, 2, 3 `start_dialog(partner, RIVAL_1/2/3_TAUNT, 4, position, 0x78)`, then as `React`; `React`: rival 1 C20(5), rival 2 (7), rival 3 (6); `Start`: C20(`AI`); `Stop`: C20(`STOPPING`) | none | car 0 ignores `Taunt` and `React` | none | – | – | – |
| C22 | `func_8080440C` (kind: first update) | w scale, push, spin, lifecycle 20, 29 | scale 0.65; domes: car 0 `set_model(0x828, the marker's animation)`, `main_player_send_interrupt_from(0x27, own marker)`, `main_player_send_interrupt(0x74)`, riding := true; rivals 1, 2, 3: C20(5, 7, 6); multiplayer: index below `player_count` → `set_player_driven(true)` | none | – | none | – | – | – |
| C23 | `func_8080455C` (kind: on remove) | r lifecycle 20 | riding: `main_player_send_interrupt(0x28)` | none | – | none | – | – | – |
| C24 | `func_8080458C` (C14 to C18) | r mode, `kind_value` | – | none | domes: car 0 60, others 50; multiplayer 60; other modes 0 | none | – | – | – |
| C25 | `func_8080460C` (C14 to C18) | as C24 | – | none | mode 0: 600 / 400; 1: 600 / 500; 2: 600 / 600; multiplayer 600; other 0 | none | – | – | – |
| C26 | `func_808046EC` (C6) [D: K&R, the actor as bytes] | as C24 | – | none | domes 800 / 600; multiplayer 600; other 0 | none | – | – | – |
| C27 | `func_8080476C` (C14) | r controller block, positions; w target, retarget timer, target yaw | see F27 | none | – | none | – | – | – |
| C28 | `chdodgemcontrol_entrypoint_2` (4a's kind table) | – | – | none | – | – | – | the descriptor (5-0 K2): update C14, follow path, draw `func_801018A4`, on remove C23, first update C22, alternative update, message C4 | – |

**F6 (drive):** diff := `signed_angle_difference(yaw, target yaw)`;
speed × 0.95; turn step := turn rate × (1.1 − |cos(diff)|) × frame time;
spin × 0.8; the position moves by direction(yaw, −40); not
`facing_target(step)` → `turn_yaw_by(step)`; yaw += spin; the position
moves by direction(yaw, 40) (the car turns about a point 40 behind its
centre); front := position + direction(yaw, 48.75); v := direction(yaw,
speed) + push, both x and z made positive. The walls, in this order, each
on the current values (the front is not recomputed): x below −629 → x
:= −629, push := direction(90, v.x × 1.25), speed 0, C5; front x below
−655 → x := −655 − direction(yaw, 48.75).x, the same push, speed 0, C5;
x above 629, front x above 655: the same with 270; z above 629 (180);
front z above 655 → z := 655 − direction(yaw, 75).z (180); z below
−629, front z below −655: with 0. Then step := (direction(yaw, speed) +
push) × frame time; position += step; push × 0.7; bump cooldown not 0 →
− frame time; C19.

**F13 (steer animation):** diff as in F6. Riding: above 10 interrupt
0x75, below −10 0x76, else 0x74; stop. Else by the animation id: diff
above 10: `DRIVE` → `TURN_LEFT`, duration 0.5, `Once`, `Forward`, start;
`TURN_RIGHT` running forward → `Backward`, then duration 3 (this arm's
order), else stopped → C8; a hit stopped → C8. Below −10: the mirror
(`DRIVE` → `TURN_RIGHT`; `TURN_LEFT` forward → duration 3, then
`Backward`). Between: `DRIVE` nothing; either turn forward → duration 3,
`Backward`, else stopped → C8; a hit stopped → C8.

**F14 (update):** rumble cooldown at least 0 → − frame time. Speed above
10: volume := `remap_unchecked(speed, top × 0.1, top, 2000, 15000)`,
`update_loop_sound(own, position, true, engine loop)`, pitch :=
`remap_unchecked(speed, top × 0.5, top, 0.85, 1.1)`, `set_source_pitch`
and `set_source_volume(truncated volume)` on the source +0x5F,
`next_unit` below 0.01 → `set_default_volume(truncated volume)`,
`play_pooled_sound(8, false, position, engine hum)`. Riding → C1. By
state: `STOPPING`: speed × 0.8. `PLAYER`: heading :=
`stick_heading_with(own, truncated yaw, Some(&mut strength)) -> i32` (main's form of 4a g3 F29 as W-7 landed: P2-25's option `strength: Option<&mut f32>`; was `stick_heading_and_strength -> (i32, f32)`, Q-5c8-8), target yaw
:= heading; speed below top → + strength × acceleration; C6; not
`player_driven` → `set_kind_state(AI)`; C13. `AI`: `player_driven` →
`set_kind_state(PLAYER)` (the frame goes on as AI); avoid timer not
above 0: C27, speed below top → + acceleration, steer hold above 0 → −
frame time, else retarget timer − frame time; avoid timer above 0: −
frame time; hold above 0: − frame time, speed below top × 0.5 → +
acceleration; else C16, C18, C15. Then C6, C13. Taunt 5:
`has_passed(0.7283)` → `play_one_shot(thud)`, `first_passed(marks 0)` →
`play_one_shot(taunt 0)`, stopped → C20(`STOPPING`); 6: marks 1, stopped;
7: marks 2, then `has_passed(0.39)` → thud, stopped. Others: nothing.

**F19 (bumps):** per other car: front := position + direction(yaw, 75),
other front := its position + direction(its yaw, 48.75); a bump when
`is_point_in_sphere` holds for (position, 182, other), (front, 156,
other), (position, 156, other front) or (front, 130, other front). Then:
the other's index equals the target (truncated) → retarget timer 0; the
other's step not longer than own → yaw_from := `yaw_between_points(other,
own)` truncated; d := diff(other's yaw, yaw_from); bump cooldown not
above 0 → `play_pooled_sound(1, false, position, bump)`, cooldown 1; the
other's hit by d: front within ±45, right (−135, −45), left (45, 135),
back beyond ±135 (C9 to C12); speed at least 150; own: car 0 in a dome
× 0.9 and push := direction(yaw_from, speed × 0.5), else × 0.7 and
direction(yaw_from, speed); the other: car 0 in a dome speed × 0.5, push
direction(yaw_from, −speed × 3), else × 0.7, −speed. Separation with
offsets direction(yaw, 48.75) of both: C3(positions, 170.625), C3(own
front, other position, 170.625) and back to the position, C3(own
position, other front, 136.5) and back, C3(both fronts, 136.5) and both
back. Rumble: C5 when diff(yaw, yaw_from + 180) is in one of the four
bands (not exactly ±45, ±135). Spin from diff(yaw, yaw_from): (−80, 10)
+0.01 × speed, (10, 80) −, (−170, −100) −, (80, 170) +; the other's from
diff(its yaw, yaw_from) with the signs swapped (own speed).

**F27 (heading):** multiplayer: retarget timer not above 0 → slot :=
`next_int_in(0, capacity)`, `Lit` → target := slot; timer :=
`next_float_in(3, 5)`; target yaw := towards the target's light position.
Domes: rivals other than self within 300 of car 0 (squared 90000, `<`):
two or more → timer not above 0: a point (`next_float_in(−600, 600)` for
x, then z; y 0), target yaw towards it, timer `next_float_in(0.5, 1.5)`;
else target yaw towards car 0.

### 2.1 Main items of the calls (plan check 5c-8, 2026-12-22)

Reach as U4 §2.1 (rule 19a; the services trait is U4's
`DodgemsServices`). The calls U4 §2.1 lists (`of_marker`, local data,
`next_unit`, `next_float_in`, `play_pooled_sound`, `start_dialog`,
`player_count`, the flag views) take the same items; the others:

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| vector, angle and scalar arithmetic (C1, C3, C6, C14 to C19, C27) | `func_800EFA4C`, `func_800EF934`, `func_800EF04C`, `func_800EE7F8`, `func_800F0064`, `func_800EF368`, `func_800EEF94`, `func_800EFB24`, `func_800EE780`, `func_800F1DCC`, `mlAbsF`, `func_800138D0`, `func_800EEB9C`, `func_800EF334`, `func_800F11E4`, `func_800EFFB4`, `func_800F1DF4`, `func_800EEB40`, `func_800EFD24` | `bt_core::math::vec3::{set, rotate_y, add_assign, copy, set_length, length, subtract, add, set_xz_direction, scale_assign, distance_squared, clear}`, `geometry::{is_point_in_circle_xz, is_point_in_sphere}`, `angle::{signed_angle_difference, yaw_between_points}`, `scalar::{abs_f32, remap_unchecked}`, `trig::cos_degrees` | direct |
| carry the player (C1) | `func_800906B0`, `func_800906DC` | `main_player::{main_player_place(&Vec3), main_player_set_rotation(&Vec3)}` | services of those names |
| interrupts (C2, C13, C22, C23) | `func_800904C8`, `func_800904F4` | `main_player::{main_player_send_interrupt(InterruptId), main_player_send_interrupt_from(InterruptId, Option<MarkerId>)}` | services; 0x27 is `InterruptId::MOUNT`; 0x28 and 0x74 to 0x76 have no public constant: module constants of the unit (the ROM's `turn_interrupts` as `InterruptId`) |
| `set_model_part(3 / 4, part)` (C4) | `func_801015D0`, `func_800DF744` | `model_draw::standard_pre_draw`; `ModelRenderWorld::set_part_selector(part, value)` | services `standard_pre_draw`, `set_part_selector(&mut self, part: i32, value: i32)` |
| `rumble(index, 0.5, 1.0)` (C5) | `func_80018820` | `bt_input::controller` constant rumble | services `start_rumble(&mut self, channel: usize, intensity: f32, duration: f32)` (the exploder's landed name) |
| frame time (C6, C14) | `func_800D8FF8` | `FrameTime::delta` | services `frame_delta` |
| turning (C6, C18) | `func_80102CF4`, `func_80102B2C`, `func_80102D78` | `Actor::{facing_target(tolerance), turn_yaw_by(max_step)}`, `rotation::yaw_towards(actor, &Vec3)` | direct |
| the animation controller (C7 to C14, C20) | `func_80104248`, `anctrl_setPlaybackType`, `func_8008B188`, `anctrl_start`, `anctrl_setIndex`, `func_8008B28C`, `anctrl_isStopped` | `ActorAnimations::of_actor_mut(actor)` and `AnimationController::{set_playback_type(PlaybackType), set_direction(Direction), start, set_animation_index, direction, is_stopped}` (reached through `AnimationWorld`) | services, one per call group of C7 to C13 (5a-5 jiggy's `play_animation_once` form), each panicking without a controller (G11, §7) |
| animation (C8 to C14, C20) | `func_80101CDC`, `func_801022E4`, `func_80101E14`, `func_80101E4C`, `func_80101FDC` | `animation::playback::{set_duration, animation_id, has_passed, first_passed(times) -> Option<usize>, start_animation}` (`AnimationWorld`) | services of those names |
| engine sound (C14) | `_subaddieaudioloop_entrypoint_4`, `func_800C31DC`, `func_800C3058`, `func_800C4B70` | `kit::audio::update_loop_sound(world, actor, position, enable, …)`; `bt_audio::sfx` pitch, volume, default volume | services `update_loop_sound`; `SoundWorld::{set_source_pitch, set_source_volume(source, volume: u32), set_default_volume}` |
| `stick_heading_and_strength(own, truncated yaw)` (C14) | `_subaddiejoy_entrypoint_2` | `actors::framework::kit::joy::stick_heading_with(world, actor, fallback: i32, magnitude: Option<&mut f32>) -> i32` (`JoyWorld`; W-7 as landed) | services `stick_heading_with(&mut self, actor: ActorIndex, fallback: i32, magnitude: Option<&mut f32>) -> i32`; the strength is read from `Some(&mut strength)` |
| quick sounds (C14) | `_subaddieaudioquick_entrypoint_2` | `kit::audio::play_one_shot` | services |
| the player's model (C22) | `func_80103140` | `model::set_model` (`ResourceWorld`) | services |
| random index (C27) | `func_800DC128` | `Rng::next_int_in` | services `next_int_in(low, high)` |
| float to int (§7) | – | `bt_core::math::float::truncate_to_i32` | direct |
| flag views (§3) | – | `LifecycleFlags::{kind_latch (bit 20), player_driven, set_player_driven, controller, kind_value}`; `TerritoryFlags::set_kind_state`; the mode `PresentationFlags::kind_index` | direct |

## 3. State (ids T…)

- **Block 0** `CarState` (T10): push +0, spin +0xC, avoid timer +0x10,
  steer hold +0x14, bump cooldown +0x18, rumble cooldown +0x1C.
- **Local** `CarLocal` (T11): speed word 3, step words 4 to 6, target
  word 7 (a float holding an index).
- **Fields:** partner (the controller), yaw, target yaw, retarget timer
  (+0x50 as a float), the loop source +0x5F, scale; `kind_value` = the
  car's index; the mode (U4 T1); lifecycle 20 = the player rides
  (`kind_latch`, view `carries_player`), 29 and 28..27 (4a g3's
  `player_driven`, `controller`), 24 (U4 C22).

## 4. Types (ids T…)

| Id | Type | Notes |
|---|---|---|
| T10 | `CarState { push: Vec3, spin, avoid_timer, steer_hold, bump_cooldown, rumble_cooldown }` | block 0 |
| T11 | `CarLocal { words: [f32; 3], speed, step: Vec3, target: f32 }` | as U1's `RaceLocal` |
| T12 | `mod state` (`AI` 2, `PLAYER` 3, `STOPPING` 4, `RIVAL_1_TAUNT` 5, `RIVAL_3_TAUNT` 6, `RIVAL_2_TAUNT` 7) | `AnimationIndex` constants |
| T13 | `mod animations` (`DRIVE` 0x105, `TURN_LEFT` 0x106, `TURN_RIGHT` 0x107, `HIT_BACK` 0x108, `HIT_RIGHT` 0x109, `HIT_LEFT` 0x10A, `HIT_FRONT` 0x10B) | left and right by the sign of the angle difference (K7) |

## 5. Functions (ids F…)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_80800044` | `carry_player(world, car)` | fn | C1 | fixed |
| F2 | `func_808000B8` | `send_turn_interrupt(world, &DodgemsData, turn)` | fn | C2 | fixed |
| F3 | `func_80801084` | `separate(world, a: Vec3, b: Vec3, radius) -> Option<(Vec3, Vec3)>` (O6: the two moved points returned; no stop point between the C's stores; the callers store them as the C's order) | fn | C3 | fixed |
| F4 | `func_8080207C` | `car_message` (hook) | hook | C4 | fixed signature |
| F5 | `func_80802104` | `bump_rumble(world, car)` | fn | C5 | fixed |
| F6 | `func_80802180` | `drive(world, car)`; helper `bounce_off_walls` | fn | C6 | fixed |
| F7 | `func_808026D0` | `play_once_forward(world, car)` | fn | C7 | fixed |
| F8 | `func_80802720` | `play_drive(world, car)` | fn | C8 | fixed |
| F9 | `func_80802764` | `play_hit_front(world, car)` | fn | C9 | fixed |
| F10 | `func_808027C4` | `play_hit_back(world, car)` | fn | C10 | fixed |
| F11 | `func_80802824` | `play_hit_right(world, car)` | fn | C11 | fixed |
| F12 | `func_80802884` | `play_hit_left(world, car)` | fn | C12 | fixed |
| F13 | `func_808028E4` | `update_steer_animation(world, car)`; helper `update_turn_animation` | fn | C13 | fixed |
| F14 | `func_80802D04` | `car_update` (hook); helpers `update_engine_sound`, `update_player`, `update_ai`, `update_taunt` | hook | C14 | fixed signature |
| F15 | `func_80803200` | `avoid_from_behind(world, car)` | fn | C15 | fixed |
| F16 | `func_8080349C` | `avoid_ahead(world, car)` | fn | C16 | fixed |
| F17 | `func_8080372C` | `steer_to_nearer(world, car, first: f32, second: f32)` | fn | C17 | fixed |
| F18 | `func_808037C8` | `keep_to_centre(world, car)` | fn | C18 | fixed |
| F19 | `func_808039B8` | `resolve_bumps(world, car)`; helper `bump` | fn | C19 | fixed |
| F20 | `func_8080422C` | `set_car_state(world, car, AnimationIndex)` | fn | C20 | fixed |
| F21 | `func_808042A4` | `command(world, car: MarkerId, CarCommand)` | fn | C21 | fixed |
| F22 | `func_8080440C` | `car_first_update` (hook) | hook | C22 | fixed signature |
| F23 | `func_8080455C` | `car_on_remove` (hook) | hook | C23 | fixed signature |
| F24 | `func_8080458C` | `acceleration(world, car) -> f32` | fn | C24 | fixed |
| F25 | `func_8080460C` | `top_speed(world, car) -> f32` | fn | C25 | fixed |
| F26 | `func_808046EC` | `turn_rate(world, car) -> f32` | fn | C26 | fixed |
| F27 | `func_8080476C` | `choose_heading(world, car)` | fn | C27 | fixed |
| F28 | `chdodgemcontrol_entrypoint_2` | `car_entry()`, `car_info()` | kind | C28 | fixed |

Views: `index(world, car) -> usize` (`kind_value`), `carries_player`.

## 6. The cut

- F14 (about 125 lines of C) splits by state into three helpers and the
  engine sound; F19 (190 lines) keeps the loop and one helper `bump` for
  the response; F6's eight wall tests are one helper.
- F24 to F26 read the car's mode and index (the controller's per-mode
  functions are U4's `DodgemsMode` methods).

## 7. Idioms

- Random draws keep their order and count (§6.1): C3 two on a tie, C14
  one per frame above speed 10, C15 one per hit cone, C18 one, plus two
  when outside (their order: K8), C27 one or two per retarget.
- Float→int: the yaw for the stick (`truncate_to_i32`), `yaw_from`, the
  target index, the volume.
- `func_80104248`'s controller without a test (G11): the methods of
  `DodgemsServices` that reach it panic without a controller.
- The two "×0.9 / ×0.7" factors are the literals as compiled (0.8999938965,
  0.6999969482), not 0.9 and 0.7.

## 8. Names (ids N…)

| Id | Item | Name |
|---|---|---|
| N1 | module | `dodgems::car` (mapping) |
| N2 | car states, animations | T12, T13 |
| N3 | the views | `carries_player` (lifecycle 20), `index` |

## 9. For the specification and the adapter

- The oracle compares block 0 and the local words: `push` as three
  floats, the timers as floats; `target` as the float it holds.
- The bump cooldown counts down only while not 0: after its first run
  out it goes on below 0 every frame (the test "not above 0" still
  holds). The specification keeps it.
- The taunts play looped (C20): their "stopped" exits are reached only
  if the controller stops the loop; kept.
- C14's AI adds the acceleration per frame, the player's state per
  stick strength; both stay.

## 10. Considered and rejected

- **One `play_hit(side)`:** the four originals differ in the animation
  and the interrupt only; they are separate functions called by the bump
  (four rows, fixed); a shared private helper is the porter's choice.
- **F3 writing through two `&mut Vec3` (the C's form):** no stop point
  lies between its stores; the moved points are returned (O6).
- **The mapping's "pure functions for unit tests":** the physics reads
  and writes the world (other cars, sounds, rumble); kept as world
  functions.

## 11. Open questions

All in `canary_mary_race.md` §11; this unit raises Q-5c8-8 and Q-5c8-11;
the plan check's Q-PC8-3 (order, D-W5-97) concerns it.

## 12. Checks

- K7: the [D] calls with missing arguments (C7 to C12, C20): the
  assembly shows the car (and the state) in the registers; and the sign
  convention of left/right (T13) against bt_core's yaw.
- K8: C18's two draws in the argument list: the assembly's order fixes
  which is drawn first.
- `cargo check` (`workers/p5/g5c8`).
