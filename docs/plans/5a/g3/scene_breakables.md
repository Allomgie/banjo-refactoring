# Unit plan 5a-3 U5: breakables tied to a scene

Decomp `dd255b2`, port snapshot `af49620`. Rust: `workers/p5/g5a3/src/scene_breakables.rs`.
Group questions: `breakables.md` §11 (Q-5a3-n).

## 1. Summary

Five modules whose break starts a scene, a dialog or a door (42
functions, 1,094 lines):

- `ice_cube` (`mrsicecube.c`, 14): Hailfire Peaks' ice cubes hold a
  captive (an actor, or the actor placed at a prop); they talk to the
  player, creak, and when drilled or broken release it with a bounce.
  Variant 0 is Mildred (flags 0x1C5, 0x378).
- `canary_mary_cage` (`canarymarycage.c`, 7): shot, the cage breaks,
  gathers the players near it (4c's drone walk) and counts their
  arrivals; on removal it sets the race flags.
- `lagoon_inn_blocked_wall` (`LagoonInnBlockedWall.c`, 7): the wall and
  the rubble in front of it; the rubble's break tells the wall
  (`TARGET_DETONATE`), the wall explodes; inside the inn a short scene
  and a cutscene follow.
- `gold_snakehead` (`gold/snakehead.c`, 10): six heads counted in a
  three-bit progress counter; the sixth tells the gate (0x10E,
  `SWITCH_PRESSED`); the gate and the top door are 5a-1 doors.
- `roar_grill` (`dino/roargrill.c`, 4): opens when the small and big
  roars arrive in the table's order; then a shot, a sliding door and the
  flag.

Planned 42 of 42: merged 0; split 0; deferred 0; dropped 0.

## 2. Contract

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800018_chmrsicecube` | w word 4 (`variant`) | `set_target_class(0)`; link reset; word 4 := variant − 0x32; 0 → `set_collidable(flag 0x1C5)`; ending cutscene → `play_animation(7)`, return; 0x378 set → delete | none | – | – | – | – | the empty block |
| C2 | `func_808000BC_chmrsicecube` | r state; w lifecycle 19 (Q-5a3-4) | 2: C8; 3: shown := 1, creak (C11), follow, `is_stopped` → 4; 5: follow, stopped → shown := 0, 2; 6: `shake_if_drilled(10)` → C10; 7: creak, follow, shown := 1, stopped → 8. Captive some → its position := C9; follow and `bone_position(3)` → its y += the bone's height above the cube | none | – | – | – | – | – |
| C3 | `func_80800260_chmrsicecube` | r word 4 | `DIALOG_ENDED` (low half the dialog): `role_of_dialog(actor, dialog, texts)` = 1 → collidable on; `play_animation(5)`. `SHOT`: drilled → `set_active(true)`, `reset_activity_radius(true)`, `play_animation(6)`; else C10. `DIALOG_CAMERA`: `set_shot_scaled(framing, scale)`. `ACTIVATED`: C7 some → link; else word 4 ≠ 0 or no ending cutscene → delete | none | the scale passed as bits | – | – | – | – |
| C4 | `func_808003BC_chmrsicecube` | r lifecycle 19 | `sphere_is_visible(position, scaled draw radius)` → captive some → `draw_with_kind(captive)`; part (3, shown); standard draw | none | – | – | – | – | – |
| C5 | `func_8080043C_chmrsicecube` | – | `nearest_to_point(position, id)` → it and its position | none | – | – | – | – | – |
| C6 | `func_8080048C_chmrsicecube` | – | `nearest_prop_with_ids(&[id], position)`; none → none; `actor_by_placement(its placement)` → it and the prop's position | none | – | – | – | the search list the C writes (O10-like, §9) | – |
| C7 | `func_80800508_chmrsicecube` | w `Trapped`; the captive's bits | the row of word 4: target 0x1F4 → C5, else C6; found within 200 (squared < 40000) → had shadow := its behaviour 20; collidable off, prop flag clear, `freeze_animation(true)`, `set_active(false)`, lifecycle 24 := 0, lifecycle 16 := 0, behaviour 20 := 0, position := C9, behaviour 5 → `sync_marker` → its marker | none | – | – | rows 0..16 (Q-5a3-9) | – | – |
| C8 | `func_80800634_chmrsicecube` | – | `approach_by_form(actor, position, rules, texts)` | none | – | – | – | – | – |
| C9 | `func_8080066C_chmrsicecube` | – | the position, y + scale · 100 | none | – | – | – | – | the missing `return` |
| C10 | `func_808006C4_chmrsicecube` | r word 4, `Trapped` | 0 → `say(own marker, 0x12D3, 0x44, none, 0xA7)`, release sound, store 0x378; captive some → link reset, collidable on, `raise_prop_flag(kind_has(0x800))`, `freeze_animation(false)`, `set_active(!kind_has(0x80000800))`, lifecycle 24 := `kind_has(0x80000001)`, lifecycle 16 := 1, behaviour 20 := had shadow, `start_bounce(row bounce, captive)`; shatter (C11); `mark_for_deletion` | none | – | – | – | – | – |
| C11 | `func_80800818_chmrsicecube`, `func_80800898` | – | shatter: centre C9; `create_from_script(centre, position, scale, 12)`; one-shot at the centre; `spawn_hit_flash(centre, scale · 3)`. Creak: the animation's sound table at 0.1 | none | 0.1 as bits | – | – | – | – |
| C12 | `func_80800000_chcanarymarycage` | rw presentation 23..20 (counter, Q-5a3-4) | `start_animation(state)`; by the new state: 3 → for players 0..7 present and within 420 of the gather centre: drone `reset_walk`, `set_pass_through(1)`, `set_rest_on_arrival(1)`, `set_on_arrival(player notice hook, own marker)`, `walk_to(player, walk target, 200)`, counter += 1; counter 0 → C12(4). 4 → `store_progress_flag(0, true)`, `set_collidable` | none | – | the nibble | – | – | the state parameter reused as the loop's counter |
| C13 | `func_8080018C_chcanarymarycage` | w point | 1: point := position + 60 behind; `push_out_of_cylinder(point, 440, 0, 280)`; point := position + 145 ahead, y + 150; the talk cylinder (4c's, `set_talk_cylinder` (P), P2-28) at it (150, 300, 50). 2: C12(3) | none | – | – | – | – | the fall-through of 2 into 4 |
| C14 | `func_80800284_chcanarymarycage`, `func_808002E0` | – | first: 0x66 set or ending cutscene → C12(4); link reset. Removal: not `in_cutscene`, flag 1 set, 0x507 clear → store 0x66, 0x507 | none | – | – | – | – | the missing `return`s |
| C15 | `func_80800338_chcanarymarycage` | w point, lifecycle 16 | one-shot; point := 300 along yaw − 100 at height 180, + position; `create_from_script(point, none, 1, 10, debris)`; `explode_at(actor, the attacker's prop position as `&ShortVec3`, 0x44)` (P2-31); lifecycle 16 := 1; store 1; C12(2) | none | – | – | – | – | – |
| C16 | `func_80800410_chcanarymarycage` | rw counter | `EXPLODED`: F1; sections (1, 0), (2, 1), (3, 0); speed (200, 300); link := the exploder's marker. `DRAW_NOW`: the reply pointer as the list → the alternative draw; linked some → `send_to(it, DRAW_NOW, 0)`. `PRE_DRAW`: `standard_pre_draw`; part 1 := 1 when state 1, else 2; (2, 0), (3, 1). `PLAYER_NOTICE`: counter −= 1, 0 → C12(4). `SHOT`: not `is_busy` → C15 | none | – | the nibble | – | – | [D] `is_busy`'s argument |
| C17 | `func_80800000_chLagoonInnBlockedWall`, `func_808000C0` | r state, timer | 3: `step_timer` → F2(−100, none, 3), store 0x3A9; 2: `step_timer` → `set_control_lock(main, 0)`, `start_cutscene(0x1A7, 0x32)`, delete. First: `set_prop_flag` | none | – | – | – | – | [D] the first update's argument |
| C18 | `func_808000E0_chLagoonInnBlockedWall` | w timer | `MAP_LOADED` (0x49, P1-02): `cutscene_runs(0x32)` → timer 0.4, active, `start_animation(3)`, node camera (own, none, 0x1C, 0x910) → 1; else 0. `TARGET_DETONATE`: collidable off; F2(100, none, 3); `set_control_lock_at(main, 2, position)` → 1. `EXPLODED`: map 0xED → `start_animation(2)`, active, timer 0.8; else delete; F3(scale, wall debris, script) → 1 | none | – | – | – | – | – |
| C19 | `func_8080025C_chLagoonInnBlockedWall`, `func_80800398` | – | rubble `SHOT`: point 80 up; `create_from_script(point, none, scale · 1.2, 8)` and (…, 16); (point, point, scale, 15); `spawn_debris_column_at(actor, rubble_column())`; one-shot at the point; delete; `send_to_actor_id(0x488, TARGET_DETONATE, 0)` → 1 | none | – | – | – | – | the unused argument |
| C20 | `func_80800024_chgoldsnakehead` | w position; the marker's bit 13 (+0x28) | prop := `first_prop_with_id_near(0x1EA, position)`; 0x18B set → delete, return; plane := its position; plane z ≤ own z → the twin (id 0x10D, same variant, not itself; none: **panic**, D1): x, y := its, z mirrored across the plane; the marker bit := variant ≥ 0x33; `sync_marker`; `set_progress_counter(6, 0, 3)` | none | – | – | – | – | a missing prop: **panic**, D1 |
| C21 | `func_8080015C_chgoldsnakehead` | rw start, +0x50, +0x54, position | 2: `start_track_at(14, 0x7FBC)`, start := position, one-shot, `start_animation(3)`; 2 and 3: +0x50 := random −10..10, +0x54 := random −15..15, `turn_yaw_by(5)`, `turn_pitch_by(5)`, the position moves along (pitch, yaw + 90) by random 50..250 per s; start x + 125 < x → `start_fade_out_and_delete` | none | – | – | – | – | the fall-throughs |
| C22 | `func_808002B4_chgoldsnakehead` | r the marker bit | parts (1, !bit), (2, bit); standard draw | none | – | – | – | – | – |
| C23 | `func_80800324_chgoldsnakehead`, `func_808003A8` | – | `SHOT`: collidable off; `start_animation(2)`; `set_marker_fixed(false)`; active; hits := `progress_counter(6, 3)` + 1, stored; hits = 6 → `send_to_actor_id(0x10E, SWITCH_PRESSED, 0)` → 1 | none | – | the counter's 3 bits | – | – | – |
| C24 | `func_808003E0_chgoldsnakehead`, `func_80800440` | – | gate: `door::make_sliding(0, 90, 200, 0x41, 0x18B)` answered → sound preset 5, event (0, 6, 0x10). Top door: (…, 0x60, 0x59C) → open delay 3, preset 5, event cutscene (0, 0xD), event (0, 0x2B, 0x2900); 0x59C set and cutscene 0xD not running → delete | none | – | – | – | – | – |
| C25 | `func_80800000_chdinoroargrill`, `func_80800028` | rw step (word 4) | first: step := 0, `set_target_class(0)`. Update: `sequence[step]` 0 → `take_presentation_latch` false → `start_animation(3)`, timer 1.9, node camera (own, own, 0x4C, 0x810), `door::make_sliding(0, 90, scale · 170, 0, none)` answered → preset 14; then `door::update`. Else squared distance to the player ≥ 0xC5C11 → step := 0 | `squared_distance_to_player` (from about 46341) | step truncated to the index | – | – | – | – |
| C26 | `func_80800124_chdinoroargrill` | rw step; w presentation 18 | `SHOT_END` with 0x4C → store 0xA22, delete; → **3**. `SMALL_ROAR_SHORT`/`SMALL_ROAR_LONG`: the entry ≠ 0 → equal → step += 1, the next entry 0 → `start_track_at(0x10, −1)`; unequal → step := 0; → 1. `ACTIVATED`: presentation 18 := 0 (Q-5a3-4) → 1 | none | – | – | – | – | – |
| C27 | the 10 getters | – | – | none | – | – | – | descriptors; the lagoon rubble's word 15 (Q-5a3-7); the doors' hooks are 5a-1's `door::update`/`on_message` | – |

The step index (C25, C26) never passes the sequence's end mark (it
advances only on a non-zero entry); the ROM table is read as it is.

## 3. State

- **T1 `Trapped`** (ice cube data block 0: `TrackedActor` link,
  `had_shadow` as a word), **T2 `IceCube`** (word 4 `variant` from 0x32,
  an integer), **T4 `Cage`** (words 0..2 `point`), **T5 `RoarGrill`**
  (word 4 `step`, a float used as an index), **T6 `Snakehead`** (words
  0..2 `start`).
- **Views:** the state, the timer, lifecycle 16, 19, 24; behaviour 5, 20;
  presentation 18 and 23..20 (Q-5a3-4); the marker's bit 13 (the
  snakehead's side; 4a g3's marker accessor or Q-5a3-4's rule).
- **Content (K6):** `IceCubeData` (rows, approach rules, texts, framing,
  sounds, shatter), `CageData` (gather centre, walk target, debris,
  sound), `BlockedWallData`, `SnakeheadData`, `RoarGrillData`
  (`sequence`).

## 4. Types

- **T3 `CaptureRow { target, bounce_row }`** (ROM, R-rows).
- States of the cage as `AnimationIndex` constants (`CLOSED` 1,
  `BREAKING` 2, `GATHERING` 3, `OPEN` 4, N12); the ice cube's states
  (2..8) stay numbers named in place (preferred: `TALKING`, `THAWING`,
  …: the porter names them from the C's use, N12).
- `rubble_column()` returns 4d's `DebrisColumn` from code literals.
- Constants: `ACTOR_TARGET` 0x1F4, `MILDRED_TOUCHABLE` 0x1C5,
  `MILDRED_FREED` 0x378, `CAGE_BROKEN` 1, `READY_TO_RACE` 0x66, `FREED`
  0x507, `WALL` 0x488, `WALL_GONE` 0x3A9, `INN_MAP` 0xED, `HEAD` 0x10D,
  `GATE` 0x10E, `GATE_OPEN` 0x18B, `TOP_DOOR_OPEN` 0x59C, `HITS` 6,
  `MIRROR_PROP` 0x1EA, `roar_grill::OPENED` 0xA22, `OPENING_SHOT` 0x4C.

## 5. Functions

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chmrsicecube_entrypoint_0`, `_1` | `ice_cube::mildred_entry`/`entry` (+ infos) | pub | C27 | fixed |
| F2 | `func_80800018_chmrsicecube` | `ice_cube::first_update` | hook | C1 | fixed |
| F3 | `func_808000BC_chmrsicecube` | `ice_cube::update` | hook | C2 | fixed |
| F4 | `func_80800260_chmrsicecube` | `ice_cube::on_message` | message hook | C3 | fixed |
| F5 | `func_808003BC_chmrsicecube` | `ice_cube::draw` | draw hook | C4 | fixed |
| F6 | `func_8080043C_chmrsicecube` | `find_actor(world, cube, id) -> Option<(ActorIndex, Vec3)>` | private | C5 | preferred |
| F7 | `func_8080048C_chmrsicecube` | `find_by_prop(world, cube, id) -> Option<(ActorIndex, Vec3)>` | private | C6 | preferred |
| F8 | `func_80800508_chmrsicecube` | `capture(world, cube) -> Option<MarkerId>` | private | C7 | preferred |
| F9 | `func_80800634_chmrsicecube` | `approach(world, cube)` | private | C8 | preferred |
| F10 | `func_8080066C_chmrsicecube` | `hold_point(world, cube) -> Vec3` | private | C9 | preferred |
| F11 | `func_808006C4_chmrsicecube` | `release(world, cube)` | private | C10 | preferred |
| F12 | `func_80800818_chmrsicecube` | `shatter(world, cube)` | private | C11 | preferred |
| F13 | `func_80800898_chmrsicecube` | `creak(world, cube)` | private | C11 | preferred |
| F14 | `func_80800000_chcanarymarycage` | `set_state(world, actor, state)` | private | C12 | preferred |
| F15 | `func_8080018C_chcanarymarycage` | `canary_mary_cage::update` | hook | C13 | fixed |
| F16 | `func_80800284_chcanarymarycage` | `canary_mary_cage::first_update` | hook | C14 | fixed |
| F17 | `func_808002E0_chcanarymarycage` | `canary_mary_cage::on_removal` | hook | C14 | fixed |
| F18 | `func_80800338_chcanarymarycage` | `broken(world, actor, attacker)` | private | C15 | preferred |
| F19 | `func_80800410_chcanarymarycage` | `canary_mary_cage::on_message` | message hook | C16 | fixed |
| F20 | `chcanarymarycage_entrypoint_0` | `canary_mary_cage::entry`/`info` | pub | C27 | fixed |
| F21 | `func_80800000_chLagoonInnBlockedWall` | `lagoon_inn_blocked_wall::update` | hook | C17 | fixed |
| F22 | `func_808000C0_chLagoonInnBlockedWall` | `lagoon_inn_blocked_wall::first_update` | hook | C17 | fixed |
| F23 | `func_808000E0_chLagoonInnBlockedWall` | `lagoon_inn_blocked_wall::on_message` | message hook | C18 | fixed |
| F24 | `chLagoonInnBlockedWall_entrypoint_0`, `_1` | `entry`/`info`, `rubble_entry`/`rubble_info` | pub | C27 | fixed |
| F25 | `func_8080025C_chLagoonInnBlockedWall` | `rubble_broken(world, actor)` | private | C19 | preferred |
| F26 | `func_80800398_chLagoonInnBlockedWall` | `lagoon_inn_blocked_wall::rubble_on_message` | message hook | C19 | fixed |
| F27 | `chgoldsnakehead_entrypoint_0`, `_1`, `_2` | `gold_snakehead::head_entry`/`gate_entry`/`top_door_entry` (+ infos) | pub | C27 | fixed |
| F28 | `func_80800024_chgoldsnakehead` | `head_first_update` | hook | C20 | fixed |
| F29 | `func_8080015C_chgoldsnakehead` | `head_update` | hook | C21 | fixed |
| F30 | `func_808002B4_chgoldsnakehead` | `head_draw` | draw hook | C22 | fixed |
| F31 | `func_80800324_chgoldsnakehead` | `head_hit(world, actor)` | private | C23 | preferred |
| F32 | `func_808003A8_chgoldsnakehead` | `head_on_message` | message hook | C23 | fixed |
| F33 | `func_808003E0_chgoldsnakehead` | `gate_first_update` | hook | C24 | fixed |
| F34 | `func_80800440_chgoldsnakehead` | `top_door_first_update` | hook | C24 | fixed |
| F35 | `func_80800000_chdinoroargrill` | `roar_grill::first_update` | hook | C25 | fixed |
| F36 | `func_80800028_chdinoroargrill` | `roar_grill::update` | hook | C25 | fixed |
| F37 | `func_80800124_chdinoroargrill` | `roar_grill::on_message` | message hook | C26 | fixed |
| F38 | `chdinoroargrill_entrypoint_0` | `roar_grill::entry`/`info` | pub | C27 | fixed |

42 originals: 34 rows of one, F1 and F24 with two, F27 with three.

## 6. The cut

| Module | File | Functions | C lines |
|---|---|---|---|
| `interactables::ice_cube` | `ice_cube.rs` | 14 | 378 |
| `interactables::canary_mary_cage` | `canary_mary_cage.rs` | 7 | 206 |
| `interactables::lagoon_inn_blocked_wall` | `lagoon_inn_blocked_wall.rs` | 7 | 198 |
| `interactables::gold_snakehead` | `gold_snakehead.rs` | 10 | 222 |
| `interactables::roar_grill` | `roar_grill.rs` | 4 | 90 |

## 7. Idioms

- **Library use (N-16):** the lagoon wall uses F2 (twice) and F3; the
  cage and the ice cube do not use F3 (their bursts have a target and a
  count). No other R-lib helper here.
- **The ice cube's search list (C6):** the C writes the id into a
  one-entry list in `.data` before the search; the port passes `&[id]`
  (no module variable); the adapter writes the last id into the list for
  the comparison (O10-like; preferred).
- **The cage's counter** is the presentation nibble 23..20 (wraps in 4
  bits: at most 8 players, no wrap in play).
- **The snakehead's mirror (C20):** the twin search is
  `first_of_id`/`next_of_id` with the iterator; the port iterates
  `actors_of_id_all(0x10D)` in the same order (preferred; the porter
  checks the order against 4a's find).
- **The grill's step** is a float stored and used as an index (`as
  usize` after truncation), as the C.
- **Doors:** 5a-1's `door` functions; the C's "answered" test is 5a-1
  T4's non-`Deleted` result.

## 8. Names

`ice_cube` (`Trapped`, `IceCube`, `CaptureRow`, `find_actor`,
`find_by_prop`, `capture`, `approach`, `hold_point`, `release`,
`shatter`, `creak`); `canary_mary_cage` (`Cage`, `set_state`, `broken`);
`lagoon_inn_blocked_wall` (`rubble_broken`, `rubble_column`);
`gold_snakehead` (`Snakehead`, `head_…`, `gate_…`, `top_door_…`);
`roar_grill` (`RoarGrill`, `step`, `sequence`). Messages:
`DIALOG_ENDED`, `DIALOG_CAMERA`, `SHOT`, `SHOT_END`, `MAP_LOADED` (P1-02),
`TARGET_DETONATE`, `EXPLODED`, `DRAW_NOW`, `PRE_DRAW`, `PLAYER_NOTICE`,
`ACTIVATED`, 5a-2's `switch::messages::SWITCH_PRESSED` (P1-01: 0x07 is
a module constant), `SMALL_ROAR_SHORT`/`SMALL_ROAR_LONG` (4d T3 N4;
P1-03).

## 9. For the specification and the adapter

- **Oracle trials:** each ice-cube row captured (in and out of the 200
  range), talked to, drilled, broken (Mildred and another); the ending
  cutscene on and off; the cage shot with 0..2 players in the gather
  circle, their arrivals, `DRAW_NOW` with and without the link; removal
  in and out of a cutscene; the lagoon rubble shot, the wall in the inn
  and outside; the snakeheads on both sides of the plane, six hits, the
  doors with their flags; the roar sequence right, wrong, and the
  player leaving (distance 900).
- **Assembly checks:** the missing `return`s (C9, C14); C17's and C16's
  register-only arguments; the scale and 0.1 passed as bits.
- **Adapter:** `Trapped`, `IceCube`, `Cage`, `RoarGrill`, `Snakehead`;
  the ice cube's search list (§7); the data references.

## 10. Considered and rejected

- **The ice cube's states as an enum:** they are animation indices that
  `play_animation` receives (N12: constants).
- **The cage's counter as a local word:** it lives in the presentation
  word in the original and other code may read it (Q-5a3-4's accessor).
- **The search list as a module variable:** written before each use,
  never read elsewhere; a slice keeps the port free of the `.data` word.
- **A `Roar` enum for the sequence:** the entries are message numbers
  compared with the message; the constants of `messages` serve.

## 11. Open questions

Q-5a3-1 (the cage's `explode_at`), Q-5a3-3 (roar names, `DRAW_NOW`),
Q-5a3-4 (the bits listed in §3), Q-5a3-7 (the rubble's word 15),
Q-5a3-9 (the ice cube's 17 rows), Q-5a3-12 (the cage's talk cylinder).
All in `breakables.md` §11, answered there (2026-12-12): P2-31, P1-03,
P1-17, P3-11, P2-09, P2-28.

## 12. Checks

- [x] All 42 functions read in full; each listed once.
- [x] Contract complete; the stop point of the grill's distance noted;
      the panics (D1) listed.
- [x] Thresholds: 40000 (the capture), 420 (the gather circle), 125 (the
      head's fade), 0xC5C11 (the grill), the cutscene tests (§9).
- [x] Tables as ROM references; code literals as constants.
- [x] O4: `capture` and the finds `Option` with one test each.
- [x] No `&mut` output (the finds return the position); no stop-point
      exception.
- [x] No duplicate type (grepped for `Trapped`, `IceCube`, `Cage`,
      `RoarGrill`, `Snakehead`).
- [x] One representation per concept; names without positions.
- [x] Originals over 80 lines: none; no signature over seven parameters
      (the debris column is 4d's struct).
- [x] No bodies, formulas, quoted C, initialised values.
- [x] Declarations compile (`cargo check`, 0 errors, 0 warnings).
