# Plan: `actors::enemies::eyeball_plant` (from `ch/fantasy/eyeball.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-3 (2026-12-22):** the callees, messages, flag accessors, bounds and module paths are aligned with main (the checkout of 2026-12-22); the record of every change (old → new), the items main lacks (M1–M6) and the questions PC-5b3-1 to PC-5b3-5 (answered provisionally by D-W5-62 to D-W5-64, 2026-12-22) is `claude-workspace/wave5/coord/plancheck/PC_5b-3.md`. The plan's own questions keep their history: where an Answered line names a (P) item that main now has under another name, main's name in the plan's tables wins. Bounds follow rule 19a as `anemone.md` §0.1 states it; the shared `lob` helper is `actors::enemies::gargoyle::lob`.

Read `anemone.md` §0 first (the group's pattern, flag views, messages,
the shared `lob` helper of §0.1).

## 1. Summary

The **eyeball plants** of Cloud Cuckooland (actor 0x482) and their
**seeds** (actor 0x483). A plant sleeps until a noticeable player comes
within 5000; it opens (the first time with a camera tour round the plant
and a dialog), watches the player with its eye bone and spits a seed
(a lobbed shot, as the gargoyle's fireball) at a player between 500 and
5000 away, at a cooldown of half a second per plant still awake. It
closes again when the player can no longer be seen (a 4c player test).
An egg makes its eye wobble for two seconds; a strike (`STRUCK`) wilts
it: it bursts into seed debris and dies, fading out.

One plant (variant 50, while the jiggy 0x4C is not yet out) **holds the
jiggy**: on activation it spawns the jiggy, carries it on its eye
(non-collidable, linked through `kit::link`), and drives the camera when
struck. Wilting, it hands the jiggy and the camera over to the living
plant with the lowest variant, whose camera fades the jiggy back in; the
last plant leaves the jiggy collectable where it falls, plays a jingle
and goes.

One K2 module; the seed is its child module `eyeball_plant::seed`.

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. `p:` the plant's rows, `s:` the
seed's.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chfantasyeyeball_entrypoint_0`, `chfantasyeyeball_entrypoint_1` | – | – | – | the descriptors (§6.1) |
| C2 | p `func_80800000`; first update | local, lifecycle 19, 20, block 0 | `collected_state(JIGGY, 1)` (`func_800D0B68`; P1-24's name, 5-0's `spawned_state` was swapped) nonzero → `mark_for_deletion`, return; `holds_jiggy` := variant 50 and the state zero; C7 into the intro view, then into the takeover view; `camera_held` := false; the link cleared; wobble 0 | **Draw:** C7's | – |
| C3 | p `func_808000D8`; update | §6.2 | §6.2 | callees'; **Draw:** SPIT's pitch | all 64 states |
| C4 | p `func_80800950`; C3, C5, C6 | §6.3 | §6.3; `play_animation(state)` | – | – |
| C5 | p `func_80800B68`; message | §6.4 | §6.4 | – | – |
| C6 | p `func_80800F78`; C4 (DEAD with a successor) | lifecycle 20 of both | own `holds_jiggy` := false; the successor's := true; C4(successor, TAKE_OVER); `TrackedActor::copy_to(own link, successor's link)` | – | the C passes the actors as byte pointers |
| C7 | p `func_808010B0`; C2 | – | yaw from `next_unit() × 360`, elevation `next_unit() × 20 + 20`; up to 12 yaws 30 apart: `set_direction(elevation, yaw, 2500)` + position; `GeometryWorld::map_segment_hit(position, point, normal, 0)` none → stop | **Draw:** two | after 12 hits the yaw is start + 360 (the C) |
| C8 | p `func_808011D0`; C3 | camera | `set_direction(pitch, yaw, 2000 + 500 × blend)` + position; the target 224 × scale above; `look_rotation`; the camera view's `set_position_and_rotation` | – | – |
| C9 | p `func_80801290`; C4 | timer, lifecycle 19 | `kit::util::reset_activity_radius(true)`; timer := 2.708; `camera_held`; unless told to skip: `send_interrupt(main, 0x6B)`, 4b `set_main_camera_mode(1)`, `set_control_lock(main, 2)` | – | the second parameter is unread (the C) |
| C10 | p `func_80801314`; C3 | lifecycle 19 | `set_control_lock(main, 0)`; `kit::util::reset_activity_radius(false)`; `send_interrupt(main, 0x6C)`; `set_main_camera_mode(2)`; `camera_held` := false | – | – |
| C11 | p `func_80801378`; C3 | the jiggy's position | the jiggy not collected (`collected_state` zero, P1-24) and drawn: the linked actor some → its position := the eye point − 48 in y; 4b `push_main_player_out_of_actor_sphere(jiggy)` | – | – |
| C12 | p `func_808013F8`; C3 | `target_yaw`, `target_pitch`, the bone overrides | §6.2 (the eye) | – | – |
| C13 | p `func_808016B4`; C4 | – | `actors_of_id(PLANT_ID, 10)`: the count of state below WILT, × 0.5 | – | ten at most (the C's buffer) |
| C14 | p `func_80801740`; C3, C5, C11, C12 | – | drawn → `skeleton::model_point(actor, 4)`; else the position + 224 × scale up | – | – |
| C15 | p `func_808017B4`; C3 | – | `distance_to_player` in [500, 5000] | – | **[D]** no return in range (§7) |
| C16 | p `func_80800FEC`; C4 (WILT) | local word 7 | `actors_of_id(PLANT_ID, 15)`: of the others below WILT, the lowest variant (below 255; the first wins ties) → its marker, true; none → none, false | – | – |
| C17 | s `func_8080182C`; the seed's update | `Motion`, rotation | §6.2 (the seed) | C19's; **Draw:** the trail's asset | – |
| C18 | s `func_80801A50`; message | – | §6.4 | – | – |
| C19 | s `func_80801BC4`; C17, C18 | – | eight times: `run_script(new, position, at or position, 1, debris script)`, `set_asset(0x9DF + i)`, `spawn(3)`; `explode_skeleton_at(seed, at or position)`; `play_packed_positional_sound` | **Draw:** the emitters' | – |

Exceptions: O9 at C3 (TAKE_OVER, HAND_OVER: the fade through an absent
link, §6.2); none of O6, O7.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| plant local words 0..7 | game state | `EyeballLocal { takeover: ViewAngles, intro_pitch, spit_cooldown, intro_yaw, fade_timer, wobble_timer: f32, successor: Option<MarkerId> }` (R-local; word 7 holds a marker pointer as an `i32`: O14) with `ViewAngles { pitch, yaw }` |
| plant data block 0 (8 bytes, the descriptor's size) | game state | `TrackedActor` (`kit::link`): the jiggy |
| plant timer (+0x58) | game state | the camera's time (2.708, 1.5) and the fades |
| plant `target_yaw`, `target_pitch` | game state | the eye's eased yaw and pitch (O3 views `eye_yaw`, `eye_pitch`) |
| plant lifecycle 19, 20; presentation 2; behaviour 15..7; +0x9B | game state | `camera_held` (D1's accessor), `holds_jiggy` (5-0's `kind_latch`), suspended, the **variant** (5-0 N22), the alpha (4a's `set_alpha_and_stop_fade`, `Actor::alpha`) |
| seed local words 0..7, timer, `target_yaw`, `target_pitch` | game state | `Motion` with the lob views (§0.1: start, elapsed, velocity, arc height), the flight time, the spin rates |
| `D_80801F28`, `D_80802008` | initialised data | the descriptors |
| animation table, ice list, burst script, trail script, hum, debris script | initialised data | `EyeballPlantData {…}` |

## 4. Types

Declarations: `workers/p5/g5b3/src/eyeball_plant.rs` (compiled).

- **T1 `EyeballLocal`**, **T2 `ViewAngles`** (§3).
- **T3 states.** `eyeball_plant::state::{SLEEP 1, WAKE 2, WATCH 3,
  CLOSE 4, SPIT 5, TAKE_OVER 6, WILT 7, HAND_OVER 8, DEAD 9,
  WILT_AWAKE 10, HAND_OVER_AWAKE 11, DEAD_AWAKE 12}` (p: 7..9 from a
  closed plant, 10..12 from an open one).
- **T4 constants:** `PLANT_ID`, `SEED_ID`, `JIGGY` (0x4C, category 1),
  `HOLDER_VARIANT` (50), the flags (0x6EC intro seen, 0x6D4, 0x6D5,
  0x6BD dialogs), the texts (0x141A to 0x141C, portrait 0x22), the
  interrupts (0x6B, 0x6C), the jingles (0x18, 0xE), the ranges (5000,
  500), the camera's times (2.708, 1.5) and distances (2500, 2000, 500),
  the eye bone point (4), the eye's bones (0x2C, 1), the keep-out
  sphere (456, 224, mask 0xE), the seed's lob (1200, 500..5000 →
  100..600, +40), life (5), radius (33 × scale), the debris assets
  (0x9DF and up).

## 5. Functions (ids F…)

`<W>` is `EyeballPlantWorld` (K3; adds 4d L9's `DeflectWorld`, 4b's
camera view and mode, `ProgressWorld`, `MusicWorld`, the collectibles,
the `kind_latch_2` accessor of P1-17). Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chfantasyeyeball_entrypoint_0` | `eyeball_plant::info` (and `entry`) | ported | C1 |
| F2 | `func_80800000_chfantasyeyeball` | `eyeball_plant::first_update` | ported | C2 |
| F3 | `func_808000D8_chfantasyeyeball` | `eyeball_plant::update` | ported | C3 |
| F4 | `func_80800950_chfantasyeyeball` | `eyeball_plant::set_state` | ported | C4 |
| F5 | `func_80800B68_chfantasyeyeball` | `eyeball_plant::on_message` | ported | C5 |
| F6 | `func_80800F78_chfantasyeyeball` | `eyeball_plant::hand_over(world, from, to: ActorIndex)` | ported | C6 |
| F7 | `func_80800FEC_chfantasyeyeball` | `eyeball_plant::find_successor -> bool` | ported | C16 |
| F8 | `func_808010B0_chfantasyeyeball` | `eyeball_plant::pick_view(world, actor) -> ViewAngles` | ported (O6: returned) | C7 |
| F9 | `func_808011D0_chfantasyeyeball` | `eyeball_plant::view_camera(world, actor, view: ViewAngles, blend)` | ported | C8 |
| F10 | `func_80801290_chfantasyeyeball` | `eyeball_plant::hold_camera(world, actor, skip_lock: bool)` | ported | C9 |
| F11 | `func_80801314_chfantasyeyeball` | `eyeball_plant::release_camera` | ported | C10 |
| F12 | `func_80801378_chfantasyeyeball` | `eyeball_plant::carry_jiggy` | ported | C11 |
| F13 | `func_808013F8_chfantasyeyeball` | `eyeball_plant::turn_eye` | ported | C12 |
| F14 | `func_808016B4_chfantasyeyeball` | `eyeball_plant::spit_cooldown -> f32` | ported | C13 |
| F15 | `func_80801740_chfantasyeyeball` | `eyeball_plant::eye_point -> Vec3` | ported (O6) | C14 |
| F16 | `func_808017B4_chfantasyeyeball` | `eyeball_plant::in_spit_range -> bool` | ported | C15 |
| F17 | `chfantasyeyeball_entrypoint_1` | `eyeball_plant::seed::info` (and `entry`) | ported | C1 |
| F18 | `func_8080182C_chfantasyeyeball` | `eyeball_plant::seed::update` | ported | C17 |
| F19 | `func_80801A50_chfantasyeyeball` | `eyeball_plant::seed::on_message` | ported | C18 |
| F20 | `func_80801BC4_chfantasyeyeball` | `eyeball_plant::seed::burst(world, seed, at: Option<&Vec3>)` | ported | C19 |
| F21 | – | `eyeball_plant::intro_view(world, actor, step: bool)` (the step of the timer, the blend 2.708 → 0, F9 with the intro angles: seven sites), `wilt_arm`, `hand_over_arm`, `dead_arm` (F3's arms) | helpers (cut) | C3 |

20 originals: all ported; helper F21 cut. F8 is called twice in a row
in the C with the intro's words first: kept in that order (two draws
each).

