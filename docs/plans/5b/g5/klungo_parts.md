# Plan: `actors::bosses::klungo::{doors, forcefield, leave, phial, spiral}` (from `ch/klungo/doors.c`, `ch/klungo/forcefield.c`, `ch/klungo/leave.c`, `ch/klungo/phial.c`, `ch/klungo/spiral.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-5 (2026-12-22):** heading and descriptor rows give the TU paths and the second entry points in full (tool check); names aligned to main at `3c78a01` (record `claude-workspace/wave5/coord/plancheck/PC_5b-5.md` §4): `door::messages::{OPEN, CLOSE}`, `Message::DIALOG_FRAME_SHOT` (0x57), `drawn_this_frame`, `in_map_bounds`, `markers::set_draw_layer`, `draw::set_target_classes`, `markers::bounds`, `cutscene_runs`, the narrow services (§5). Ported as two units (D-W5-66; §5 marks each function): **U4** doors, forcefield, leave and phial (28 functions) after 5b-1 U1 (`impl KindState for Motion`); **U5** the spiral (9 functions) after 5c-5's `dialog_shot` unit, with the change of `kit::talk::start_dialog` to `Option<&Vec3>` as its first task (D-W5-67; PC_5b-5 M2, M7). The check's questions are §11 Q-PC5-1, -3, -7, answered provisionally.

