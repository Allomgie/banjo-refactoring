# Plan: `actors::bosses::weldar::{torch_light, fireball, fuse_box, doors, head}` (from `ch/weldarboss.c` (the torch light), `ch/weldarboss/fireball.c`, `ch/weldarboss/fusebox.c`, `ch/weldarboss/doors.c`, `ch/weldarhead.c`; decomp revision dd255b2)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-7 (2026-12-22):** headings, §2 names and the wave-4 items aligned to main (beda6cd); the changes, the items still missing on main and the open points are in `claude-workspace/wave5/coord/plancheck/PC_5b-7.md`. Rule 19a: callees whose port item fits `ActorWorld` are called directly; the others are methods of the unit's narrow services trait with the port item's name and signature (no stand-in traits, no `workers/p5` crate).

Read with `weldar.md` §0.

## 1. Summary

The kinds around Weldar. **A. The torch light** (0x468, Weldar's TU):
a point light that Weldar spawns at his first update (`AFTER_LOOP` 0)
and positions at his torch bone in his draw; it fades in and out by its
state (1 off, 2 fading in, 3 on, 4 fading out), its radii and its
distance ahead grow with the intensity, its colour flickers with the
frame parity. **B. The fireball** (0x124): flies at 1800/s towards the
point Weldar gave it, spins, carries a point light, and explodes on a
wall or on a shot. **C. The fuse boxes**: box A (0x345) blows when
Weldar's end sends `TARGET_DETONATE` (0x05) and tells kind 0x33D; box B (0x3AE) blows on
the second `TARGET_DETONATE` (from the falling fuses) and tells Weldar the fuses
are out; the **falling fuse** (0x46A) waits for Weldar's start, then
follows its path with a light and particles and blows box B at the
path's end. All three vanish once Weldar is beaten (flag 0x18C).
**D. The doors**: the big door (0x341, 5a-1's sliding door; variant 50
mirrored) and the entry door (0x431, closed at once during a retry or a
cutscene). **E. The head** (0x146): Weldar's head after the fight; it
hosts the sub game's camera, talks (an idle line out of four, a line
when noticed), and spawns the shock pad (0x210).

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. The block accessor
(`func_80100094(actor, 0)`) is not repeated.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| **A** | **torch light** | | | | |
| C1 | `chweldarboss_entrypoint_1` | – | – | – | the descriptor (§6.1) |
| C2 | `func_80803E50`; first update | intensity, link, partner | intensity 0; C6 (1); the link record := the partner (Weldar); the partner cleared | – | – |
| C3 | `func_80803EA4`; update | intensity, `visible` | frame time; by S: 1 `visible` off; 2 on, the intensity towards 1 (1.4/s), at 1 → C6 (3); 3 on; 4 on, towards 0 (1.6/s), at 0 → C6 (1); the distance (400..700), the point ahead along 90 − pitch and yaw; the radii (200..600, 400..1000); the light: enabled := `visible`, radii, position, the colour by the frame parity (two ROM colours) | – | each S and one other; the parity both ways |
| C4 | `func_808040F4`; message hook | – | `ACTIVATED` → C7 | – | reply 1; others 0; [D] C7 is passed three words, reads one |
| C5 | `func_8080412C`; draw | – | the render scale (xz 0.8..1.2, y 0.4..1.4 by the intensity), the standard draw | **Draws** | – |
| C6 | `func_808041C4`; C2, C3, Weldar's C12 | – | 2 while in S 3 → nothing; 4 while in S 1 → nothing; else `start_animation` | – | each guarded case |
| C7 | `func_80804230`; C4 | light id | the link refreshed (`kit::link` 3); a new light, disabled | – | – |
| **B** | **fireball** | | | | |
| C8 | `chweldarbossfireball_entrypoint_0` | – | – | – | the descriptor |
| C9 | `func_8080000C`; first update | light (local word 7), spin, velocity, pitch, yaw | light 0; spin := random 0..360; the sound; velocity := target − position; pitch, yaw from the angles to the target; velocity's length 1800; a light, radii 500, 800 | – | – |
| C10 | `func_808000C4`; update | spin | spin += 500·dt; S 1: the move step (`move_actor`, mask 0x400007) with bit 0x20 → C14; C15; the light: position, colour by parity | – | the wall hit both ways; no light |
| C11 | `func_8080017C`; on remove | light | the light freed, cleared | – | [D] `int` without `return`; the framework reads nothing (O6: none) |
| C12 | `func_808001B4`; draw | – | the distance fade; render mode 2; the sprite model (asset 0x89D) at the position with the rotation and scale; `draw_with_message_setup` | **Draws** | [D] as C11 |
| C13 | `func_80800284`; message hook | – | `SHOT` → C14; `PRE_DRAW` → C38 | – | reply 1; others 0 |
| C38 | `func_80800214`; C13 | – | the pose buffer; the pre-draw hook; bone 0x2A's rotation from the spin (euler (spin, 0, 0) → quaternion) | – | – |
| C14 | `func_808002E0`; C10, C13 | light | the partner (Weldar) or the zero point; the model's centre; particles towards the partner 60 out, 40 down; the sound; the light 100 up, handed to the fader (1.4) and the slot := the fader's answer; not collidable; delete | – | partner present or not; light or not |
| C15 | `func_80800404`; C10 | – | nothing | – | [D] K&R `s32` without body; returns nothing (O6) |
| **C** | **fuse boxes** | | | | |
| C16 | `chweldarbossfusebox_entrypoint_0`, `chweldarbossfusebox_entrypoint_1`, `chweldarbossfusebox_entrypoint_2` | – | – | – | the three descriptors |
| C17 | `func_80800024`; box A first update | position | map layer 2 := defeated; the position (a code point); the marker's place; `kit::fade` 14; defeated → delete | – | flag both ways |
| C18 | `func_80800098`; box A message | – | `Message::TARGET_DETONATE` (D-W5-73): the exploder 400 behind (option 11), 5a-2's `mumbo_pad::messages::MUMBO_CAST` (0x0A, the meaning the cable spark reads; P1-01) to the cable spark 0x33D (5d-2's `CABLE_SPARK`); `EXPLODED` → C19 | – | reply 1; others 0 |
| C19 | `func_80800140`; C18 | – | the reply pointer's exploder: speeds 1800, 2000; `_7` −1400, −1200; pieces 2 scale 1.5; the sound; map layer 2 on | – | [D] `int` without `return` (O6: none); the floats passed as bit patterns |
| C20 | `func_808001BC`; box B first update | position, local point | map layer 4 := defeated; the position (code point); the marker's place; `kit::fade` 14; defeated → delete, return; the marker (0x320, 0x35) → its point into the local block | – | marker found or not |
| C21 | `func_80800268`; box B message | ids +0x6C count | `Message::TARGET_DETONATE` (D-W5-73): count + 1 = 2 → the exploder (option 11), `weldar::messages::FUSES_OUT` to Weldar (0x465), `DISMISS` to 0x3B3, C23; `EXPLODED` → C22 | – | reply 1; others 0; counts 0, 1 and past 2 |
| C22 | `func_8080032C`; C21 | – | pieces 2 scale 1.5; the sound; map layer 4 on | – | – |
| C23 | `func_80800384`; C21 | – | the particle line from the local point up 400, back 100 | – | [D] `int` without `return` (O6: none) |
| C24 | `func_808003F8`; falling fuse first update | timer | defeated → delete; else the timer 0 (variant 50) or 0.5, the path speed 750 / 700 | – | variant 50 and other |
| C25 | `func_8080049C`; falling fuse alternative update | timer, light (local word 4) | the timer's countdown expired: once the light (ROM radii), its position 200 along z, the colour by parity; `follow_path`; C27; the loop sound; the path's end → light freed, `Message::TARGET_DETONATE` (D-W5-73) to 0x3AE, delete | – | each |
| C26 | `func_808005C0`; falling fuse message | – | `weldar::messages::START_FALLING` (0x0A, P1-01) → `set_active(true)` | – | reply 1; others 0 |
| C27 | `func_808005F8`; C25 | – | on three frames of four (`frame_counter` masked 3 non-zero) the sparks | – | [D] `int` without `return` (O6: none); the scale passed as a bit pattern |
| **D** | **doors** | | | | |
| C28 | `chweldarbossdoors_entrypoint_0`, `chweldarbossdoors_entrypoint_1` | – | – | – | the two descriptors |
| C29 | `func_80800018`; big door first update | – | variant 50 → mirrored, yaw + 180; `kit::fade` 14; `make_sliding(yaw + 90, 0, 750, options 0x102, no flag)` exists → move time 8.5, open delay 1, mirrored → sound preset 8 | – | both variants; the door deleted |
| C30 | `func_808000E0`; big door message | model | `ACTIVATED` → the model 0x837 + variant (`set_model`); `door::on_message` | – | reply the library's |
| C31 | `func_80800140`; big door draw | – | mesh group 1 shown unless S 1; the standard draw | **Draws** | S 1 and other |
| C32 | `func_80800194`; entry door first update | – | retry and not defeated and the main player in mask 1, or a cutscene → `start_animation(1)`; `make_sliding(0, 90, 350, options 2, no flag)` exists → move time 3, open delay 0.15, sound preset 4 | – | each condition |
| **E** | **head** | | | | |
| C33 | `chweldarhead_entrypoint_0` | – | – | – | the descriptor |
| C34 | `func_8080000C`; first update | block, `kind_latch` | sub game `start` (options none); `set_view` (ROM view); not defeated → delete, return; the pad marker (0x320, 0x32) into the block; `replace_progress_flag(0x9C9, false)` was set → the main player placed at marker 0x33, the drone walk, its arrival hook `forward_player_notice` with the head's marker, the walk to marker 0x34's point (250), `run_shot(0x44, 0x2030)`, S 2; else `kind_latch` off, `defer_message(0)` | – | defeated both ways; the flag both ways |
| C35 | `func_80800170`; update | the idle talk's text | S 1 → the text := 0x1361 + `next_int_in(0, 4)`, `kit::talk` 7 with the idle talk; `keep_out_of_sphere`-style deflect (`_sudeflect_0`: 20, 120, mask 10) | – | S 1 and other |
| C36 | `func_808001E4`; message hook | – | §6.3 | – | each message; default 0 |
| C37 | `func_8080038C`; C36 (`DIALOG_ENDED`) | `kind_latch` | 0x1360 → `run_shot(0x48, 0x30)`, `defer_message(0)`, `kind_latch` on; 0x1384 → sub game `close`, then as other; other → S 1 | – | each text |

