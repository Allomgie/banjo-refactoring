# Unit plan 5a-3 U5: breakables tied to a scene, `interactables::{ice_cube, canary_mary_cage, lagoon_inn_blocked_wall, gold_snakehead, roar_grill}` (from `ch/mrsicecube.c`, `ch/canarymarycage.c`, `ch/LagoonInnBlockedWall.c`, `ch/gold/snakehead.c`, `ch/dino/roargrill.c`; decomp `dd255b2`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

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
| C1 | `func_80800018_chmrsicecube` | w word 4 (`variant`) | `set_draw_layer(DrawLayer::DEFAULT)` (`func_8010A800`); link reset; word 4 := variant − 0x32; 0 → `set_collidable(flag 0x1C5)`; ending cutscene → `play_animation(7)`, return; 0x378 set → delete | none | – | – | – | – | the empty block |
| C2 | `func_808000BC_chmrsicecube` | r state; w lifecycle 19 (Q-5a3-4; `LifecycleFlags::kind_latch_2` (provisional, D-W5-8), PS-1) | 2: C8; 3: shown := 1, creak (C11), follow, `is_stopped` → 4; 5: follow, stopped → shown := 0, 2; 6: `shake_if_drilled(10)` → C10; 7: creak, follow, shown := 1, stopped → 8. Captive some → its position := C9; follow and `bone_position(3)` → its y += the bone's height above the cube | none | – | – | – | – | – |
| C3 | `func_80800260_chmrsicecube` | r word 4 | `DIALOG_ENDED` (low half the dialog): `role_of_dialog(actor, dialog, texts)` = 1 → collidable on; `play_animation(5)`. `SHOT`: drilled → `set_active(true)`, `reset_activity_radius(true)`, `play_animation(6)`; else C10. `DIALOG_AIM_YOURSELF` (0x52, the catalogue's name): `set_shot_scaled(framing, scale)`. `ACTIVATED`: C7 some → link; else word 4 ≠ 0 or no ending cutscene → delete | none | the scale passed as bits | – | – | – | – |
| C4 | `func_808003BC_chmrsicecube` | r lifecycle 19 | `sphere_is_visible(position, scaled draw radius)` (`func_800E3E8C`; no shared world method on main yet: missing item) → captive some → `draw_with_kind(captive)`; `set_part_selector(3, shown)`; standard draw | none | – | – | – | – | – |
| C5 | `func_8080043C_chmrsicecube` | – | `nearest_to_point(position, id)` → it and its position | none | – | – | – | – | – |
| C6 | `func_8080048C_chmrsicecube` | – | `nearest_prop_with_ids_nearby(&[id], position)` (`gccubesearch_entrypoint_6`); none → none; `actor_by_placement(its placement)` → it and the prop's position | none | – | – | – | the search list the C writes (O10-like, §9) | – |
| C7 | `func_80800508_chmrsicecube` | w `Trapped`; the captive's bits | the row of word 4: target 0x1F4 → C5, else C6; found within 200 (squared < 40000) → had shadow := its behaviour 20; collidable off, prop flag clear, `freeze_animation(true)`, `set_active(false)`, lifecycle 24 := 0 (no accessor on main: missing item), lifecycle 16 (`visible`) := 0, behaviour 20 (`has_blob_shadow`) := 0, position := C9, behaviour 5 (`marker_fixed`) → `sync_marker_rotation` → its marker | none | – | – | rows 0..16 (Q-5a3-9) | – | – |
| C8 | `func_80800634_chmrsicecube` | – | `approach_by_form(actor, position, rules, texts)` | none | – | – | – | – | – |
| C9 | `func_8080066C_chmrsicecube` | – | the position, y + scale · 100 | none | – | – | – | – | the missing `return` |
| C10 | `func_808006C4_chmrsicecube` | r word 4, `Trapped` | 0 → `DialogWorld::start_dialog(0x12D3, 0x44, no camera target, own marker, no hooks, 0xA7)` (`subaddiedialog_entrypoint_11` forwards to it; the kit's `start_dialog` takes a target `&Vec3`, the cube passes none), release sound, store 0x378; captive some → link reset, collidable on, `replace_prop_flag(kind_has(0x800))` (`func_8010A654`), `freeze_animation(false)`, `set_active(!kind_has(0x80000800))`, lifecycle 24 := `kind_has(0x80000001)`, lifecycle 16 := 1, behaviour 20 := had shadow, `start_bounce(row bounce, captive)`; shatter (C11); `mark_for_deletion` | none | – | – | – | – | – |
| C11 | `func_80800818_chmrsicecube`, `func_80800898` | – | shatter: centre C9; `create_from_script(centre, position, scale, 12)`; one-shot at the centre; `spawn_hit_flash(centre, scale · 3)`. Creak: the animation's sound table at 0.1 | none | 0.1 as bits | – | – | – | – |
| C12 | `func_80800000_chcanarymarycage` | rw presentation 23..20 (counter, Q-5a3-4) | `start_animation(state)`; by the new state: 3 → for players 0..7 present and within 420 of the gather centre: drone `reset_walk`, `set_pass_through(1)`, `set_rest_on_arrival(1)`, `set_on_arrival(player notice hook, own marker)`, `walk_to(player, walk target, 200)` (4c-3's `Drone` functions; on the world traits `PartyWorld::reset_drone_walk`, `PlayerWorld::set_drone_byte_04`, `set_drone_byte_05`, `set_drone_on_arrival`, `StateMachineWorld::walk_to`), counter += 1; counter 0 → C12(4). 4 → `store_progress_flag(0, true)`, `set_collidable` | none | – | the nibble | – | – | the state parameter reused as the loop's counter |
| C13 | `func_8080018C_chcanarymarycage` | w point | 1: point := position + 60 behind; `PlayerWorld::main_player_push_out_of_cylinder(point, 440, 0, 280)`; point := position + 145 ahead, y + 150; `PlayerWorld::main_player_push_out_of_centred_box(point, 150, 300, 50)` (`func_8008FAC8`: 4c's name on main for P2-28's `set_talk_cylinder` (P)). 2: C12(3) | none | – | – | – | – | the fall-through of 2 into 4 |
| C14 | `func_80800284_chcanarymarycage`, `func_808002E0` | – | first: 0x66 set or ending cutscene → C12(4); link reset. Removal: not `in_cutscene`, flag 1 set, 0x507 clear → store 0x66, 0x507 | none | – | – | – | – | the missing `return`s |
| C15 | `func_80800338_chcanarymarycage` | w point, lifecycle 16 | one-shot; point := 300 along yaw − 100 at height 180, + position; `create_from_script(point, none, 1, 10, debris)`; `explode_at(actor, the attacker's prop position as `&ShortVec3`, 0x44)` (P2-31); lifecycle 16 := 1; store 1; C12(2) | none | – | – | – | – | – |
| C16 | `func_80800410_chcanarymarycage` | rw counter | `EXPLODED`: F1; `set_exploder_section` (1, 0), (2, 1), (3, 0); `set_exploder_speed(200, 300)`; link := the exploder's marker. `DRAW_NOW`: the reply pointer (`MessageReplies::pointer`) as the list → the alternative draw; linked some → `send_to_marker(it, DRAW_NOW, 0)`. `PRE_DRAW`: `standard_pre_draw`; `set_part_selector` 1 := 1 when state 1, else 2; (2, 0), (3, 1). `PLAYER_NOTICE`: counter −= 1, 0 → C12(4). `SHOT`: not `main_player_busy` (`func_80090270`) → C15 | none | – | the nibble | – | – | [D] `is_busy`'s argument |
| C17 | `func_80800000_chLagoonInnBlockedWall`, `func_808000C0` | r state, timer | 3: `step_timer` → F2(−100, none, 3), store 0x3A9; 2: `step_timer` → `set_control_lock(main, 0)`, `start_cutscene(0x1A7, 0x32)`, delete. First: `set_prop_flag` | none | – | – | – | – | [D] the first update's argument |
| C18 | `func_808000E0_chLagoonInnBlockedWall` | w timer | `MAP_LOADED` (0x49, P1-02): `cutscene_runs(0x32)` → timer 0.4, active, `start_animation(3)`, `main_enter_pod_with_node_camera`(own, none, 0x1C, 0x910) → 1; else 0. `TARGET_DETONATE`: collidable off; F2(100, none, 3); `set_control_lock_at(main, 2, Some(position))` → 1. `EXPLODED`: map 0xED → `start_animation(2)`, active, timer 0.8; else delete; F3(scale, wall debris, script) → 1 | none | – | – | – | – | – |
| C19 | `func_8080025C_chLagoonInnBlockedWall`, `func_80800398` | – | rubble `SHOT`: point 80 up; `create_from_script(point, none, scale · 1.2, 8)` and (…, 16); (point, point, scale, 15); `spawn_debris_column_at(actor, rubble_column())`; one-shot at the point; delete; `send_to_actor_id(0x488, TARGET_DETONATE, 0)` → 1 | none | – | – | – | – | the unused argument |
| C20 | `func_80800024_chgoldsnakehead` | w position; the marker's bit 13 (+0x28) | prop := `first_prop_with_id_near(0x1EA, position)`; 0x18B set → delete, return; plane := its position; plane z ≤ own z → the twin (id 0x10D, same variant, not itself; none: **panic**, D1): x, y := its, z mirrored across the plane; the marker bit := variant ≥ 0x33 (bit 13 of `MarkerPacked`: no accessor on main, missing item); `sync_marker_rotation`; `set_progress_counter(6, 0, 3)` | none | – | – | – | – | a missing prop: **panic**, D1 |
| C21 | `func_8080015C_chgoldsnakehead` | rw start, +0x50, +0x54, position | 2: `start_track_at(14, 0x7FBC)`, start := position, one-shot, `start_animation(3)`; 2 and 3: +0x50 (`target_pitch`) := `next_float_in` −10..10, +0x54 (`target_yaw`) := `next_float_in` −15..15, `turn_yaw_by(5)`, `turn_pitch_by(5)`, the position moves along (pitch, yaw + 90) by `next_float_in` 50..250 per s; start x + 125 < x → `start_fade_out_and_delete` | none | – | – | – | – | the fall-throughs |
| C22 | `func_808002B4_chgoldsnakehead` | r the marker bit | `set_part_selector` (1, !bit), (2, bit); standard draw | none | – | – | – | – | – |
| C23 | `func_80800324_chgoldsnakehead`, `func_808003A8` | – | `SHOT`: collidable off; `start_animation(2)`; `set_marker_fixed(false)`; active; hits := `progress_counter(6, 3)` + 1, stored; hits = 6 → `send_to_actor_id(0x10E, switch::messages::SWITCH_PRESSED, 0)` (K0c adds the constant) → 1 | none | – | the counter's 3 bits | – | – | – |
| C24 | `func_808003E0_chgoldsnakehead`, `func_80800440` | – | gate: `door::make_sliding(0, 90, 200, 0x41, 0x18B)` (door maker entry point 3, K0b) answered → `use_sound_preset(5)` (`_8`, K0b), event (0, 6, 0x10) (`_9`, 5a-1's first door unit). Top door: (…, 0x60, 0x59C) → `set_open_delay(3)` (`_6`, K0b), preset 5, event cutscene (0, 0xD) (`_12`, 5a-1), event (0, 0x2B, 0x2900) (`_9`, 5a-1); 0x59C set and cutscene 0xD not running → delete | none | – | – | – | – | – |
| C25 | `func_80800000_chdinoroargrill`, `func_80800028` | rw step (word 4) | first: step := 0, `set_draw_layer(DrawLayer::DEFAULT)`. Update: `sequence[step]` 0 → `Actor::take_presentation_latch` false → `start_animation(3)`, timer 1.9, `main_enter_pod_with_node_camera`(own, own, 0x4C, 0x810), `door::make_sliding(0, 90, scale · 170, 0, none)` (K0b) answered → `use_sound_preset(14)` (K0b); then `door::update` (door entry point 0, K0b). Else squared distance to the player ≥ 0xC5C11 → step := 0 | `squared_distance_to_player` (from about 46341) | step truncated to the index | – | – | – | – |
| C26 | `func_80800124_chdinoroargrill` | rw step; w presentation 18 | `SHOT_END` (0x0B; not in the catalogue on main: missing item) with 0x4C → store 0xA22, delete; → **3**. `SMALL_ROAR_SHORT`/`SMALL_ROAR_LONG`: the entry ≠ 0 → equal → step += 1, the next entry 0 → `start_track_at(0x10, −1)`; unequal → step := 0; → 1. `ACTIVATED`: presentation 18 (`kind_latch`) := 0 (Q-5a3-4) → 1 | none | – | – | – | – | – |
| C27 | the 9 getters: `chmrsicecube_entrypoint_0`, `chmrsicecube_entrypoint_1`, `chcanarymarycage_entrypoint_0`, `chLagoonInnBlockedWall_entrypoint_0`, `chLagoonInnBlockedWall_entrypoint_1`, `chgoldsnakehead_entrypoint_0`, `chgoldsnakehead_entrypoint_1`, `chgoldsnakehead_entrypoint_2`, `chdinoroargrill_entrypoint_0` | – | – | none | – | – | – | descriptors; the lagoon rubble's word 15 (Q-5a3-7); the doors' hooks are 5a-1's `door::update`/`on_message` | – |

The step index (C25, C26) never passes the sequence's end mark (it
advances only on a non-zero entry); the ROM table is read as it is.

## 3. State

- **T1 `Trapped`** (ice cube data block 0: `TrackedActor` link,
  `had_shadow` as a word), **T2 `IceCube`** (word 4 `variant` from 0x32,
  an integer), **T4 `Cage`** (words 0..2 `point`), **T5 `RoarGrill`**
  (word 4 `step`, a float used as an index), **T6 `Snakehead`** (words
  0..2 `start`).
- **Views:** the state, the timer, lifecycle 16 (`visible`), 19
  (`kind_latch_2` (provisional, D-W5-8)), 24 (no accessor on main); behaviour 5
  (`marker_fixed`), 20 (`has_blob_shadow`); presentation 18 (`kind_latch`)
  and 23..20 (no accessor on main) (Q-5a3-4); the marker's bit 13 (the
  snakehead's side; no `MarkerPacked` accessor on main; Q-5a3-4's rule).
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

42 originals: 35 rows of one, F1 and F24 with two, F27 with three.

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
  `first_of_id`/`next_of_id` with the cursor; the port calls 4a's
  `kit::find::first_of_id`/`next_of_id` (`ActorCursor`) in the same
  order (main has no unbounded iterator; `actors_of_id` takes a limit).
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
`roar_grill` (`RoarGrill`, `step`, `sequence`). Messages (the catalogue `Message`):
`DIALOG_ENDED`, `DIALOG_AIM_YOURSELF` (0x52), `SHOT`, `SHOT_END` (0x0B,
not in the catalogue on main yet: PC_5a-3 §5), `MAP_LOADED` (P1-02),
`TARGET_DETONATE`, `EXPLODED`, `DRAW_NOW`, `PRE_DRAW`, `PLAYER_NOTICE`,
`ACTIVATED`, `switch::messages::SWITCH_PRESSED` (K0c adds it; P1-01: 0x07 is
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

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: U1, K0b, K0c (`SWITCH_PRESSED`), 5a-1 `door` (the event setters), PS-1, PS-2.
- **M6 (D-W5-19).** "The current view sees a sphere" is PS-2's `ViewWorld::current_view_sees_sphere`.
- **M8 (D-W5-10).** `Message::SHOT_END` comes with PS-1, not with this unit.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
