# Plan: `actors::enemies::{chompa, quicksand_baddy}` (from `ch/lakemonster.c` (Chompa's part), `ch/quicksandbaddy.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-3 (2026-12-22):** the callees, messages, flag accessors, bounds and module paths are aligned with main (the checkout of 2026-12-22); the record of every change (old → new), the items main lacks (M1–M6) and the questions PC-5b3-1 to PC-5b3-5 (answered provisionally by D-W5-62 to D-W5-64, 2026-12-22) is `claude-workspace/wave5/coord/plancheck/PC_5b-3.md`. The plan's own questions keep their history: where an Answered line names a (P) item that main now has under another name, main's name in the plan's tables wins. Bounds follow rule 19a as `anemone.md` §0.1 states it; the shared `lob` helper is `actors::enemies::gargoyle::lob`.

Read `anemone.md` §0 first (the group's pattern, flag views, messages).

`ch/lakemonster.c` holds three kinds: Chompa (descriptor
`chlakemonster_entrypoint_0`, 19 functions) is this unit's; the lake
platform and its switch (`_entrypoint_1` to `_5`, `func_80801790` to
`func_80801EEC`, 13 functions) are 5d-4's. The whole TU was read; the
two parts share no function and no state, only the TU's data section.

## 1. Summary

Two lurkers that swallow the player.

- **Chompa** (actor 0x300, Terrydactyland's lake) lies 3050 below the
  lake's surface. When the player stands at the lake point and is
  stable, it decides: Banjo and Kazooie together (transformation mask 1)
  who have learned ability 0x15 are swallowed (the first time with an
  intro text and the game flag 0x1B9): the player is walked to the lake
  point (4c's drone walk), the camera goes to a pod node, Chompa leaps,
  carries the player in its mouth, and at the end the player warps into
  its belly (map 0x123, flag 0x6E8). Others get a dialog (two texts, by
  the ability). Back from the belly (`MAP_LOADED` with flag 0x6E8 set),
  it leaps again and spits the player out. While drawn it tracks its
  mouth (between model points 4 and 5, extrapolated), throws water from
  its jaws, feet and mouth, roars, snaps, and plays steps. Its jaw is a
  vertex morph driven by the animation's tracks.
- A **quicksand baddy** (actor 0x1EF) lurks under sand or sludge. A
  noticeable, stable player in its territory, nearest to it of its kind,
  is grabbed (interrupt 0x34); at one health it is swallowed (a sound
  timeline with interrupt 0x26 and a jingle), else spat out (interrupt
  0x52) to the last ground point the player stood on (two maps only), to
  the nearest of up to three landing props, or knocked back (0x6A). It
  then sinks, moves inside its territory (a probe in 60-degree steps),
  re-emerges looking at the player or the camera, and throws sand.

Two K2 modules, one per kind.

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. `c:` Chompa's rows, `q:` the
quicksand baddy's.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chlakemonster_entrypoint_0`, `chquicksandbaddy_entrypoint_1` | – | – | – | the descriptors (§6.1) |
| C2 | c `func_80800000`; first update | position, state | position := (0, −3050, 0); 4d L2's director test (`glcutDll_entrypoint_20`: in one of two cutscenes) → C18(CUTSCENE) else C18(LURK) | – | – |
| C3 | c `func_80800064`; on remove | block 0 | `resize_local_data(0, 0)`; `set_theme_phase(0)` | – | – |
| C4 | c `func_80800090`; C8 | – | an emitter of `count`; start and end size ranges (scale × the C's factors); a velocity cone around the yaw (±25, pitch −45..−25, speeds 25..75); `run_script(emitter, position, none, 1, splash script)`; `spawn_in_box(from, to, count)` | **Draw:** the emitter's | the cone's yaw bounds go through `i32` and `i16` (the C's truncations, kept) |
| C5 | c `func_808001C0`; C14, C15 | block 0 (throat) | an emitter of 2; the mouth point moved 150 along the throat's pitch and yaw − 30 (`add_assign_direction`); `run_script`; a cone ±10 around the throat, speeds scale × 150..300; `spawn(2)` | **Draw:** the emitter's | as C4 |
| C6 | c `func_808002FC`; C15 | block 0 | an emitter of 6 at the mouth point; a cone ±10, scale × 100..200; `spawn(6)` | **Draw** | as C4 |
| C7 | c `func_80800404`; C15 | block 0 | twice (model points 0xC, 0xD): an emitter of 3 at the point; a cone around the throat with the C's offsets (−20, −25 / +25), scale × 50..100; `spawn(3)` | **Draw** | as C4 |
| C8 | c `func_8080064C`; C14, C15 | block 0 | `next_int_in(4, 7)` picks a pair of the jaw-point table (data); its two model points; the mouth known → both + the mouth's velocity; C4(start, end, `next_int_in(1, 3)` + the splash frames) | **Draw:** two, C4's | – |
| C9 | c `func_80800724`; C10 | block 0 (weights) | `model_of(marker)`; by state (FIRST_SWALLOW, SPIT_OUT, SWALLOW: the asset 0x1F2, 0x1F3, 0x1F4; else none): `translation_y_values(asset, animation timer, 0, bones 0x2A..0x2D, &mut weights)`; the morph applied (`apply_weights(model's morph, vertices_with(actor, model), model's vertices, 1, weights)`) | **Stop:** the block absent (§6.4) | – |
| C10 | c `func_80800838`; C19 (`PRE_DRAW`) | the vertex buffer's bit 0 (+0x14) | C9; `standard_pre_draw`; the buffer's bit := 1; the marker's skeleton has bone matrices → `transform_flagged_vertices(morph, vertices, section, 1, matrices)` | – | demand Q-5b3-11 |
| C11 | c `func_808008E8`; C14, C15 | block 0 (roar cooldown) | cooldown ≤ 0 → `play_one_shot(mouth point, roar)`, 2.5; else cooldown −= dt | – | – |
| C12 | c `func_80800968`; C14, C15 | block 0 (snap cooldown) | cooldown ≤ 0 → `play_one_shot(mouth point, snap)`, 1.5 (C15 counts it down) | – | – |
| C13 | c `func_808009CC`; C14, C15 | – | 4c `send_interrupt_with_words(main, 0x95, 0x116, 0xA)`; 4d `TransitWorld::warp_to(0x123, 1)` (`gcgoto_entrypoint_1`); `set_progress_flag(0x6E8)` | – | – |
| C14 | c `func_80800A14`; C15 (FIRST_SWALLOW, CUTSCENE) | block 0 | §6.2 (the bite) | C8's, C5's; **Draw:** the frame test | – |
| C15 | c `func_80800C88`; update | §6.2 | §6.2 | callees' | all 64 states |
| C16 | c `func_808013E8`; C18 | – | 4c: `main_player_reset_drone_walk`, `_retarget_walk(lake point)`, `_set_drone_byte_04(0)`, `_set_drone_byte_05(1)`, `_set_drone_on_arrival(forward_player_notice, own marker)`, `main_player_walk_to(lake point, 0.75)` | – | the C passes the actor as a word array and reads word 0 (the marker) |
| C17 | c `func_80801448`; C18 | behaviour 30 | `kit::talk::start_dialog(marker, text, options with bits 2..0 set, position, portrait 0xB3)`; `talking` := true | – | – |
| C18 | c `func_80801494`; C2, C15, C19 | block 0, lifecycle 16, state | §6.3 | – | the exit and entry actions of 8 states |
| C19 | c `func_808016B0`; message | – | §6.5 | – | – |
| C20 | q `func_80800000`; first update | block 1, local, timer, offsets, lifecycle 16 | §6.2 (first update) | **Draw:** one | – |
| C21 | q `func_80800140`; update | §6.2 | §6.2 | callees'; **Draw:** C22's chance | all 64 states |
| C22 | q `func_80800CC0`; C20, C21 | – | `floor_height_or_default(position, 500, −500, 0)` + the height offset | – | – |
| C23 | q `func_80800CFC`; C21 | lifecycle 20 | the target known; squared distance ≤ 4e6; height difference ≤ 500 (`abs`); no `CollisionWorld::segment_hit(from, to, normal, 0)` hit | – | – |
| C24 | q `func_80800DBC`; C21 | timer | `player_in_territory`; `standing_on(main)` none; the main player's state has trait 0x100000 (`func_800F6E00`); stable; `actors_of_id(0x1EF, 20)`: another of the same territory group nearer the player → false; last `!step_timer_or_expire(timer)` | – | the timer steps only when all tests passed |
| C25 | q `chquicksandbaddy_entrypoint_0`; C21, the emitters' callback | – | `next_unit() < 0.75`, C27 (the map has a colour) and the frame test → an emitter of 1, `run_script(…, 2.0, puff script)`, the colour, `spawn(1)` | **Draw:** one (and the emitter's) | – |
| C26 | q `func_80800FC8`; C21 | – | C27 → an emitter of `count`; `run_script(emitter, point, point, 1, sand script)`; count ≥ 2 → `set_sphere_radius_range(50, 100)`; the colour; `set_min_y(ground)`; last-bounce callback C25; `spawn(count)` | **Draw:** the emitter's | ground through `i32`, `i16` (kept) |
| C27 | q `func_808010A0`; C25, C26 | – | `current_map`: the sand colour for maps 0xB9, 0xC4; grey for 0x100, 0x10F, 0x15C; green for 0x106; else none | – | **the C writes the colour into a data table** (§7, O6: returned) |
| C28 | q `func_80801154`; C21 | block 1 | none → −1; the points in order until a zero point (`is_nonzero`); the nearest by the squared distance (the first wins ties); its copy and index | – | – |

Exceptions: O9 at C9 and C14 (the absent block, §6.4); none of O6, O7.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| Chompa local words 4..6 (+0x28) | game state | `ChompaLocal { unused: [f32; 4], mouth: Vec3 }` (R-local) |
| Chompa data block 0 (0x40 bytes, allocated on leaving LURK, freed on entering it) | game state | `Option<ChompaBlock>` in slot 0 (O4): `previous_mouth: Vec3`, `mouth_velocity: Vec3`, `step_timer`, `throat_yaw`, `throat_pitch`, `roar_cooldown`, `snap_cooldown: f32`, `jaw_weights: [f32; 4]`, `cleared: u8` (+0x3C, written only), `swallowing`, `splash_frames`, `mouth_known: u8` |
| Chompa lifecycle 16, 19; behaviour 30 | game state | visible (§0.2); private views `left_step` (over `kind_latch_2`), `talking` (over main's `BehaviourFlags::talk_latched`) |
| quicksand local words 0..2, 3, 4, 5, 7 | game state | `QuicksandLocal { target: Vec3, probe_timer: f32, look_timer: f32, deep_hold: i32, unused: f32, home_height: f32 }` (R-local); word 4 is also the swallow's previous time (O3 view `previous_time`) |
| quicksand data block 1 (0x24) | game state | `LandingPoints([Vec3; 3])` in slot 1, allocated when any prop 0x510 exists |
| quicksand `target_yaw` (+0x54), `target_pitch` (+0x50) | game state | the height offset above the floor (O3 view `height_offset`); `target_pitch` cleared on the spit only |
| quicksand lifecycle 16, 19, 20; behaviour 30; presentation 23..20 | game state | visible; private views `spat_to_point` (19), `target_known` (20, 5-0's `kind_latch`), `relocating` (30, over `talk_latched`), `relocate_tries` (`PresentationFlags::kind_index`; four bits, never past 8) |
| `D_80802204` (Chompa), `D_808013D8` (quicksand) | initialised data | the descriptors |
| Chompa: animation table, nine sounds, lake point, splash and spray scripts, the jaw-point table, the bite's mark lists, the spit's point | initialised data | `ChompaData {…}` |
| quicksand: animation table (read by state, §6.2), grab, spit, emerge sounds and times, the swallow timeline (10 rows), puff and sand scripts, two colour words (alpha) | initialised data | `QuicksandData {…}`; the timeline as `[SwallowEvent { time, value }; 10]` |
| `D_80801390`, `D_808013D4` as C27 writes them | not game state (a scratch colour) | C27's return value (§7) |

## 4. Types

Declarations: `workers/p5/g5b3/src/chompa.rs` (compiled).

- **T1 `ChompaLocal`**, **T2 `ChompaBlock`** (§3). `swallowing`,
  `mouth_known` are `bool` (O1: every writer stores 0 or 1);
  `splash_frames: u8`; `cleared: u8` kept for the layout.
- **T3 `QuicksandLocal`**, **T4 `LandingPoints`** (§3). `deep_hold` is
  the C's 0/1 word (the grab test, passed on as the spit's word).
- **T5 `SwallowEvent { time: f32, value: f32 }`** with the two special
  values as constants `INTERRUPT_0x26` (−1) and `JINGLE` (−2).
- **T6 states.** `chompa::state::{LURK 1, FIRST_SWALLOW 2, SPIT_OUT 3,
  SWALLOW 4, SETTLE 5, REFUSE 6, CUTSCENE 7}` (p);
  `quicksand_baddy::state::{LURK 1, HOLD 2, RELOCATE 3, EMERGE 4,
  SWALLOW 5, LOOK 6, LOOK_BACK 7}` (p).
- **T7 constants:** Chompa's depth (−3050), the lake radii (190, 200),
  the texts and flags (0x18B9, 0x1B9, 0x1819, 0x180E, 0x6E8), the
  interrupts (0x95, 0x96, 0x2F), the warp (0x123, 1), the pod nodes, the
  morph assets and bones; the quicksand's prop (0x510), id (0x1EF), the
  interrupts (0x34, 0x52, 0x6A, 0x26), jingle 0xB, the reach (2000, 500),
  the probe (60 up, 60 degrees, 300), the burrow animation (0x1E4), bone
  0x4D.
- **T8 `PlayerApi`** stand-in (demand on 4c's `PlayerWorld` names of
  `api_main_player.md`): the methods §6 names.

## 5. Functions (ids F…)

`<W>` is `ChompaWorld`, `QuicksandWorld` (K3; Chompa's adds 4c's
player API, `ProgressWorld`, `MusicWorld`, 4d's warp and pod; the
quicksand's 4b's spatial queries). Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chlakemonster_entrypoint_0` | `chompa::info` (and `entry`) | ported | C1 |
| F2 | `func_80800000_chlakemonster` | `chompa::first_update` | ported | C2 |
| F3 | `func_80800064_chlakemonster` | `chompa::on_remove` | ported | C3 |
| F4 | `func_80800090_chlakemonster` | `chompa::splash_between(world, actor, from, to, count)` | ported | C4 |
| F5 | `func_808001C0_chlakemonster` | `chompa::spray` | ported | C5 |
| F6 | `func_808002FC_chlakemonster` | `chompa::mouth_splash` | ported | C6 |
| F7 | `func_80800404_chlakemonster` | `chompa::foot_splashes` | ported | C7 |
| F8 | `func_8080064C_chlakemonster` | `chompa::jaw_splash` | ported | C8 |
| F9 | `func_80800724_chlakemonster` | `chompa::pose_jaw` | ported | C9 |
| F10 | `func_80800838_chlakemonster` | `chompa::pre_draw` | ported | C10 |
| F11 | `func_808008E8_chlakemonster` | `chompa::roar` | ported | C11 |
| F12 | `func_80800968_chlakemonster` | `chompa::snap` | ported | C12 |
| F13 | `func_808009CC_chlakemonster` | `chompa::warp_into_belly` | ported | C13 |
| F14 | `func_80800A14_chlakemonster` | `chompa::bite(world, actor, in_cutscene: bool, jaws_open: bool)` | ported | C14 |
| F15 | `func_80800C88_chlakemonster` | `chompa::update` | ported | C15 |
| F16 | `func_808013E8_chlakemonster` | `chompa::walk_player_to_lake` | ported | C16 |
| F17 | `func_80801448_chlakemonster` | `chompa::say(world, actor, text, options)` | ported | C17 |
| F18 | `func_80801494_chlakemonster` | `chompa::set_state` | ported | C18 |
| F19 | `func_808016B0_chlakemonster` | `chompa::on_message` | ported | C19 |
| F20 | `chquicksandbaddy_entrypoint_1` | `quicksand_baddy::info` (and `entry`) | ported | C1 |
| F21 | `func_80800000_chquicksandbaddy` | `quicksand_baddy::first_update` | ported | C20 |
| F22 | `func_80800140_chquicksandbaddy` | `quicksand_baddy::update` | ported | C21 |
| F23 | `func_80800CC0_chquicksandbaddy` | `quicksand_baddy::ground_height` | ported | C22 |
| F24 | `func_80800CFC_chquicksandbaddy` | `quicksand_baddy::target_reachable(world, actor, from, to) -> bool` | ported | C23 |
| F25 | `func_80800DBC_chquicksandbaddy` | `quicksand_baddy::should_grab` | ported | C24 |
| F26 | `chquicksandbaddy_entrypoint_0` | `quicksand_baddy::puff` (also the emitters' callback) | ported | C25 |
| F27 | `func_80800FC8_chquicksandbaddy` | `quicksand_baddy::throw_sand(world, point, ground, count)` | ported | C26 |
| F28 | `func_808010A0_chquicksandbaddy` | `quicksand_baddy::sand_colour(world) -> Option<[u8; 3]>` | ported | C27 |
| F29 | `func_80801154_chquicksandbaddy` | `quicksand_baddy::nearest_landing_point(world, actor) -> Option<(usize, Vec3)>` | ported | C28 |
| F30 | – | `chompa::track_mouth`, `step_sounds`, `swallow_arm`, `spit_out_arm` (F15's parts) | helpers (cut) | C15 |
| F31 | – | `quicksand_baddy::lurk`, `spit`, `relocate`, `emerge`, `swallow`, `throw_burrow_sand` (F22's arms and its tail) | helpers (cut) | C21 |

29 originals (19 + 10): all ported; helpers F30, F31 cut.

## 6. The cut

### 6.1 The descriptors

| Kind | update | alt. | draw | remove | handlers | first update | message | data |
|---|---|---|---|---|---|---|---|---|
| Chompa (0x300) | F15 | std | `draw_with_message_setup` (4a g1 F37: sends `PRE_DRAW`) | F3 | – | F2 | F19 | `ChompaLocal`; block 0 by F18 |
| quicksand (0x1EF) | F22 | std | `set_standard_draw` | – | – | F21 | – | `QuicksandLocal`; block 1 by F21 |

### 6.2 The updates

**Chompa** (F15). With the block (F30 `track_mouth`), when drawn this
frame (activity 12): model points 8 and 0xB more than √12000 apart →
`jaws_open`, and the splash frames := 10 if 0. The mouth point := the
mean of points 5 and 4. Mouth known → velocity := mouth − previous,
previous := mouth, velocity × 2, mouth += velocity (two frames ahead);
else previous := mouth, known. The throat point := the mean of points
0xB and 8; `throat_yaw` := `yaw_towards_point(mouth, throat)`,
`throat_pitch` := −`pitch_between_points(mouth, throat)`. Then (drawn
or not) the splash frames count down to 0.

By state:

- LURK: `player_within(lake point, 190)` and `main_player_stable` →
  REFUSE, unless the transformation mask is 1 and ability 0x15 is
  learned: then flag 0x1B9 clear → `show_intro_text(0x18B9, 2, 1, 0)`,
  set the flag, FIRST_SWALLOW; set → SWALLOW.
- FIRST_SWALLOW: `main_player_locked` → `main_player_set_lock_target(
  mouth)`; F14(false, jaws_open); drawn and swallowing →
  `main_player_move_to(mouth)`.
- SPIT_OUT (F30 `spit_out_arm`): jaws open → F8; `has_passed(0.4)` →
  F11, F5; else `first_passed(the two spit marks)` → F12, F5; stopped →
  SETTLE. Drawn and swallowing → `main_player_place(mouth − 275 up)`;
  at 0.4: control lock 0, `main_player_send_interrupt_at(0x2F, the spit
  point)`, `main_player_set_model_banjo_alone(1)`, swallowing := false.
- SWALLOW (F30 `swallow_arm`): locked → the lock target; jaws open → F8;
  then the first of: 0.07 → F12; 0.8 → `play_one_shot(mouth, gulp)`,
  swallowing, `_set_model_banjo_alone(0)`; 0.7 → F11; stopped → F13.
  Drawn and swallowing → `move_to(mouth)`.
- SETTLE: not `player_within_circle(lake point, 200)` → LURK.
- CUTSCENE: F14(true, jaws_open).
- REFUSE and others: nothing.

With the block (F30 `step_sounds`): the roar and snap cooldowns count
down (above 0). Drawn, both at or below 0: the animation 0x169 outside
0.61..0.77, or 0x1FD, 0x1FE → a step: `step_timer` above 0 → −dt; else
2.5 and, by `left_step`: set → `play_one_shot(mouth, splash step)`, F6
if jaws open else F7, cleared; clear → `play_one_shot(position, step)`,
set.

**Bite** (F14). Jaws open → F8. Drawn: by the animation's marks (four
lists of the data; `first_passed`): the first list → `play_one_shot(
mouth, chomp)`, `step_timer` := 0.85; else the second → F11, F5; else
the third → F12; else not within the fourth → `has_passed(0.965)` →
`play_one_shot(mouth, gulp)`, `request_constant(0, 2.0, 0.25)` (rumble);
in the cutscene → `send_to_actor_id(0x501, Message::SWALLOWED, 0)` (0xBC; D-W5-63: the first unit that needs it adds it to the catalogue; main's credits `chompas_lunch` names it privately `REMOVE_MESSAGE`); else swallowing,
`_set_model_banjo_alone(0)`. Else stopped outside the cutscene → F13.
Then the timer in (0.24, 0.31) and the frame test (mask 0xF) → F5.

**Quicksand first update** (F21): `props_with_id(0x510, 3)` (4b-1
`GridWorld`); any → block 1 (`resize_local_data(1, 0x24)`), the props'
positions as floats (`gspropctrl_entrypoint_11`), the rest cleared. Then
`kit::util::assign_territory_here` (4a: the route at the position) zero →
`mark_marker_for_deletion`, return. `home_height` := y; timer := 0.2;
`probe_timer` := 0; `height_offset` := y − F23 (with the offset 0);
`look_timer` := `next_float_in(20, 30)` (**Draw**); visible := false.

**Quicksand** (F22):

- LURK (F31 `lurk`): the sensed player point P. `step_timer_or_expire(
  look_timer)` → yaw towards the camera's position, LOOK. F25 →
  `deep_hold` := the main player's current state (4c
  `bs_getCurrentState`) nonzero; `send_interrupt(main, 0x34)` accepted →
  position := P; `play_one_shot(grab)`; `kit::util::reset_activity_radius(true)`;
  position := the main player's; y := the player's floor height (4c
  `PlayerCollision::floor_height`) + offset; health 1 → SWALLOW, timer 0,
  `previous_time` 0; else HOLD, timer 0.5. Else `home_height < P.y` →
  timer 0.2; `step_timer_or_expire(probe_timer)` → 0.5; the medium
  (`func_800F56AC`) not 0x14 and stable → target := P with the floor
  height; `target_known`. Else timer 0.2.
- HOLD (F31 `spit`): `step_timer_or_expire(timer)` →
  `play_one_shot(spit)`; map 0xB9 or 0xC4 and F24(position, target) →
  `send_interrupt_at_with_word(main, 0x52, target, !deep_hold)`,
  `spat_to_point`; else F29 some → the same with the landing point; else
  `send_interrupt_with_word(main, 0x6A, !deep_hold)`, not
  `spat_to_point`. Then `relocating`, tries := 0, `target_pitch` := 0,
  timer 1, RELOCATE.
- RELOCATE (F31 `relocate`): the timer expired → the look point (the
  player if `spat_to_point`, else the camera), yaw towards it, EMERGE;
  unless relocating with 6 tries or more → position := the territory
  volume's point (`territory_volume(group − 1, volume − 1)`), y := F23.
  Else, unless relocating with 6 or more: relocating; up to 3 probes:
  from 60 above the position towards `set_xz_direction(tries × 60,
  scaled_model_radius)`; a geometry hit → position += 300 × the hit
  vector (as the C: the end minus its copy after adding), y := F23,
  reset, stop; else `territory_volume_at(end, group − 1, volume − 1)` is
  −1 → position += `set_xz_direction(yaw towards the volume's point,
  radius)`, y := F23, reset, stop; else tries += 1. Then
  `sync_marker_rotation` (every frame of the state).
- EMERGE (F31 `emerge`): 4c `push_out_of_sphere(main, position, scale ×
  50, scale × 150)`; `play_one_shot_at_any(emerge sound, its times)`; at
  0.6, 0.69, 0.78, 0.87 (the first that passed) a packed sound with a
  falling pitch; stopped → `look_timer` := `next_float_in(20, 30)`,
  LURK, `kit::util::reset_activity_radius(false)`, timer 0.2.
- SWALLOW (F31 `swallow`): `previous_time` := timer; `count_up(timer)`;
  the first timeline row with previous ≤ time < timer: −1 →
  `send_interrupt(main, 0x26)`; −2 → `start_track(0xB)`; else a packed
  sound whose pitch field is value × 1023 (truncated to 11 bits).
- LOOK: `has_passed(0.09)` → the animation's timer := 0.91, LOOK_BACK.
- LOOK_BACK: stopped → `look_timer` := `next_float_in(20, 30)`, LURK.

Then F31 `throw_burrow_sand`: the state's animation (the descriptor's
animation table read by the state, as the C) is 0x1E4 → visible; at
0.07 or 0.92 → ground := F23; F27(position, ground, 5); y := ground;
F26(position). Else the timer in (0.2, 0.55) and `next_unit() < 0.5`
(**Draw**) → bone 0x4D's position → F27(bone, its floor + offset, 1).
Another animation → not visible.

### 6.3 Chompa's states (F18)

Leaving: LURK → block 0 (`resize_local_data(0, 0x40)`: zeros), the
three bytes at +0x3C cleared and `step_timer` 0 (the zeroed block
already), `set_input_frozen(true)`, visible. FIRST_SWALLOW →
`set_theme_phase(0)`.

`play_animation(state)`, then entering: CUTSCENE → the animation's timer
0.35; LURK → not visible, `set_input_frozen(false)`, the block freed;
FIRST_SWALLOW → F16, `set_theme_phase(1)`, `main_enter_pod_with_node_
camera(marker, 0, 6, 0x20)`; SPIT_OUT → pod (0, 8, 0x10),
`send_interrupt(main, 0x96)`, swallowing, `_set_model_banjo_alone(0)`,
`set_input_frozen(false)`, control lock 2; SWALLOW → F16, pod (0, 0xA,
0x20); SETTLE → not visible; REFUSE → `set_input_frozen(false)`, not
visible, F17(0x1819 without ability 0x15, else 0x180E).

### 6.4 The absent block (O9)

Block 0 exists from leaving LURK to entering it again. F15 tests it;
F9, F11, F12 and F14's stores do not. They run only when drawn (F14,
F15 gate on activity 12; `PRE_DRAW` comes from the draw) or from states
reached after LURK. A CUTSCENE start from the first update has no
block: it is not visible (lifecycle 16 is set only on leaving LURK), so
nothing reaches the block. The Rust code `expect`s the block in those
functions; the case that stops is a Chompa in CUTSCENE drawn by another
writer of lifecycle 16 (none found).

### 6.5 The message hooks

| Message | Chompa (F19) |
|---|---|
| `PLAYER_NOTICE` (0x32, the drone's arrival) | `set_main_player_control_lock(2)` |
| `DIALOG_ENDED` (0x2E) | `talking` := false; the dialog (the argument's high half) 0x180E → SETTLE |
| `MAP_LOADED` (0x49; 4a g2 N47's name, P1-02, not `CUTSCENE_STEP`) | `replace_progress_flag(0x6E8, false)` was set → SPIT_OUT |
| `PRE_DRAW` (0x1F) | F10 |

Every handled message replies 1. The quicksand baddy has no message
hook.

## 7. Idioms

- **The sand colour in a data table** (F28): the C stores the colour
  into the first three bytes of a data word and the emitter reads the
  word (the fourth byte, the alpha, is the data's). Nothing else reads
  it, and every reader writes it first: F28 returns the colour (O6) and
  the caller builds the RGBA with the data's alpha.
- **F15's tail and F14's chains** are `else if` chains of animation
  marks: the order is the C's (the first mark that passed wins).
- **The quicksand's tries** live in four bits of the presentation word;
  they never pass 8 (two probes after 6 is the most), so no wrap.
- **Chompa's mouth** is extrapolated two frames (velocity × 2) before
  the throat angles are taken; the order of the stores is kept (O8: the
  previous point is written before it is read again next frame only).

## 8. Names

| Original | Name |
|---|---|
| actor 0x300, 0x1EF | **Chompa**, **quicksand baddy** |
| model points 4, 5 (mean) | **mouth** (p) |
| model points 8, 0xB (mean) | **throat** (p) |
| points 8 and 0xB far apart | **jaws open** (p; the C's local is "splash") |
| Chompa block +0x3D, +0x3E, +0x3F | **swallowing**, **splash frames**, **mouth known** |
| quicksand word 5 | **deep hold** (p: the spit's word is its negation) |
| quicksand lifecycle 19, 20; behaviour 30 | **spat to point**, **target known**, **relocating** |

## 9. For the specification and the adapter

- **State:** both local blocks, Chompa's block 0, the quicksand's block
  1; the flags of §3; the timers; `target_yaw`, `target_pitch`; the
  player API's effects (locks, interrupts, warp, walk).
- **Cases:** every state of both kinds; Chompa with and without the
  ability and the mask, the flag 0x1B9 set or not, the cutscene start;
  the quicksand at one health, on the two maps and others, with 0 to 3
  landing props (and a zero point among them), relocating through all
  three probe outcomes and with 6 tries.
- **Draws:** C8's pair and count, C14's frame test, C20's look time,
  C21's sand chance, C25's chance, the emitters.

## 10. Considered and rejected

- **Chompa's block as `Motion` or local words:** it is a data block of
  its own that the C allocates and frees by state (O4 `Option`).
- **One splash function for C5, C6, C7:** the emitter counts, scripts,
  cones and points differ; three functions as the C.
- **The lake platform in this unit:** it is 5d-4's (shared TU).

## 11. Open questions

- **Q-5b3-11 (demand against `bt_render::model` / `bt_assets::model`,
  4a group 1). The jaw morph's callees have no item:** `func_800B2768`
  (the model's morph section) and `func_800AE080` (the skeleton's bone
  matrices, which 4a's `release_skeleton` also passes on).
  Recommendation: `ModelWorld::morph_of(model)` and
  `SkeletonWorld::bone_matrices(handle)` from their owners; planned with
  those names.
  **Answered (2026-12-12, P2-24):** as planned: `morph_of` and
  `bone_matrices` go into the owners' blocks as (P) (wave-4 change, part
  A's work item); an owner's name wins where its plan has one.
- **PC-5b3-3 (plan check 5b-3). Message 0xBC** (Chompa tells the
  credits' lunch, actor 0x501, that it is swallowed) is not in the
  catalogue; main's `chompas_lunch` keeps a private `REMOVE_MESSAGE`.
  P2-18 names messages by their senders.
  **Answered (provisional, D-W5-63, 2026-12-22):** `Message::SWALLOWED`
  (0xBC) in the catalogue; the first unit that needs it adds it.
- **PC-5b3-4 (plan check 5b-3). The bone list of a handle** has no port
  item on main (no `doc(alias)`); two local traits name it
  (`ChunkIceEnv::bone_list`, `ExploderServices::instance_bones`).
  Applied as a services method `bone_list(id) -> BoneListRef` (rule 19a:
  the existing name wins); the section getter is main's
  `ModelWorld::model_section(model, Section::AtOffset40)`.
  **Answered (provisional, D-W5-64, 2026-12-22):** as applied: the bone
  list is a method `bone_list(id) -> BoneListRef` of Chompa's services
  trait (rule 19a); no core item now.

## 12. Checks

- [x] All 29 functions read in full (and the platform's 13); each of
      the 29 once in §5.
- [x] Draws listed; the stop of §6.4.
- [x] F15 (190 lines) cut (F30); F22 (220 lines) cut (F31).
- [x] Declarations compile (scratch crate).
- [ ] Not checked: whether lifecycle 16 gates the draw for these two
      kinds (§6.4 rests on it); the 4c by-slot callees without names
      (`func_800F6E00`, `func_800F56AC`) are named from their bodies; the
      asm review's notes on F22 and F29 agree with the C read here.