## 6. The cut

### 6.1 The descriptors

| Kind | update | alt. | draw | remove | handlers | first update | message | data |
|---|---|---|---|---|---|---|---|---|
| plant (0x482) | F3 | std | `draw_with_message_setup` | – | std | F2 | F5 | `EyeballLocal`; block 0 (8 bytes) |
| seed (0x483) | F18 | std | `draw_with_message_setup` | – | std | – | F19 | `Motion` |

### 6.2 The updates

**Plant** (F3). First 4d L9's `keep_out_of_sphere(position, scale ×
456, scale × 224, PLAYERS | CAMERA | EGGS)`; suspended → return. By
state:

- SLEEP: `noticeable_player_within(position, 5000)` and the 4c player
  test `func_800F6720` (Q-5b3-12) → WAKE.
- WAKE: stopped → WATCH. Intro not seen (flag 0x6EC) → F21
  `intro_view(step)`. Sounds at 0.4, else at 0 (packed).
- WATCH: intro not seen → the timer stepped: running or `camera_held` →
  `intro_view` (no step); else F11, set 0x6EC. Seen and the player
  within 5000: the test fails → CLOSE; else `step_timer_or_expire(
  spit_cooldown)` and F16 → SPIT.
- CLOSE: stopped → SLEEP.
- SPIT: at 0.55 → a packed sound with the pitch `next_float_in(1.15,
  1.25)` × 1023 in its pitch field (**Draw**), `defer_message(1)` (the
  seed); else stopped → WATCH.
- WILT, WILT_AWAKE (F21 `wilt_arm`): stopped → a holder with a
  successor → HAND_OVER(_AWAKE); a holder without → the jiggy (the
  link's actor) `set_collidable(true)`, DEAD(_AWAKE); not a holder →
  DEAD(_AWAKE). A holder → `intro_view(step)`. At 0.35: eight emitters
  of 3 at the eye point (assets 0x9DF + i, `run_script(…, 3.0, burst
  script)`); a packed sound; `defer_message(2)` (the burst).
- HAND_OVER, HAND_OVER_AWAKE (F21 `hand_over_arm`): the linked jiggy;
  the timer expired → DEAD(_AWAKE); else `intro_view` (no step); the
  jiggy's alpha := `remap_clamped(timer, 1.5, 0, 255, 0)` (truncated).
- TAKE_OVER: the linked jiggy; the timer expired → F11, SLEEP; blend :=
  `remap_clamped(timer, 1.5, 0, 0, 1)`; the jiggy's alpha := blend × 255;
  F9 with the takeover angles and the blend.
- DEAD, DEAD_AWAKE (F21 `dead_arm`): a holder → both timers stepped;
  `camera_held` clear → F11, `start_track_if_free(0x18)`,
  `mark_marker_for_deletion`, return; else `intro_view` (no step). Not a
  holder → the fade timer expired → `mark_marker_for_deletion` (the
  update goes on). Then the alpha := `remap_clamped(fade_timer, 1.5, 0,
  255, 0)`.

The fade in TAKE_OVER and HAND_OVER goes through the linked actor
without a test: an absent jiggy is a store through null in the C (the
stop; O9 case: the jiggy removed while a plant is in one of these
states; not reachable while it is non-collidable).

Then F13; 4b `push_players_out_of_actor(actor, position, 0.75)`; not
DEAD and a holder → F12.

**Eye** (F13): `bone_overrides_of(marker, 3)` some and the state below
WILT: the eye point, the player's position, `pitch_and_yaw_between_
points`; a pitch in (180, 310) → 320; SLEEP or CLOSE → pitch :=
`normalize_degrees(80 − pitch)`, else `(45 − pitch)`; yaw :=
`normalize_degrees(yaw − own yaw)`; `eye_yaw`, `eye_pitch` :=
`turn_towards_damped(…, 0.75, 2 dt, 90 dt)`; the overrides reset, weight
1, bone 0x2C rotated by the pitch, bone 1 by the yaw. The wobble timer
not expired (stepped) → w := `remap_clamped(wobble, 2, 0, 1, 0)`; bone
1 scaled by (1 + 0.25 w sin(1800 w), 1 + 0.25 w sin(2520 w), 1 + 0.25 w
sin(1080 w)).

**Seed** (F18): `count_up_to_limit(elapsed, 5)` → F20(none), return.
The previous position; `lob::step` (§0.1). `map_ray_hit(previous,
position, filter 0x20020, scale × 33)` → `start` := the reflected point
(as the fireball's), F20(start), return. `update_loop_sound(on, hum)`;
one emitter: `set_asset(0x9DF + next_int_in(0, 9))` (**Draw**),
`run_script(…, 1, trail script)` (no spawn: the C); the spin by the
rates × dt.

### 6.3 Entering a state (F4)

- WAKE: intro not seen → F10(skip: false); flag 0x6D4 clear → set it,
  `kit::talk::start_dialog(marker, 0x141A, 0xF, position, 0x22)`.
- WATCH: `spit_cooldown` := F14.
- WILT, WILT_AWAKE: a holder and 0x6D5 clear → set, say 0x141B; a
  packed sound; a holder → F7, F10(false) (the time 2.708).
- HAND_OVER(_AWAKE): `play_packed_sound` (non-positional).
- TAKE_OVER: `play_packed_sound`; `kit::util::reset_activity_radius(true)`; F10(skip:
  true), timer 2.708 (the 1.5 the C passes is unread).
- DEAD(_AWAKE): a holder: a successor → F6(own, `of_marker(successor)`);
  else 0x6BD clear → set, say 0x141C. `camera_held` := false;
  `fade_timer` := 1.5.

Then `play_animation(state)`.

### 6.4 The message hooks

| Message | Plant (F5) | Seed (F19) |
|---|---|---|
| `STRUCK` (0x3F) | SLEEP, WAKE, CLOSE, TAKE_OVER → WILT; WATCH, SPIT → WILT_AWAKE; the jiggy not collected (`collected_state` zero, P1-24) → `start_track_if_free(0xE)` | the argument marker has an actor → F20(its position), else F20(none) |
| `SHOT` (0x40) | the wobble at or below 0 and not suspended → a packed sound; wobble := 2 | – (0) |
| `ICE_CHUNKS` (0x38) | `set_pointer(the ice list)`; reply **7** | – (0) |
| `AFTER_LOOP` (0x3D) | by the argument: 0 → the jiggy neither collected nor spawned (`collected_state` zero and not `is_spawned`, P1-24) → `of_marker(spawn_collectible_now(CollectibleRef { index: 0x4C, category: CollectibleCategory(1) }, Some(position), 3, None))` (main's item form of the original's two numbers; the porter confirms their order) (5a-5's name, F9; P2-17, round 2's D6; Q-5b3-12), `TrackedActor::track`, its `marker_fixed` (behaviour 5) := false, `set_collidable(false)`; 1 → the seed: `spawn_at_point(SEED_ID, eye point, 0)` (`None` panics "eyeball plant: seed spawn failed": P1-11, §0.1 of `anemone.md`, §9's DEVIATIONS row), `lob::launch(target: the main player + 40 up, speed 1200, arc 500..5000 → 100..600)`; 2 → a seed at the eye point (`None` panics "eyeball plant: burst seed spawn failed": P1-11, `fantasy/eyeball.c`:451, §9's DEVIATIONS row), scale 3, `explode_skeleton_at(seed, its position)`; other → 0 | – (0) |
| `SKELETON_EXPLODED` (0x0F) | `of_marker(reply pointer)`: `set_skeleton_section(3, 2)`, `set_skeleton_sound_set(6)` | as the plant, then `mark_marker_for_deletion` |
| `PRE_DRAW` (0x1F) | `standard_pre_draw`; `set_part_selector(3, 1)` | the same |
| `DIALOG_ENDED` (0x2E) | dialog 0x141A, 0x141B or 0x141C → `camera_held` := false | – (0) |
| `TOUCHED` (0x3E) | – (0) | F20(the main player's position) |
| `ACTIVATED` (0x95) | `TrackedActor::rebind` false, the jiggy not collected (`collected_state` zero, P1-24) and a holder → `defer_message(0)` | spin rates `next_float_in(180, 360)` (**Draw** ×2); `start` := position; `elapsed` := 0 |

Every handled message replies 1 unless said.

## 7. Idioms

- **F16 has no return in range** (**[D]**): the C falls off the end
  when the distance is in [500, 5000]; the register then holds the
  distance's integer from `distance_to_player`, nonzero there, so the
  result is true. Planned as `true`; the porter checks the assembly
  (the comparisons are in the FPU and leave the result register).
- **`intro_view`** (F21): the C repeats "step the timer, blend from the
  remap 2.708 → 0, F9 with the intro words" seven times, with and
  without the step; one helper with a `step` flag (O7: the step's store
  comes before the read in both forms).
- **The seed and the fireball** share `lob::launch` and `lob::step`
  (§0.1); the rest of their updates differ (order of the ray test, the
  trail, the light).
- **F8's two calls** write the intro words (2, 4) and the takeover
  words (0, 1): returned values, stored by F2 in that order (O6).

## 8. Names

| Original | Name |
|---|---|
| actor 0x482, 0x483 | **eyeball plant**, **seed** |
| lifecycle 20 | **holds jiggy** |
| lifecycle 19 | **camera held** |
| local words 2, 4 / 0, 1 | **intro view** / **takeover view** |
| model point 4 | **eye point** |
| the plant chosen by F7 | **successor** |

## 9. For the specification and the adapter

- **State:** the local words, block 0 (the link), the flags of §3, the
  timer, `target_yaw`, `target_pitch`, the alpha, the camera view and
  mode, the player's lock and interrupts, the game flags, the jiggy's
  bits and alpha.
- **Cases:** every state; the holder with and without a successor and
  as the last plant; the intro seen or not; the dialogs seen or not;
  the jiggy out or collected at the first update; the eye's pitch
  window; F7 with ties; F16 at 500 and 5000; the seed through all its
  ends.
- **Draws:** C7 (two per call, twelve tries), SPIT's pitch, the seed's
  trail asset, the spin rates, the emitters.
- **DEVIATIONS row (the unit adds; P1-11 as for Q-5b2-12):** the failed
  seed spawn of `AFTER_LOOP` 1 panics where the console writes through
  null (a TLB-miss crash); unreachable while the seed's descriptor
  (0x483) has the standard constructor, which never returns null
  (`P1-11_CHECKS.md` §1). A guard never hit. The same for `AFTER_LOOP`
  2's seed (`fantasy/eyeball.c`:451, "eyeball plant: burst seed spawn
  failed").

## 10. Considered and rejected

- **The seed as its own module:** only the plant spawns it and sets its
  flight.
- **Splitting the plant into a holder kind and a plain kind:** the
  holder role moves between plants at run time (F6).

## 11. Open questions

- **Q-5b3-12 (demand against 5a-5's `CollectiblesWorld` and 4c's
  by-slot API).** `func_800D10D4` (a collectible spawned at once,
  returning its marker; refuses when collected or out) has no name in
  5-0's list of the collectibles functions; `func_800F6720` (a 4c
  by-slot test: the current state's trait 9, or a further condition)
  has no 4c name. Recommendation: `spawn_collectible_at(index,
  category, position, mode, parent) -> Option<MarkerId>` (5a-5) and a
  4c name for the test; planned with `spawn_collectible_at` and
  `player_watchable` (p).
  **Answered (2026-12-12, P2-17):** as planned: 5a-5 names
  `spawn_collectible_at` (the owner holds the collectibles' functions)
  and 4c `player_watchable` in P2-28's block (P) (wave-4 change for 4c,
  part A's work item).
  **Answered (2026-12-13, D6):** the owner's name stands: 5a-5 F9 calls
  `func_800D10D4` `spawn_collectible_now`; the plan's call is renamed
  (`spawn_collectible_at` goes).

## 12. Checks

- [x] All 20 functions read in full; each once in §5.
- [x] Draws listed; the stop of §6.2 (the fade through an absent link).
- [x] F3 (175 lines) cut (F21).
- [x] Declarations compile (scratch crate).
- [ ] Not checked: F16's register in the assembly (§7); which of the
      jingles 0xE and 0x18 `start_track_if_free` refuses while another
      plays.