Read with `klungo.md` §0 (the group's shared part).

## 1. Summary

The five small kinds around Klungo's fights, one submodule each of
`bosses::klungo`:

- **doors** (0x41F left, 0x420 right): the arena doors, made through
  5a-1's door library by a ROM row per map (sliding or, locked, fading);
  a locked door hums by its alpha and sparks when struck. Klungo closes
  and opens them (`door::messages::{CLOSE, OPEN}`).
- **forcefield** (0x421): the bubble Klungo raises before a volley
  (`klungo.md` §6.6); the mapping's open question "bubble or barrier"
  is answered so. A spinning sprite with a point light and a hum that
  follow the alpha; `PHASE_OVER` fades the light and the bubble out.
- **leave** (0x323): Klungo walking off after the last fight inside
  cutscene 0x5B (a line and a pod camera on a node); otherwise deleted.
- **phial** (0x422) and its **trail** (0x423): the thrown bottle aims at
  the player's predicted position, tumbles, leaves sprites in the trail
  actor and breaks on a wall hit or a shot; the trail ages up to 50
  sprites and deletes itself once dismissed and empty.
- **spiral** (0x4EC): Klungo's encounter in Spiral Mountain: he waits
  for the player in his territory, talks with a dialog shot, walks off
  along a path and sets flag 0x3C.

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. Prefixes: `d` doors, `f`
forcefield, `l` leave, `p` phial (`t` its trail), `s` spiral.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | d `chklungodoors_entrypoint_0`, `chklungodoors_entrypoint_1` | – | – | – | the two descriptors |
| C2 | d `func_80800018`; first update | local row, scale, marker kind, active | the row of `current_map`; `set_scale(row)`; draw layer 0 (`markers::set_draw_layer`); the right door: locked → `set_active(true)`, `make_fading(0xA82A, the row's flag)`, else `make_sliding(0, 90, distance, 0x122, flag)`; the left door the same with no flag; made → `set_move_time(0.7)`, `set_open_delay` (2.0 right, 0.25 left), `use_sound_preset(row)`; locked → the marker's kind := 0x331, `set_active(true)`, `set_collidable(made == Closed)` | **stop** with no row: panics "klungo door: no row for this map" (O9, P1-12, a glitch candidate; Q-5b5-10) | – |
| C3 | d `func_80800234`; update | spark timer | 5a-1's `update`; locked: `update_loop_sound(alpha > 0, hum)`, `set_loop_pitch(remap_clamped(alpha, 0, 255, 0.7, 1.4))`; state 1 and the timer expired → collidable on | – | – |
| C4 | d `func_80800300`; message | spark timer | `ACTIVATED` → `set_model(row model by the door, the marker's model field +0x16)`; `door::messages::OPEN`/`CLOSE` → locked: collidable off; `STRUCK` → `markers::bounds(argument)`'s point (`func_800EC75C`), `electric_zap`, timer 0.2, collidable off, reply 1; all but `STRUCK` then 5a-1's `on_message` | – | the argument of `STRUCK` is the striker's marker |
| C5 | f `chklungoforcefield_entrypoint_0` | – | – | – | descriptor |
| C6 | f `func_8080000C`; first update | local | spin speed := `next_float_in(30, 45)` times ±1 (`chance(0.5)` first); light: allocate, position, colour; frame animator: create, frame count 255, duration 1, keys (3); `start_fade_in`; target classes 0x40 (`draw::set_target_classes`) | – | the RNG order |
| C7 | f `func_808000F0`; update | spin | spin += speed·dt; `update_loop_sound(true)`; `set_loop_volume((i32) remap(alpha, 0, 255, 8000, 32767))`; light → `set_radii_pair(r, 2r)`, r = remap(alpha → 300..800) | – | the volume's conversion (truncation) |
| C8 | f `func_808001D4`; on remove | light, sprite | light → `reset_to_defaults`, none; sprite → `destroy`, none | – | – |
| C9 | f `func_80800228`; message | light | `klungo::messages::PHASE_OVER` (0x2C, Klungo's module constant, P1-01) → light → light := `fade_out_light(light, 2.4, 2)`; `start_fade_out_and_delete`; reply 1; else 0 | – | **[D]**: an extra argument (the actor) and the duration as bits (Q-5b5-5) |
| C10 | f `func_80800288`; draw | alpha (+0x9B) | the frame animator's frame → remap 0..255 → 0.6..1.0; the camera's rotation, its roll += spin; draw distance; alpha := `(u8)(alpha · s)`; pre-draw hook standard; `draw` (position, rotation, scale, draw offset, the model override); alpha restored | **Draw:** one model | the alpha's conversion (truncation); the oracle sees the restored alpha |
| C11 | l `chklungoleave_entrypoint_0` | – | – | – | descriptor |
| C12 | l `func_8080000C`; first update | – | `set_path_speed(300)`, `set_snap_to_floor` | – | **[D]**: no return; 300 passed as bits |
| C13 | l `func_80800038`; update | – | `follow_path`; C15 | – | **[D]**: `follow_path` is called without its argument (the actor in the register) |
| C14 | l `func_80800060`; message | – | `ACTIVATED` → `cutscene_runs(0x5B)` (`_glcutDll_entrypoint_19`) → `start_dialog(marker, 0x162E, 0x44, position, 0xAB)`, `main_enter_pod_with_node_camera(marker, 0, 6, 0x2911)`; else delete; reply 1; others 0 | – | – |
| C15 | l `func_808000F0` | – | `play_footsteps(frames)` | – | – |
| C16 | p `chklungophial_entrypoint_0`, `chklungophial_entrypoint_1` | – | – | – | the two descriptors |
| C17 | p `func_80800018`; first update | velocity, spin speeds, block 0 | `predicted_anchor_position(main, timer, 5)`; velocity := (target − position) / `flight_time`; velocity y += 400 · `flight_time`; the two spin speeds (±, random ranges; four RNG draws in order); origin := position; cue 0.15; light: allocate, colour, radii (250, 600), position; no trail (`first_of_id(0x423)`) → `defer_spawn(0x423, origin 0, 0.0, 0x32)` | – | `flight_time` 0 gives infinities (as the C) |
| C18 | p `func_80800204`; update | rotation, velocity, light | cue timer expired → the cue; state 1: yaw and pitch += dt·speeds (normalised), velocity y −= 800·dt, `move_actor(0x400007)` hit wall → C20(true); `chance(0.6)` and a trail → `drawn_point_or_position(4)`, C26(0); outside the map's bounds (not `in_map_bounds`, G3) → delete, free the light; a light → its position | – | – |
| C19 | p `func_8080038C`; message | – | `SHOT` → C20(false), reply 1; else 0 | – | – |
| C20 | p `func_808003C8` | block 0 | `model_centre`; the splash from the origin's yaw; `create_from_script` (10); two one-shots; by impact: C21 → a decal particle with its rotation (`(i16)` of the angles), the splash script, a one-shot, six trail sprites at random points with growing delays; else a puff (2); light → `fade_out_light(1.5, 2)`; delete; collidable off | – | the angle conversions; the RNG order |
| C21 | p `func_808006B4`; C20 | – | `segment_hit` from −6·dt to +3·dt along the velocity (the actor's collision filter); `yaw_and_tilt_of_vector` → `Some`; a vertical normal → `Some` (zero rotation); else `None` | – | `Option<(point, rotation)>` (O6) |
| C22 | t `func_80800820`; first update | – | – | – | empty |
| C23 | t `func_80800828`; update | block 0 | per sprite: delay expired → hold expired → frame += 15·dt; frame > 11 → **`swap_remove`**, the same index again; else height += rise·dt; state 2 and none left → delete | – | `step_timer_or_expire` per timer |
| C24 | t `func_80800980`; message | – | `DISMISS` → `start_animation(2)`, reply 1; else 0 | – | – |
| C25 | t `func_808009BC`; draw | `drawn_this_frame` | `set_drawn_this_frame(true)`; sprites → asset 0x9CF, combine mode 1, batch, keep small; per sprite with delay exactly 0: scale, roll, `draw_batched_billboard(frame truncated, 255)`; end batch | **Draw:** the batch | the frame's conversion |
| C26 | t `func_80800AEC`; C18, C20 | block 0 | full (50) → `false`; else a record zeroed, position, hold (0.55..1.25), frame 0, delay, scale (0.85..1.15), rise (40..80), roll (0..359) | – | the RNG order |
| C27 | s `chklungospiral_entrypoint_0` | – | – | – | descriptor |
| C28 | s `func_8080000C`; first update | territory | `props_of_id_and_selector(0x154, 0x33)` → `assign_territory_at` (first prop); `set_path_speed(300)`; `set_snap_to_floor` | – | no prop: see §7 |
| C29 | s `func_80800060`; update | state | 1: `player_in_territory` → `play_animation(2)`, C33(15, 48); 2: C35; 3: `follow_path`, `play_footsteps`, at the end: C34, delete, flag 0x3C; the expression update | – | – |
| C30 | s `func_8080015C`; message | – | `SHOT_END` 15 → C32(3, 1), `start_dialog(marker, 0x1638, 0xE, no target, 0xAB)`, reply 4; other shots 3; `DIALOG_ENDED` → C33(22, 48), animation 3; `DIALOG_FRAME_SHOT` → C31; `RESOURCES_ACQUIRED`/`_RELEASED` → the expression (slot 1, 0xAB); `PRE_DRAW` → `standard_pre_draw`, `set_part_selector(3, 0)` | – | no camera target: `kit::talk` d11 takes `Option<&Vec3>`, `None` here (P2-24; Q-5b5-11; missing on main, PC_5b-5 M2) |
| C31 | s `func_808002A0` | phase | 5c-5's `answer_dialog_shot` | – | wrapper (Q-5b5-2) |
| C32 | s `func_808002FC` | phase | 5c-5's `frame_for_dialog` (owner 0xC, the framing, scale, position, rotation) | – | wrapper |
| C33 | s `func_808003AC` | phase | 5c-5's `start_node_shot` with `speaker: None` (F-S3 as widened by P1-04) | – | wrapper; **[D]** `capod_2` with an extra argument |
| C34 | s `func_80800430` | phase | 5c-5's `end_shot` | – | wrapper; the result is unread by C29 |
| C35 | s `func_80800480`; C29 | – | `drawn_this_frame` set: the first-passed times → rumble (0.8, 0.3), shake (5, 0.7), the stomp; else passed 0.7 → rumble (1.0, 0.4), shake (10, 0.8), the stomp | – | – |

Exceptions: O9 on C2; O6 on C21; [D] on C9, C12, C13, C33 (Q-5b5-5).

## 3. State

| Original | Class | Becomes |
|---|---|---|
| door local words 4, 5 | game state | `KlungoDoorLocal { row, spark_timer }` (R-local) |
| door data block 0 | game state | 5a-1's `Door` (the library's) |
| forcefield local (+0x18..+0x24) | game state | `ForcefieldLocal` (R-local) |
| phial block 0 (0x14 bytes) | game state | `Phial` (R-block) |
| phial local block | game state | `Motion` with the view `flight_time` (R-motion) |
| phial target pitch, target yaw (+0x50, +0x54) | game state | the spin speeds (O3 views of 4a's fields) |
| trail block 0 (0x70C bytes) | game state | `PhialTrail { sprites: Vec<TrailSprite> }` (capacity 50) |
| spiral ids bits 8..0 | game state | 5c-5's `ShotPhase` (D2) |
| spiral data block 1 | game state | 4a g1's expression |
| the door rows, sounds, light colours, sprite keys, scripts, footstep frames, stomp times, framing | initialised data | `KlungoDoorsData`, `ForcefieldData`, `PhialData` and the spiral's framing (K6) |

## 4. Types

Declarations: `workers/p5/g5b5/src/klungo_parts.rs` (compiled).

- **T1 `KlungoDoorLocal`**: `row: u32` (word 4), `spark_timer: f32`
  (word 5).
- **T2 `KlungoDoorRow`** (0x10 bytes): `map`, `slide_distance`, `scale`,
  `model_left`, `model_right`, `open_flag` (the fight's defeat flag),
  `locked`, `sound_preset`. **T3 `KlungoDoorsData`**.
- **T4 `ForcefieldLocal`**: `light: Option<LightId>` (O4), `spin`,
  `spin_speed`, `sprite: Option<u8>` (O4: the animator's id, 0 none).
- **T5 `Phial`**: `origin`, `light: Option<LightId>`, `cue_timer`.
  **T6** `PhialMotion::flight_time` (O3 over `Motion::speed`'s storage;
  Klungo writes it, `klungo.md` §6.6).
- **T7 `TrailSprite`** (0x24 bytes: position, `hold`, `frame`, `delay`,
  `scale`, `rise`, `roll`); **T8 `PhialTrail`** (count and records as a
  `Vec`, capacity 50).
- `LOCKED_DOOR_MARKER_KIND` (0x331), `TRAIL_CAPACITY`, `TRAIL_SPRITE`
  (0x9CF), `SPIRAL_SHOT` (owner 0xC).

## 5. Functions (ids F…)

`<W>` is narrow per module (5-0 §3.5, amendment 2026-12-20): the doors
take `KlungoDoorsServices: DoorWorld` and register through
`door::DoorKindsWorld`, as main's door members do
(`JadeSnakeGroveGateServices`, `RoundDoorsServices`); the forcefield,
leave, phial and spiral take `KlungoPartsServices: ActorWorld +
ContentWorld` (or one trait per module). What they reach is the
stand-ins' list `BossWorld` + `LightingWorld` + `PhysicsWorld` +
`DialogCameraWorld`; the light calls are services methods named as
`subsystems::effects::lights::LightServices` names them. Fixed unless
(p).

**Two units (D-W5-66).** U4 is F1–F28 (`ch/klungo/doors.c`,
`ch/klungo/forcefield.c`, `ch/klungo/leave.c`, `ch/klungo/phial.c`: 28
functions); U5 is F29–F37 (`ch/klungo/spiral.c`: 9 functions). The split
follows the TUs, so the tool counts each unit alone with `--tu`:
`rest_fns.py --tu ch/klungo/doors.c ch/klungo/forcefield.c
ch/klungo/leave.c ch/klungo/phial.c` (U4: 28, 5.4 KiB) and
`rest_fns.py --tu ch/klungo/spiral.c` (U5: 9, 1.3 KiB); run on this
plan, the tool counts both (37).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1, F2 | `chklungodoors_entrypoint_0`, `chklungodoors_entrypoint_1` | `doors::left_info`, `right_info` | ported | C1 |
| F3 | `func_80800018_chklungodoors` | `doors::first_update` (helper `make_door`, p) | ported | C2 |
| F4 | `func_80800234_chklungodoors` | `doors::update` | ported | C3 |
| F5 | `func_80800300_chklungodoors` | `doors::on_message` | ported | C4 |
| F6 | `chklungoforcefield_entrypoint_0` | `forcefield::info` | ported | C5 |
| F7 | `func_8080000C_chklungoforcefield` | `forcefield::first_update` | ported | C6 |
| F8 | `func_808000F0_chklungoforcefield` | `forcefield::update` | ported | C7 |
| F9 | `func_808001D4_chklungoforcefield` | `forcefield::on_remove` | ported | C8 |
| F10 | `func_80800228_chklungoforcefield` | `forcefield::on_message` | ported | C9 |
| F11 | `func_80800288_chklungoforcefield` | `forcefield::draw` | ported | C10 |
| F12 | `chklungoleave_entrypoint_0` | `leave::info` | ported | C11 |
| F13 | `func_8080000C_chklungoleave` | `leave::first_update` | ported | C12 |
| F14 | `func_80800038_chklungoleave` | `leave::update` | ported | C13 |
| F15 | `func_80800060_chklungoleave` | `leave::on_message` | ported | C14 |
| F16 | `func_808000F0_chklungoleave` | `leave::footsteps` | ported | C15 |
| F17, F18 | `chklungophial_entrypoint_0`, `chklungophial_entrypoint_1` | `phial::phial_info`, `trail_info` | ported | C16 |
| F19 | `func_80800018_chklungophial` | `phial::first_update` | ported | C17 |
| F20 | `func_80800204_chklungophial` | `phial::update` | ported | C18 |
| F21 | `func_8080038C_chklungophial` | `phial::on_message` | ported | C19 |
| F22 | `func_808003C8_chklungophial` | `phial::shatter(world, actor, by_impact: bool)` | ported | C20 |
| F23 | `func_808006B4_chklungophial` | `phial::impact_surface -> Option<(Vec3, Vec3)>` | ported | C21 |
| F24 | `func_80800820_chklungophial` | `phial::trail_first_update` | ported (empty) | C22 |
| F25 | `func_80800828_chklungophial` | `phial::trail_update` | ported | C23 |
| F26 | `func_80800980_chklungophial` | `phial::trail_on_message` | ported | C24 |
| F27 | `func_808009BC_chklungophial` | `phial::trail_draw` | ported | C25 |
| F28 | `func_80800AEC_chklungophial` | `phial::add_trail_sprite(world, trail, position, delay) -> bool` | ported | C26 |
| F29 | `chklungospiral_entrypoint_0` | `spiral::info` | ported | C27 |
| F30 | `func_8080000C_chklungospiral` | `spiral::first_update` | ported | C28 |
| F31 | `func_80800060_chklungospiral` | `spiral::update` | ported | C29 |
| F32 | `func_8080015C_chklungospiral` | `spiral::on_message` | ported | C30 |
| F33 | `func_808002A0_chklungospiral` | `spiral::answer_dialog_shot` | **wrapper** of 5c-5's F-S5 | C31 |
| F34 | `func_808002FC_chklungospiral` | `spiral::frame_for_dialog` | **wrapper** of F-S2 | C32 |
| F35 | `func_808003AC_chklungospiral` | `spiral::start_node_shot` | **wrapper** of F-S3 | C33 |
| F36 | `func_80800430_chklungospiral` | `spiral::end_shot -> bool` | **wrapper** of F-S1 | C34 |

> **D-W5-80 (2026-12-22, provisional):** 5c-5's F-S1 (`actors::npc::jolly_roger::dialog_shot`) keeps its `ShotPhase` result; this wrapper answers `phase != ShotPhase::IDLE`. No change to 5c-5's API.
| F37 | `func_80800480_chklungospiral` | `spiral::stomp_effects` | ported | C35 |

37 originals: 33 ported, 4 thin wrappers over 5c-5's `dialog_shot`
(merged code, aliases kept); none deferred or dropped. 5c-5's
`dialog_shot` is not on main (plan check 5b-5): the spiral (U5) is
ported after 5c-5's unit, at the path that unit gives it (Q-PC5-3,
D-W5-66).

## 6. The cut

One directory `actors/bosses/klungo/` with five files (`doors.rs`,
`forcefield.rs`, `leave.rs`, `phial.rs`, `spiral.rs`); none needs a
helper beyond `doors::make_door` (p: the two branches of C2 differ only
in the flag and the open delay; O7: the same calls in the same order).
The phial's trail is in `phial.rs` (one TU, two kinds).

## 7. Idioms

- **The trail's removal copies the last record over the removed one and
  looks at the same index again**: `Vec::swap_remove` without advancing
  (REVIEW §5).
- **A trail sprite is drawn only while its delay is exactly 0.0**:
  `step_timer_or_expire` clamps to zero; keep the float equality.
- **The forcefield draws with a scaled alpha and restores it**: the
  scaled value is visible only to the draw.
- **The spiral's first update** passes the first found prop to
  `assign_territory_at`; 4a's `props_of_id_and_selector` returns a
  `Vec`, and an empty one is the C's unfilled buffer (stack contents):
  the port skips the call (**[D]**, in DEVIATIONS; the map has the
  prop).
- **The phial is deleted and then still updates its light** (the light
  is freed first, so nothing happens); keep the order.

## 8. Names (ids N…)

- N1 `KlungoDoorRow::{slide_distance, open_flag, sound_preset}`; N2
  `ForcefieldLocal::{spin, spin_speed}`; N3 `PhialMotion::flight_time`,
  `TrailSprite::{hold, rise, roll}`; N4 `phial::shatter`,
  `impact_surface` (all p).
- The trail's state 2 is "dismissed" (`trail::DISMISSED`, p).

## 9. For the specification and the adapter

- The adapter maps the door's words 4 and 5, the forcefield's local
  words (the light as the word, the sprite as the byte), the phial's
  block and `Motion`, the trail's count and 50 records (records past the
  count keep stale bytes: the adapter compares only the first `count`),
  the spiral's phase in the nine id bits.
- Stop point: C2 with no row (O9); the input is a door placed on a
  fourth map. **DEVIATIONS row (P1-12, a glitch candidate; Q-5b5-10):**
  "klungo door: no row for this map" where the console reads through
  null.
- Callback stubs: the forcefield's pre-draw hook (`standard_pre_draw`).

## 10. Considered and rejected

- **The door's row as `Option`**: the C reads through NULL; O9.
- **A fixed `[TrailSprite; 50]` with a count**: `Vec` with capacity 50
  states the same; the adapter compares the first `count`.
- **The spiral's helpers as its own copies**: they are 5c-5's copies
  without phase 3 (Q-5b5-2).

## 11. Open questions (ids Q…)

- **Q-5b5-10. The doors' missing row** (C2): stop (O9). Recommendation
  as planned.
  **Answered (2026-12-12, P1-12):** panic with a unique message ("klungo
  door: no row for this map") and a DEVIATIONS row marked as a glitch
  candidate (§9).
- **Q-5b5-11 (against 4a g3's `kit::talk` d11). The spiral starts a
  dialog without a camera target** (a null pointer); d11 takes
  `camera_target: &Vec3`. Options: (a) d11 takes `Option<&Vec3>`; (b) a
  second entry. Recommendation (a); planned so (demand G2, `klungo.md`
  §0.3).
  **Answered (2026-12-12, P2-24):** (a): d11's `Option<&Vec3>` goes into
  4a's block as (P) (wave-4 change, part A's work item); 4a's name wins.
- **Q-5b5-12 (against 4b). `func_800BFA1C`** (the phial's bounds test;
  4b lists it as "the scene's opaque box") has no Rust name. Planned
  as `in_scene_bounds(&Vec3) -> bool` (provisional); 4b names it.
  **Answered (2026-12-12, P2-26):** as planned: `in_scene_bounds` goes
  into 4b's block as (P) (wave-4 change, part A's work item); 4b's name
  wins.

Questions of the plan check 5b-5 (`PC_5b-5.md` §6; Q-PC5-1 on 0x2C is in
`klungo.md` §11 and covers the forcefield's C9 too):

- **Q-PC5-3. The spiral's four wrappers (F33–F36) need 5c-5's
  `dialog_shot`, which is not on main**; its planned home
  `actors::npc::dialog_shot` lies directly under a family prefix, so
  5c-5's check may move it. Recommendation: port the spiral as its own
  unit after 5c-5's unit; the other four modules now.
  **Answered (provisional, D-W5-66, 2026-12-22):** this plan is ported
  as U4 (doors, forcefield, leave, phial; 28) now and U5 (the spiral; 9)
  after 5c-5's `dialog_shot` unit, at the path that unit gives; no
  stand-in traits.
- **Q-PC5-7. Who changes `kit::talk::start_dialog` to take
  `Option<&Vec3>`** (G2, Q-5b5-11; main takes `&Vec3`).
  Recommendation: U5's first task (about 8 calling files).
  **Answered (provisional, D-W5-67, 2026-12-22):** the change is U5's
  first task.

## 12. Checks

- [x] Every function of the five TUs in §5 (37).
- [x] Contract rows; stop, [D] and conversions named.
- [x] Declarations compiled.
- [x] The forcefield's identity checked against Klungo's C (spawned in
  `raise_forcefield`, dismissed by `PHASE_OVER` at a volley's end).
- [x] 5a-1's door library names; 5c-5's `dialog_shot`; 4d's light and
  effect names.
- [ ] Not checked: the [D] items' assembly; the ROM values (R-1.10).