Exceptions: O6 at C11, C12, C15, C19, C23, C27. No O7 exception.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| torch light block 0 (0x10) | game state | `TorchLight` (T1) |
| fireball local words 0..7 | game state | `Motion` with O3 views: `target` (words 0..2), `velocity` (4..6), `light` (7) (5b-3's pattern) |
| `B_808004E0` (fireball, `.bss`, never written) | game state | `FALLBACK_POINT: Vec3 = Vec3::ZERO` with `doc(alias = "B_808004E0")` (P2-06; Q-5b7-5) |
| box B local words 0..2 | game state | `FuseBoxLocal { spark_point }` (R-local) |
| falling fuse local word 4 | game state | `FallingFuseLocal { light: Option<LightId> }` (R-local) |
| the doors' block | game state | 5a-1's door block (the library's) |
| head block 0 (0x30) | game state | `Head` (T2) with 5c-6's `subsystems::minigame::sub_game::SubGame` at +0x18 (not on main: the head, U2b, is ported after 5c-6's unit; D-W5-74, PC-5b7-4) |
| `D_80800538` (the idle talk, initialised data the code writes) | game state with a ROM initial value | `HeadContent::idle_talk` (T3), loaded from the ROM, its text written by C35 |
| the descriptors, colours, light radii, sound and particle descriptions, the head's view | initialised data | `WeldarData` (shared with `weldar.md`) |

## 4. Types

Files: `crates/bt-game-content/src/actors/bosses/weldar/{torch_light,
fireball, fuse_box, doors, head}.rs` (the planner's scratch declarations
under `workers/p5` no longer exist).

- **T1 `TorchLight`** (`KindState`): `weldar: TrackedActor`, `intensity:
  f32`, `light: Option<LightId>` (O4: 0 none).
- **T2 `Head`** (`KindState`): `pad: FoundProp` (`kit::marker`'s
  0x18-byte record on main: position, selector, yaw, scale), `game:
  SubGame` (5c-6).
- **T3 `IdleTalk`**: main's `kit::talk::ApproachDialog` (the record
  `kit::talk::approach` reads) as the head's state (O14: a table the code writes is state).
