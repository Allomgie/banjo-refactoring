# Plan: `actors::enemies::piranha` (from `ch/piranha.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-3 (2026-12-22):** the callees, messages, flag accessors, bounds and module paths are aligned with main (the checkout of 2026-12-22); the record of every change (old → new), the items main lacks (M1–M6) and the questions PC-5b3-1 to PC-5b3-5 (answered provisionally by D-W5-62 to D-W5-64, 2026-12-22) is `claude-workspace/wave5/coord/plancheck/PC_5b-3.md`. The plan's own questions keep their history: where an Answered line names a (P) item that main now has under another name, main's name in the plan's tables wins. Bounds follow rule 19a as `anemone.md` §0.1 states it; the shared `lob` helper is `actors::enemies::gargoyle::lob`.

Read `anemone.md` §0 first (the group's pattern, flag views, messages).

## 1. Summary

A **piranha school** is one actor that simulates its fish: each fish
springs towards its own target around the school's centre, the centre
springs towards the school's anchor. The school guards a nearby object
(the nearest of actors 0x211, 0x199, 0x19A within 500) or roams, chases
a player in its territory and bites them (a hit of kind 0xD) while they
are close; against a player of movement class 3 it loses a fish every
0.2 s instead (a splash) and is removed with its last fish. A wall
bounces the school. It draws its fish one by one, the first ten with a
shadow on the floor below.

Three descriptors share the code (actor ids 0x2FC, 0x2FD, 0x2FE); the
**school kind** comes from the marker's kind: **wide** (0x2C1: fish
spread in a cube, the centre raised more, idle while guarding),
**aggressive** (0x2C2: bites only a moving player, leads the player,
gives up at random when the player is slow) and **plain** (0x2C3).

One K2 module; the school is the kind's data block 0 (sized by the fish
count at activation).

## 2. Contract (ids C…)

No stop, no wrap unless said.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chpiranha_entrypoint_0`, `chpiranha_entrypoint_1`, `chpiranha_entrypoint_2` | – | – | – | the three descriptors (§6.1) |
| C2 | `func_80800000`; on remove | block 0, partner, flag 0x6A8 | `resize_local_data(0, 0)`; partner none; `replace_progress_flag(0x6A8, false)` | – | [D] K&R, no result |
| C3 | `func_8080003C`; draw | block 0's drawn flag | per live fish: the rotation (yaw − 90), the position + offset, `set_render_mode(2)`, `set_env_alpha(255)`, the fish model (`model_of(marker)`) at 0.075; the drawn flag ORs `visible`; the first ten: the shadow asset present → at the floor height + 6, alpha 192, at 0.1, the flag again | – | the fish model none: the fish's model draw is skipped (the C passes null, which draws nothing; P2-19, the porter confirms in the assembly; Q-5b3-9) |
| C4 | `func_80800218`; C5, C14, C15, C18 | lifecycle 16, state | leaving GUARD → visible; `start_animation(state)`; entering GUARD → not visible | – | – |
| C5 | `func_80800280`; first update | ids 8..0 | the fish count := the placement value | – | 9 bits each |
| C6 | `func_808002A0`; update | block 0, `Motion`, position, timer, partner, loop sound, count | §6.2 | C8's, C11's, C15's draws | all 64 states |
| C7 | `func_80800CAC`; C6, C15 | – | the main player's velocity (`velocity_of`), its squared length (x, y, z in this order) | – | – |
| C8 | `func_80800CEC`; C9, C10 | – | up to ten tries: the target := a draw in the cube ±radius, while it lies within the radius of the origin on the ground plane; then the speed := a draw in min..max | **Draw:** 3 per try + 1 | the three draws' order is the assembly's (the C passes them as arguments) |
| C9 | `func_80800DD0`; C11, C13 | fish | GUARD: C8 with radius and speeds 5; else the radius by state (BITE: aggressive 150, else 50; CHASE 100; else 150), speeds (IDLE 20..40, else 40..80) | C8's | – |
| C10 | `func_80800EFC`; C6, C11, C15 | `Motion` anchor and speed | the offset := position − the point; GUARD: C8(5, 5, 5); else C8(radius, RETREAT 20..20 else 25..30); anchor += the point | C8's | the two kind branches of the C are the same (merged) |
| C11 | `func_8080106C`; C18 | block 0 | resized for the count; per fish: wide → a drawn offset in ±150, else the fixed offset below; velocity and angles cleared; C9; then `Motion` velocity := up; C10(the school target, 100) | **Draw:** 3 per wide fish; C9's, C10's | – |
| C12 | `func_80801210`; C13 | – | a nonzero length → the vector scaled to the new length | – | – |
| C13 | `func_80801250`; C6, C14 | the position and velocity given; the angles if given | §6.3 | – | the acceleration output is scratch (not ported, O6) |
| C14 | `func_80801420`; C6 | fish | per live fish: C13(target, offset, velocity, speed, 150, angles); within 50 of its target (plane) → C9 | C9's | – |
| C15 | `func_80801508`; C6 | state | in the territory and a noticeable player within 900 → CHASE | – | [D] no result |
| C16 | `func_8080154C`; C6 | state, timer | gives up when out of the territory; not aggressive: no noticeable player within 900; aggressive: C7 below 2500 and a draw in 25..75 (as a float) below the timer → timer 0. Gives up → RETREAT, C10(the school target, 100) | **Draw:** one (aggressive, slow player) | – |
| C17 | `func_80801638`; C6 | – | the partner's marker number differs from the kept guard number; no partner → true | – | – |
| C18 | `func_8080182C`; message | §6.4 | §6.4 | C11's | only `ACTIVATED`; others reply 0 |
| C19 | `func_80801690`; C6 | – | `create_from_script(point, none, 1, 1, splash)` | – | [D] K&R, no result |
| C20 | `func_808016D0`; C18 | partner | §6.4 (the guard search) | – | the distance of an empty search is unset in the C (no effect: the partner is none then) |

Exceptions: O6 at C13 (the acceleration out-parameter is scratch); O9
at C6 (§6.2: a count of 0 wraps).

## 3. State

| Original | Class | Becomes |
|---|---|---|
| data block 0 (0x1C + 0x30 per fish) | game state | `School { drawn: bool, saved_state: u8, target: Vec3, floor_height: f32, guard_number: i32, fish: Vec<Fish> }` (`Fish { offset, velocity, target: Vec3, pitch, yaw, speed: f32 }`); the header's first byte and the word at +0x14 are unused |
| ids 8..0 | game state | the live fish count (5-0's nine-bit accessor; **wraps**) |
| `Motion` anchor, speed, velocity | game state | the school's spring target, its top speed, its velocity (R-motion; the kind moves itself, not through `move_actor`) |
| +0x3C | game state | `partner`: the guarded actor |
| lifecycle 20 | game state | `passive` (5-0's `kind_latch`: written at activation, read by no code of the TU) |
| lifecycle 16 | game state | visible |
| the descriptors, the splash script | initialised data | `PiranhaData::{splash}` |

## 4. Types

Declarations: `workers/p5/g5b3/src/piranha.rs` (compiled).

- **T1 `Fish`**, **`School`** (block 0; `Vec<Fish>` sized at activation;
  the live count is ids 8..0 and only shrinks).
- **T2 `SchoolKind { Wide, Aggressive, Plain }`** from the marker's
  kind (`school_kind(world, actor)`; O2: a closed set of three
  descriptors).
- **T3 states.** `piranha::state::{IDLE 1, ROAM 2, CHASE 3, BITE 4,
  RETREAT 5, BOUNCED 6, GUARD 7}` (p).
- **T4 constants:** the three actor ids, the marker kinds of the three
  school kinds, the guarded ids and the guard range (500), the guard
  marker kind that drags the school along (0x22F), the bite (kind 0xD,
  every 0.5 s), the fish loss period (0.2) and movement class 3, the
  sound range (1500), the ranges of the states (50², 2750, 7500 as
  squares on the plane), the speed limits, the shadow asset and scales,
  the spring constants, the wall sweep radius (75) and bounce factors,
  the flags 0x6A8, 0x34, 0x650.

## 5. Functions (ids F…)

`<W>` is `PiranhaWorld` (K3). Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chpiranha_entrypoint_0`, `chpiranha_entrypoint_1`, `chpiranha_entrypoint_2` | `piranha::info_wide`, `info_aggressive`, `info_plain` (and `entry_*`) | ported (three descriptors) | C1 |
| F2 | `func_80800000_chpiranha` | `piranha::on_remove` | ported | C2 |
| F3 | `func_8080003C_chpiranha` | `piranha::draw` | ported | C3 |
| F4 | `func_80800218_chpiranha` | `piranha::start_state` | ported | C4 |
| F5 | `func_80800280_chpiranha` | `piranha::first_update` | ported | C5 |
| F6 | `func_808002A0_chpiranha` | `piranha::update` | ported | C6 |
| F7 | `func_80800CAC_chpiranha` | `piranha::player_speed_squared<W>(world) -> f32` | ported | C7 |
| F8 | `func_80800CEC_chpiranha` | `piranha::draw_target(rng, origin: &Vec3, radius: f32, speeds: (f32, f32)) -> (Vec3, f32)` | ported (the outputs returned, O6) | C8 |
| F9 | `func_80800DD0_chpiranha` | `piranha::retarget_fish` | ported | C9 |
| F10 | `func_80800EFC_chpiranha` | `piranha::retarget_school(world, actor, point: &Vec3, radius: f32)` | ported | C10 |
| F11 | `func_8080106C_chpiranha` | `piranha::fill_school` | ported | C11 |
| F12 | `func_80801210_chpiranha` | `piranha::rescale(v: &mut Vec3, length: f32, new_length: f32)` | ported | C12 |
| F13 | `func_80801250_chpiranha` | `piranha::spring_step(frame_time, target, position: &mut Vec3, velocity: &mut Vec3, top_speed, near, angles: Option<&mut (f32, f32)>)` | ported | C13 |
| F14 | `func_80801420_chpiranha` | `piranha::steer_fish` | ported | C14 |
| F15 | `func_80801508_chpiranha` | `piranha::notice_player` | ported | C15 |
| F16 | `func_8080154C_chpiranha` | `piranha::maybe_give_up` | ported | C16 |
| F17 | `func_80801638_chpiranha` | `piranha::guard_replaced -> bool` | ported | C17 |
| F18 | `func_8080182C_chpiranha` | `piranha::on_message` | ported | C18 |
| F19 | `func_80801690_chpiranha` | `piranha::splash(world, point: &Vec3)` | ported | C19 |
| F20 | `func_808016D0_chpiranha` | `piranha::find_guard -> Option<ActorIndex>` | ported | C20 |
| F21 | – | `piranha::bounce_off_walls`, `chase`, `bite` (F6's wall part and its two long arms) | helpers (cut) | C6 |

22 originals (F1 holds three): 22 ported; helpers F21.

## 6. The cut

### 6.1 The descriptors

| Kind | update | alt. | draw | remove | handlers | first update | message | data |
|---|---|---|---|---|---|---|---|---|
| each of the three | F6 | **none** | F3 | F2 | **none** | F5 | F18 | block 0 allocated on `ACTIVATED` |

The three differ only in their ids, model and one descriptor word.

### 6.2 The update (F6)

- No noticeable player within the sound range and a loop sound → the
  source finished (`bt_audio::sfx::finish`), none, flag 0x6A8 cleared.
- A partner of the dragging kind → the school target := its position
  raised by 250.
- F21 `bounce_off_walls`: the next position (velocity × frame time); a
  `map_sweep_hit` (radius 75) → the normal normalised, the velocity
  replaced by the normal × (−1.5 × the velocity's component along it),
  the anchor := the position + the normal × 37.5; not BOUNCED → the
  state saved, F4(BOUNCED).
- The centre's spring step: F13(anchor, position, velocity, top speed,
  100, none).
- The player point: `main_player_anchor(5)`; the plane distance
  (squared) from the position to the anchor.
- GUARD: with a partner: the dragging kind → anchor and position := the
  school target; the guarded actor not in its state 2 → done; else the
  target raised by 150, F10(target, 100), F4(ROAM), partner none, timer
  0. Without: the target raised by 150, F4(CHASE).
- IDLE: F17 → F4(ROAM); the dragging partner as in GUARD; close → F10.
- ROAM: close → F10(target, 100); F15.
- CHASE (F21 `chase`): the anchor := the player point raised by 50.
  Aggressive: the timer counts up; close, past 0.5, fish left, not class
  3 and F7 above 5000 → `main_player_hit(0xD)`, timer − 0.5; far → the
  anchor moves 100 ahead of the player along their yaw, the top speed ×
  1.1 below 250; farther → × 1.1 below 250 or × 0.9 above 100; within
  2750 → F10(player, 50), F4(BITE). Others: the top speed steps by 5
  towards 100; close → F10(player, 50), F4(BITE). Then F16.
- BITE (F21 `bite`): the player point raised by 50; the timer counts
  up; past 0.5 with fish left and not class 3 (aggressive: and F7 above
  5000) → the hit, − 0.5. Past 0.2 and class 3: the count decrements
  (**wraps** from 0; O9: a following fish index past the school →
  panic); it was above 0 → F19 at that fish, − 0.2. The count 0 →
  `mark_marker_for_deletion(own)`. Close → F10(player, 50). Far or F7
  above 0 → F4(CHASE); else F16.
- RETREAT: the anchor := the school target; not aggressive: close →
  F4(ROAM), F15; aggressive: F7 above 7500 and close → F4(ROAM).
- BOUNCED: close → F4(the saved state).
- Then: the drawn flag set and not GUARD → F14; the flag cleared.

### 6.3 The spring step (F13)

The acceleration towards the target, rescaled (F12) to 8 × the top
speed within twice the near distance, else 2 × the top speed; the
position moves by the velocity and the acceleration (both × frame time,
the acceleration twice); the velocity grows by the acceleration × frame
time and is clamped to the top speed (F12); given angles →
`pitch_and_yaw_between_points(velocity, zero)`.

### 6.4 Activation (F18, F20)

`ACTIVATED`: F11; F20; the floor height := the position's height; the
school target := the guarded actor's position (a partner) or the
position, raised by 250 (wide) or 100; position and anchor := it; a
`GeometryWorld::map_segment_hit` from 50 above to 500 below with the collision filter →
the floor height := the ray's end as the call leaves it; the guard
number := the partner's marker number or 0; drawn set; a partner →
`replace_progress_flag(0x34, true)`; the state: wide → IDLE with a
partner, else ROAM; others → GUARD with a partner, else ROAM; timer 0;
passive := `CutsceneWorld::ending_cutscene_runs` or flag 0x650. Reply 1.

F20: `nearest_to_point` for 0x211, then 0x199 and 0x19A, each replacing
the nearest when there was none, or it is closer, or the nearest lies
beyond the guard range; the partner := its marker, none beyond the
range. It returns the nearest even beyond the range (F18 uses it only
with a partner).

## 7. Idioms

- `School::fish` is a `Vec<Fish>` fixed at activation; the live count
  (ids 8..0) indexes it. The C's loops run to the live count, not the
  allocation.
- F8's two out-parameters become a returned pair (O6).
- The kinds' identical branches in F10 are one body (§2 C10).

## 8. Names

| Original | Name |
|---|---|
| actors 0x2FC, 0x2FD, 0x2FE | **piranha school** (wide, aggressive, plain) |
| actors 0x211, 0x199, 0x19A | the **guarded** kinds (p) |
| marker kind 0x22F | the **dragging guard** (p: its position drags the school) |
| block 0's first flag | **drawn** (a fish was visible this frame) |

## 9. For the specification and the adapter

- **State:** block 0 (variable size), ids 8..0, `Motion`, partner,
  lifecycle 16, 20, flags 0x34, 0x6A8, 0x650, the loop sound.
- **Cases:** each school kind in each state; a wall hit; the guarded
  actor's state 2; class-3 fish loss down to 0 (and the wrap from a
  school of 0); a player standing still and moving.
- **Draws:** C8's (with their order), C11's, C16's.

## 10. Considered and rejected

- **Each fish as its own actor:** the original simulates them in one
  block; the counts and the deletion are the school's.
- **One `info` with a parameter:** the descriptors are data; three
  items with aliases are the closest.

## 11. Open questions

- **Q-5b3-9. The fish model may be none** (C3): `model_of` returns an
  option; the C passes it to the model draw unchecked. Recommendation:
  skip the fish when there is no model (the draw of a null model draws
  nothing in the original's model code); the porter confirms from 4a's
  `draw_model`.
  **Answered (2026-12-12, P2-19):** skip the fish when the model is
  none, as planned; the porter confirms in the assembly (`oracle_build/us`)
  that the model draw of a null model draws nothing.

## 12. Checks

- [x] All 22 functions read in full; each once in §5.
- [x] Draws listed; no stops.
- [x] F6 (190 lines) cut by F21 and the states.
- [x] Declarations compile (scratch crate).
- [ ] Not checked: C8's draw order (assembly); the floor ray's end
      (`map_segment_hit`'s output).