- **T4 `FireballLocal`**: the O3 views over `Motion` (`target`,
  `velocity`, `light`).
- `torch_light::state::{OFF, FADE_IN, ON, FADE_OUT}` (1..4); the head's
  `state::{IDLE, ARRIVING}` (1, 2).
- Constants (p): the actor ids of §1, `FIREBALL_SPEED` 1800, the asset
  0x89D, the bone 0x2A, the map layers 2 and 4, the box positions, the
  marker ids 0x320/0x32..0x35, the texts 0x1360, 0x1361 (four), 0x1384,
  the shots 0x44, 0x48, the shot flags 0x2030, 0x30, the flag 0x9C9,
  the door model base 0x837, `MIRRORED_VARIANT` 50, the door options
  0x102 and 2.

## 5. Functions (ids F…)

`<W>` is `WeldarWorld`. Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chweldarboss_entrypoint_1` | `torch_light::torch_light_info` | ported | C1 |
| F2 | `func_80803E50` | `torch_light::first_update` | ported | C2 |
| F3 | `func_80803EA4` | `torch_light::update` | ported | C3 |
| F4 | `func_808040F4` | `torch_light::on_message` | ported | C4 |
| F5 | `func_8080412C` | `torch_light::draw` | ported | C5 |
| F6 | `func_808041C4` | `torch_light::set_state(world, light, state)` (`pub(super)`) | ported | C6 |
| F7 | `func_80804230` | `torch_light::create_light` | ported | C7 |
| F8 | `chweldarbossfireball_entrypoint_0` | `fireball::fireball_info` | ported | C8 |
| F9 | `func_8080000C` | `fireball::first_update` | ported | C9 |
| F10 | `func_808000C4` | `fireball::update` | ported | C10 |
| F11 | `func_8080017C` | `fireball::on_remove` | ported (O6) | C11 |
| F12 | `func_808001B4` | `fireball::draw` | ported (O6) | C12 |
| F13 | `func_80800284` | `fireball::on_message` | ported | C13 |
| F41 | `func_80800214` | `fireball::prepare_pose` | ported | C38 |
| F14 | `func_808002E0` | `fireball::explode` | ported | C14 |
| F15 | `func_80800404` | `fireball::after_move` (empty) | ported (O6) | C15 |
| F16 | `chweldarbossfusebox_entrypoint_0` | `fuse_box::fuse_box_a_info` | ported | C16 |
| F17 | `chweldarbossfusebox_entrypoint_1` | `fuse_box::fuse_box_b_info` | ported | C16 |
| F18 | `chweldarbossfusebox_entrypoint_2` | `fuse_box::falling_fuse_info` | ported | C16 |
| F19 | `func_80800024` | `fuse_box::box_a_first_update` | ported | C17 |
| F20 | `func_80800098` | `fuse_box::box_a_on_message` | ported | C18 |
| F21 | `func_80800140` | `fuse_box::box_a_debris` | ported (O6) | C19 |
| F22 | `func_808001BC` | `fuse_box::box_b_first_update` | ported | C20 |
| F23 | `func_80800268` | `fuse_box::box_b_on_message` | ported | C21 |
| F24 | `func_8080032C` | `fuse_box::box_b_debris` | ported | C22 |
| F25 | `func_80800384` | `fuse_box::box_b_sparks` | ported (O6) | C23 |
| F26 | `func_808003F8` | `fuse_box::falling_fuse_first_update` | ported | C24 |
| F27 | `func_8080049C` | `fuse_box::falling_fuse_update` | ported | C25 |
| F28 | `func_808005C0` | `fuse_box::falling_fuse_on_message` | ported | C26 |
| F29 | `func_808005F8` | `fuse_box::falling_fuse_sparks` | ported (O6) | C27 |
| F30 | `chweldarbossdoors_entrypoint_0` | `doors::big_door_info` | ported | C28 |
| F31 | `chweldarbossdoors_entrypoint_1` | `doors::entry_door_info` | ported | C28 |
| F32 | `func_80800018` | `doors::big_door_first_update` | ported | C29 |
| F33 | `func_808000E0` | `doors::big_door_on_message` | ported | C30 |
| F34 | `func_80800140` | `doors::big_door_draw` | ported | C31 |
| F35 | `func_80800194` | `doors::entry_door_first_update` | ported | C32 |
| F36 | `chweldarhead_entrypoint_0` | `head::head_info` | ported | C33 |
| F37 | `func_8080000C` | `head::first_update` | ported | C34 |
| F38 | `func_80800170` | `head::update` | ported | C35 |
| F39 | `func_808001E4` | `head::on_message` | ported | C36 |
| F40 | `func_8080038C` | `head::dialog_ended(world, head, text, answer)` | ported | C37 |
41 originals (torch light 7, fireball 9, fuse boxes 14, doors 6, head
5), all ported; six of them under an O6 exception.

**Two units (D-W5-74).** U2a is F1–F35 and F41 (the torch light's 7 of
`ch/weldarboss.c`, `ch/weldarboss/fireball.c`, `ch/weldarboss/fusebox.c`,
`ch/weldarboss/doors.c`: 36 functions, 4.2 KiB), ported after `weldar`;
U2b is F36–F40 (`ch/weldarhead.c`: 5 functions, 1.0 KiB), ported after
5c-6's sub-game unit (PC-5b7-4). The tool counts U2b alone with
`rest_fns.py --tu ch/weldarhead.c` (5). `ch/weldarboss.c` is shared
with `weldar.md`, so `--tu` over U2a's TUs counts Weldar's 46 too: U2a's
count is `rest_fns.py --tu ch/weldarboss/fireball.c
ch/weldarboss/fusebox.c ch/weldarboss/doors.c` (29) plus the torch
light's 7 that the run on this plan reports for `ch/weldarboss.c`, or
the plan's 41 less U2b's 5. Run on this plan, the tool counts both (41).

## 6. The cut

### 6.1 The descriptors

| Kind | update | alt. | draw | remove | handlers | first update | spawn | message | blocks |
|---|---|---|---|---|---|---|---|---|---|
| torch light 0x468 | F3 | `follow_path` | F5 | – | – | F2 | std | F4 | `TorchLight` |
| fireball 0x124 | F10 | `follow_path` | F12 | F11 | `HandlersRef::DAMAGEABLE` | F9 | std | F13 | – |
| fuse box A 0x345 | `do_nothing` | `follow_path` | `set_standard_draw` | – | – | F19 | std | F20 | – |
| fuse box B 0x3AE | `do_nothing` | `follow_path` | `set_standard_draw` | – | – | F22 | std | F23 | – |
| falling fuse 0x46A | `do_nothing` | F27 | `draw_nothing` | – | – | F26 | std | F28 | – |
| big door 0x341 | 5a-1's `door::update` | `follow_path` | F34 | – | – | F32 | std | F33 | 5a-1's door block |
| entry door 0x431 | 5a-1's `door::update` | `follow_path` | `set_standard_draw` | – | – | F35 | std | 5a-1's `door::on_message` | 5a-1's door block |
| head 0x146 | F38 | `follow_path` | `set_standard_draw` | – | – | F37 | std | F39 | `Head` |

The falling fuse runs only once active (its alternative update;
`weldar::messages::START_FALLING` activates it). The torch light has no on-remove: when it is deleted its
point light stays allocated, as in the C (§9).

### 6.2 Files

`torch_light.rs` (F1–F7), `fireball.rs` (F8–F15, F41), `fuse_box.rs` (the
three kinds, F16–F29), `doors.rs` (F30–F35), `head.rs` (F36–F40): the
mapping's modules. None of the originals exceeds 40 lines; no split.

### 6.3 The head's message hook (F39)

| Message | Action | Reply |
|---|---|---|
| `DIALOG_ENDED` | F40 with the argument's halfwords | 1 |
| `DIALOG_FRAME_SHOT` | the sub game's `show_intro(game, low half, high half)` | its result (O13) |
| `DIALOG_AIM_YOURSELF` | the dialog camera's framing (`dialog::camera::set_shot_scaled`) with the ROM view and the head's scale | 1 |
| `PLAYER_NOTICE` | `kit::talk` 11: the line 0x1360 (options 0xE, speaker 0xB5) | 1 |
| `SHOT_END` | 0x48 → the line 0x1384, 4 | 3 otherwise |
| `AFTER_LOOP` | the shock pad (0x210) at the pad point with the pad's yaw (`spawn_at_point`; the C writes through the result unchecked: `None` panics "weldar head: shock pad spawn failed", a guard never hit, P1-11 as for Q-5b2-12, §9), its scale; `kind_latch` → the appear effect (0x22, 1, 1.0) | 1 |

## 7. Idioms

- The doors through 5a-1's `door` functions with `DoorStart` (5a-1's
  types); `door::make_sliding` returns a `DoorStart`, tested with
  `DoorStart::exists()`.
- The fireball's and the falling fuse's light as `Option<LightId>`
  (O4: 0 is none); the fader's answer is stored as it comes.
- The fuse box B's counter is 5-0's nine-bit accessor of ids +0x6C,
  incremented as the C does (`kind_value() + 1`, stored, compared).
- The head's yaw passed to `spawn_at_point` is the f32 field truncated
  at the call (the C's prototype converts): `truncate_to_i32`.

## 8. Names

- N1 **torch light**: the light at Weldar's welding torch.
- N2 **fuse box**, **falling fuse**: the arena's fuse boxes and the
  burning fuses that run along the path to box B.
- N3 **pad point**: the head's marker pose where the shock pad appears.

## 9. For the specification and the adapter

- C3's colour by parity, both values; the intensity at and beside 0 and
  1 (`approach` reaches them exactly).
- C10's move-step stub with bit 0x20 set and clear.
- C34: the flag 0x9C9 both ways, the defeated flag both ways.
- C35's random draw through `EngineWorld::rng_mut`.
- **Stop:** C36's yaw conversion at the spawn (the marker's yaw, in
  range for the game's markers).
- The torch light without on-remove (the light stays allocated when it
  is deleted): a behaviour of the original, kept; no DEVIATIONS row
  unless the light pool's capacity is reached (not seen).
- [D]: C11, C12, C19, C23, C27 return nothing a caller reads; C19 and
  C27 pass floats as integer bit patterns (the port passes the floats
  1800, 2000, −1400, −1200, 1.0 these encode); C4 passes C7 two words
  it does not read.
- **DEVIATIONS row (P1-11 as for Q-5b2-12):** the head's shock pad
  spawn (`weldarhead.c`:114) panics on `None` where the console writes
  through null; unreachable while 0x210's descriptor has the standard
  constructor (`P1-11_CHECKS.md` §1). A guard never hit.

## 10. Considered and rejected

- **The doors as table rows of 5a-1's door kind** (ARCHITECTURE §4.14):
  not here; the mapping keeps `weldar::doors` with its own first update,
  draw and message (the big door's model by variant and its mesh group
  are code), as 5b-6's arena doors.
- **One kind for the two fuse boxes**: rejected; they differ in the
  count of hits, the message targets, the map layer and the marker
  (REVIEW §5, copies that differ); the shared part (debris settings,
  sound, layer) is a helper (p).

## 11. Open questions

- **Q-5b7-8 (against the mapping and the registry, Q-5-7). Kind
  identities.** The mapping's notes on `weldarboss/fusebox.c` call the
  targets 0x33D, 0x465, 0x3B3, 0x3AE unidentified: 0x465 is Weldar and
  0x3AE fuse box B (this TU's descriptors); 0x33D is also messaged by
  `ch/powerhut.c`, 0x3B3 is not in the group. The fireball's id 0x124
  is its descriptor's (the mapping inferred it). Recommendation: the
  mapping's notes corrected; 0x33D and 0x3B3 named by their owners;
  planned with the ids as constants.
  **Answered (2026-12-12, P2-34):** accepted: the fuse box ids are
  corrected in the mapping (P4-05); 0x33D and 0x3B3 are named by their
  owners (P4-04): 0x33D is 5d-2's `CABLE_SPARK` (`power_huts.md` N2);
  0x3B3's owner is not yet known, its constant stays this plan's until
  the owner names it.
  **Answered (2026-12-13, D7):** the owner is found: actor 0x3B3 is the
  big fan of `ch/factory/prop.c` (`chfactoryprop_entrypoint_1`, read
  from its descriptor in the fork), 5d-1's `big_fan_entry`
  (`lamps.md` C11, F11; `grunty_industries::fans`). Fuse box B's
  `DISMISS` goes to the big fan; the id constant takes 5d-1's name at
  port time (P4-04).
- **Q-5b7-9 (O14). The head's idle talk is initialised data the code
  writes** (the text of the row, every frame in S 1). Planned as content
  state loaded from the ROM (`HeadContent::idle_talk`), as 5-0's K6
  allows for tables the code changes. Recommendation: accept.
  **Answered (2026-12-12, P2-05):** accepted: content state loaded from
  the ROM (`HeadContent::idle_talk`, K6).

Questions of the plan check 5b-7 (`PC_5b-7.md` §6):

- **PC-5b7-4. The head needs 5c-6's sub game, which is not on main**
  (`SubGame` in its block, `start`, `set_view`, `show_intro`,
  `run_shot`, `close`; `minigame.rs` is a stub). Recommendation: port
  the head as its own unit after 5c-6's; the other kinds now.
  **Answered (provisional, D-W5-74, 2026-12-22):** this plan is ported
  as U2a (torch light, fireball, fuse boxes, doors; 36) after `weldar`
  and U2b (the head; 5) after 5c-6's sub-game unit (§5); no stand-in
  traits.

## 12. Checks

- [x] All 41 functions declared with their aliases (`cover.sh`).
- [x] `cargo check` passes (no warning).
- [ ] Not checked: the assembly of the K&R functions (C11, C12, C15,
  C19, C23, C27).
