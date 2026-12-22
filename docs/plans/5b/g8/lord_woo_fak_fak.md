# Plan: `actors::bosses::lord_woo_fak_fak` (from `ch/anglerboss.c`, decomp `dd255b2`; Lord Woo Fak Fak, without the lure light)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-8 (2026-12-22):** the callees, messages, flag accessors, bounds and module paths are aligned with main (`main` at `beda6cd`); the record of every change (old → new), the items main lacks (M1–M8) and the questions PC-5b8-1 to PC-5b8-9 (answered provisionally by D-W5-76 to D-W5-79, 2026-12-22) is `claude-workspace/wave5/coord/plancheck/PC_5b-8.md`. The plan's own questions keep their history: where an Answered line names a (P) item that main now has under another name, main's name in the plan's tables wins; `mr_patch.md` §0.6 maps every callee to main's item. Bounds follow rule 19a as `mr_patch.md` §0.1 states it (no group base trait); the shared boss shot is `actors::bosses::mr_patch::boss_shot` (PC-5b8-1, D-W5-76).

Read with `mr_patch.md` §0 (the group's pattern, fields, messages,
questions).

## 1. Summary

The anglerfish boss of Jolly Roger's Lagoon (0x45D). The player is
walked in (or placed on a retry); he rises, glides from his home to
waypoint 4, talks, then fights in two phases. **Boils:** one of six
boils is exposed; he swims between waypoints 0 and 1, turns to the
player and spits flares; a shot into the exposed boil pops it, the next
random hidden boil is exposed. **Eye:** with all boils popped he shows
his eye (six hits), swims, blows bubbles that trap the player, spits
flares (homing, faster as the eye weakens). Beaten: he rises to waypoint
3, the jiggy appears at his lure bone, later shots make him taunt. The
shape: one kind with `WooFakFak` (block 0), `Motion` local, a lure light
(own kind, `lord_woo_fak_fak_parts.md` §A) and a mouth actor (0x298)
held as markers.

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. `S` = the state, `B` the block.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `changlerboss_entrypoint_0` | – | – | – | the descriptor (§6.1) |
| C2 | `func_80800018`; first update | B, territory bit 0, presentation 7..6 (`light_mode`, §0.2), draw mode | `sounds_are_positional` on; presentation 7..6 := 3; `home` := position; five waypoints (`kit::marker::props_of_id_and_selector` 0x154, selectors 0x32..0x36, one each); toggle 1, markers none, phase boils, eye hits 6; six × C11 hidden; ignore hit sources 0x40; parade → at waypoint 4, S 29, draw mode 1, sound, return; flag `DEFEATED` → draw mode 1, collidable, C9 S 26, at waypoint 3 with its yaw, the title card (`show_map_intro_text(true)`), return; draw mode 2, timer 2; flag `RETRY` → at waypoint 4, C9 S 4, player forced and placed at waypoint 2, say `RETRY`, C26 (0x12, 0x30), `music_pending`; else player forced, walk with the notice callback to waypoint 2 (300), C26 (0x22, 0x20), the title card | – | each branch |
| C3 | `func_808002E0`; update | B, local | `target_player` := C32; the player's position (present) or the listener's; C33; C34 (burst particles); C29 (HUD); C30 (idle particles); `frame_flag` and a mouth actor → it at bone 0xB; then the state's step (§6.2) | – | each S; player present / not |
| C4 | `func_80800B7C`; message hook | many | §6.3 | – | each message; default 0 |
| C5 | `func_80800F14`; C4 (`PRE_DRAW`) | – | part selectors 1..26 from `parts`; standard pre-draw; the lure's light handle when the lure is `visible` (R-other, Q-5-4) else 0; the render callback (4, handle in the low half or'ed with 0x30000, 0, `alpha`); the vertex instance (+0x60) | – | lure none / hidden / visible |
| C6 | `func_80800FEC`; draw | – | a mouth actor → its standard draw; his own draw (`func_801018A4`); a lure → it to bone 0xB | **Draws** the mouth actor, himself | [D] §7 (the mouth actor's handle) |
| C7 | `func_80801070`; C4 (`SHOT`) | B | the struck section (`Marker::contact_kind`, §0.2); `DEFEATED`: in S 26 say a struck taunt (random of three), S 27; else boils phase: section − 1 in 0..5 and exposed → C11 popped, S 9, burst timer 2, two sounds; then 5 left → marker solid off, C35, C26 (0x1E, 0x30); eye phase and section 8: eye hits − 1: 0 → solid off, S 24; 5 → solid off, C35, C26, S 22, sound; 3 → S 20, counter 3; else S 22, sound | – | sections 0, 1, 6, 7, 8; boil states; eye hits 6..1 |
| C9 | `func_808012E0`; many | B, timer, solid | `play_animation`; entries: 2 sound, theme 1, C26 (0, 48), the lure's state 2; 3 intro text (0x18B9, 5), timer 4; 5 timer 4..6; 6, 14 within 800 of the goal waypoint → toggle; solid; C14; 7, 15 toggle, target speed 0; 13 timer 2..3; 8 counter by C19 (< 4 → 2, else 1); 11 timer 2, C35, C26 (28, 48), HUD 0xFE hidden; 12 say `EYE_SHOWN`; 17 timer 2; 19 counter 1; 22 solid off; 20 timer 1.5..2.5; 24 theme 0, sound, C35, C26 (22, 56); 25 say `DEFEATED`; 26 solid, timer 5..8; 27, 28 solid off | – | each S of the switch and one other; distance 799/801 |
| C11 | `func_808015F4`; C2, C7, C12 | `boils`, `parts` | the boil's state; per state 0..2 the boil's part list (ROM, −1-terminated): on for the new state, off for the others | – | boils 0..5, states 0..2 |
| C12 | `func_808016A8`; C14, C3 | – | random boils 0..5 until one is hidden; C11 exposed | – | terminates while a hidden boil exists (§7) |
| C13 | `func_8080170C`; C4 (`DIALOG_ENDED`) | B, flags | by text: `START`, `RETRY` theme 5, C28, camera snap, flag `RETRY`, unlock replay 0x26, C12, S 6; `DEFEATED` S 26, replay → C28, leave replay; else defer 3, flag `DEFEATED`; `EYE_SHOWN` C28, eye phase, S 14; `BOILS_GONE` C28, C12, S 6, solid; `BUBBLE_HINT` C28, S 19, solid; taunts 0x1037..0x103D → S 26; `INTRO` `intro_ended`; `REPLAY_DIED` choice > 0 restart, else leave | – | each text and one other; choice 0 / 1 |
| C14 | `func_808018E8`; C9 | local speed, `target_speed` | speed 10; target 900 when `hurried`, else 400 | – | both |
| C15 | `func_80801948`; C3 | local speed, B | speed approaches the target at 600/s; `move_actor` (6); within 400 of the goal waypoint: `hurried` → off, target 400; true | – | distance 399/401 |
| C16 | `func_80801A10`; C3 | target angles, yaw, pitch | angles to the goal waypoint; yaw and pitch approach (0.1, 2 · dt, 60 · dt); the facing test (8) | – | – (the test's answer unused) |
| C17 | `func_80801AF0`; C3 | as C16 | the same towards `target_player`'s position | – | true / false |
| C18 | `func_80801BC8`; C3 | position y | below waypoint 3's y → up 120/s, clamped | – | y below / at / above |
| C19 | `func_80801C50`; many | – | boils not popped | – | 0..6 |
| C20 | `func_80801CD8`; C3 (S 16) | – | every fourth frame (the frame counter masked) defer 2 | – | [D] no result |
| C21 | `func_80801D0C`; C4 (`AFTER_LOOP` 0) | B | `spawn_at_actor` 0x298 (5a-5's dummy jiggy of `ch/dummyjigsaw.c`, D7: main's `collectibles::dummy_jiggy::DUMMY_JIGGY`, which replaces `ids::MOUTH_ACTOR`, P4-04; Q-5b8-10; none → panic "lord woo fak fak: mouth actor spawn failed", P1-11's guard, `anglerboss.c`:1130); its partner := him; `mouth_actor`; it leaves the cube grid (`kit::util::leave_cube_grid`), target class 2 (`markers::set_draw_layer`), not collidable, `visible` off; at bone 0xB | – | – |
| C22 | `func_80801DA0`; C4 (`MAP_LOADED`) | `lure` | `spawn_at_actor` 0x45E (none → panic "lord woo fak fak: lure spawn failed", P1-11's guard, `anglerboss.c`:1145), his scale, partner, `lure`; parade → its state 2; else `RETRY` → 3 | – | the three cases; [D] the C's `int` result |
| C23 | `func_80801E3C`; C4 (`AFTER_LOOP` 1) | – | the target player's position; bone 0xB found → flare 0x45F at it (`spawn_at_point`, yaw 0; none → panic "lord woo fak fak: flare spawn failed", P1-11's guard, `anglerboss.c`:1169); velocity towards the player; its kind value := the slot; boils → speed 1000, eye → remap (eye hits 1..3 → 2000..1500) and its `kind_latch` (homing); partner | – | bone found / not; phases; eye hits 1, 3, 6 |
| C24 | `func_80801F54`; C4 (`AFTER_LOOP` 2) | – | bone 10's point; three bubbles 0x460 at 200..300 ahead (pitch, yaw ± 10) with velocity 1000..1400 away from the bone, partner, scale 0.8..1.2 | – | spawn none / some |
| C25 | `func_80802108`; C4 (`AFTER_LOOP` 3) | `mouth_actor`, `lure` | the mouth actor's marker deleted; `OWNER_GONE` to the lure; both none; bone 11's point or none; the jiggy 0x25 there (5a-5); found → its `sounds_are_positional`, C27 (track the jiggy, node 25, flags 0x438) on the boss re-read from his marker (§7) | – | bone found / not; jiggy spawned / not |
| C26 | `func_808021E4`; many | – | T-G1 start with his own marker as track | – | – |
| C27 | `func_80802210`; C26, C25 | `shot_held` | T-G1 start | – | held both ways |
| C28 | `func_80802288`; many | `shot_held` | T-G1 release (`main_release_pod(false)`) | – | held both ways |
| C29 | `func_808022C4`; C3 | – | S 5..24 except 11, 12: HUD 0xFE := boils left (boils) or eye hits (eye) | – | S 4, 5, 11, 24, 25 |
| C30 | `func_80802340`; C3 | – | by the animation id: 0x3EC (within 0.25..0.8 and chance 0.15), 0x330 (0.25..0.75, chance 0.1; a sound by time), 0x33F (at 0.85) → C31 | – | each id and one other; chances |
| C31 | `func_80802430`; C30 | – | `frame_flag`: bone 10's point; slot 1..3's emitter; a particle with the scale × 1.3 bands, the height y + 1000, the yaw range ± 75 | – | **trap points** (y + 1000 to s16 through s32; yaw ± 75 to s32, s16); [D] no result |
| C32 | `func_808025AC`; C3 | – | `target_player(0x400)` or the main player | – | found / −1 |
| C33 | `func_808025EC`; C3 | `boil_points`, `eye_point` | the six boils' bones (ROM table), bone 0xC | – | – |
| C34 | `func_80802680`; C3 | `burst_timers` | the model centre 600 down; per boil with a timer > 0: scale remap, timer − dt, a particle from the boil to the centre (slot 1) | – | timer 0 / 0.01 / 2 |
| C35 | `func_808027F8`; C7, C9 | yaw, pitch, targets | `target_yaw` and yaw := the yaw towards the origin; `target_pitch` and pitch 0 | – | – |

Ids C8 and C10 are not assigned (left out when the rows were cut; the
33 functions are C1..C7, C9, C11..C35; the lure light's four are in
`lord_woo_fak_fak_parts.md`).

Exceptions: none of O6 or O7. Notes: C12's loop terminates by the
callers' invariant (§7).

## 3. State

| Original | Class | Becomes |
|---|---|---|
| data block 0 (0x130) | game state | `WooFakFak` (T-W4) |
| local words | game state | `Motion` (R-motion; `speed`, `velocity`; `impl KindState for Motion`, M4) |
| `target_pitch`, `target_yaw`, `timer` | game state | 4a's, 5-0's fields |
| `B_808030B0` | game state | `LordWooFakFakContent::target_point`, named by `ReplyRef::WooFakFakTarget` (P1-22, Q-5b8-6) |
| the descriptor, boil bones and part lists, sounds, particle scripts | initialised data | the descriptor; `LordWooFakFakData` (T-W7) |

Offsets checked: parts +0x01..+0x1A, boils +0x1B..+0x20, timers
+0x24..+0x3B, points +0x3C..+0x8F, shorts +0x90..+0x97, speed +0x98,
markers +0x9C, +0xA0, waypoints +0xA4..+0x11B (five × 0x18: position,
a word, yaw +0x10, a word), home +0x11C, player +0x128, bytes
+0x12A..+0x12F. Byte +0x00 is never touched (the part loop starts at 1).

## 4. Types

Declarations: `workers/p5/g5b8/src/lord_woo_fak_fak/mod.rs` (compiled).

- **T-W1 `states`** (1..30 without 23's only entry; names p).
- **T-W2 `BoilState(u8)`** `EXPOSED`, `HIDDEN`, `POPPED` (O2).
- **T-W3 `Phase(i16)`** `BOILS`, `EYE` (O2).
- **T-W4 `WooFakFak`** (`KindState`, `ShotHolder`); `waypoint` 0/1
  (O2), `target_player` `PlayerSlot`, markers `Option<MarkerId>`.
- **T-W5 `WooFakFakLocal`** = `Motion`.
- **T-W6 `LordWooFakFakContent`**, **T-W7 `LordWooFakFakData`** (the
  boil part lists as lists, PORTING_GUIDE §8).
- Constants (p): `ids` (0x45D, 0x45E, 0x45F, 0x460, 0x46C; 0x298 is
  `collectibles::dummy_jiggy::DUMMY_JIGGY`; ids other kinds name go to
  `actor_ids`, D-W5-68), `flags` (`RETRY` 0x1AF, `DEFEATED` 0x377;
  0x6AD is main's `ui::intro_text::SHOWING_FLAG`, set while a title card
  shows: the plan's `INTRO_HEARD` meant that, plan check 5b-8),
  `texts`, `messages::BUBBLE_TIMED_OUT` (0x0A, a module constant, P1-01, P1-03); the jiggy 0x25, HUD 0xFE,
  speaker 0xB4, replay entry 0x26, the animation ids 0x3EC, 0x330,
  0x33F.

## 5. Functions (ids F…)

`<W>` is `LordWooFakFakWorld` (`LordWooFakFakServices`, `mr_patch.md` §0.1). Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `changlerboss_entrypoint_0` | `lord_woo_fak_fak_info`, `_entry` | ported | C1 |
| F2 | `func_80800018` | `first_update` | ported | C2 |
| F3 | `func_808002E0` | `update` + `update_intro_states`, `update_boil_states`, `update_eye_states`, `update_end_states` | split (344 lines) | C3 |
| F4 | `func_80800B7C` | `on_message` + `on_after_loop`, `answer_target_points` | split (107) | C4 |
| F5 | `func_80800F14` | `pre_draw` | ported | C5 |
| F6 | `func_80800FEC` | `draw` | ported | C6 |
| F7 | `func_80801070` | `on_shot(world, actor, attacker)` | ported | C7 |
| F8 | `func_808012E0` | `set_state` + `enter_late_state` | split (83) | C9 |
| F9 | `func_808015F4` | `set_boil_state(world, actor, boil, BoilState)` | ported | C11 |
| F10 | `func_808016A8` | `expose_random_boil` | ported | C12 |
| F11 | `func_8080170C` | `on_dialog_ended(world, actor, text)` (+ choice, see §7) | ported | C13 |
| F12 | `func_808018E8` | `start_swim` | ported | C14 |
| F13 | `func_80801948` | `swim -> bool` | ported | C15 |
| F14 | `func_80801A10` | `turn_to_waypoint -> bool` | ported | C16 |
| F15 | `func_80801AF0` | `turn_to_player -> bool` | ported | C17 |
| F16 | `func_80801BC8` | `rise` | ported | C18 |
| F17 | `func_80801C50` | `boils_left -> usize` | ported | C19 |
| F18 | `func_80801CD8` | `pulse` | ported | C20 |
| F19 | `func_80801D0C` | `spawn_mouth_actor` | ported | C21 |
| F20 | `func_80801DA0` | `spawn_lure` | ported | C22 |
| F21 | `func_80801E3C` | `spit_flare` | ported | C23 |
| F22 | `func_80801F54` | `blow_bubbles` | ported | C24 |
| F23 | `func_80802108` | `spawn_jiggy` | ported | C25 |
| F24 | `func_808021E4` | `shot(world, actor, node, PodFlags)` | ported | C26 |
| F25 | `func_80802210` | `mr_patch::boss_shot::start` | merged (T-G1) | C27 |
| F26 | `func_80802288` | `mr_patch::boss_shot::release` | merged (T-G1) | C28 |
| F27 | `func_808022C4` | `update_hud` | ported | C29 |
| F28 | `func_80802340` | `idle_particles` | ported | C30 |
| F29 | `func_80802430` | `idle_particle` | ported | C31 |
| F30 | `func_808025AC` | `pick_target_player -> PlayerSlot` | ported | C32 |
| F31 | `func_808025EC` | `update_points` | ported | C33 |
| F32 | `func_80802680` | `burst_particles` | ported | C34 |
| F33 | `func_808027F8` | `face_forward` | ported | C35 |

33 originals: 28 ported, 3 split, 2 merged.

## 6. The cut

### 6.1 The descriptor

| update | alt. | draw | remove | handlers | first update | spawn | message | blocks |
|---|---|---|---|---|---|---|---|---|
| F3 | `follow_path` (hook) | F6 | `None` | `Some(HandlersRef::DAMAGEABLE)` | F2 | std | F4 | block 0 `WooFakFak` |

### 6.2 The update (F3) and the set-state (F8)

`update`: the per-frame part of C3, then by S: `update_intro_states`
(S 1: collidable := `frame_flag`; the timer → `door::messages::CLOSE` to the door
0x46C; while no title card shows (`SHOWING_FLAG` clear) the intro line once (`intro_shown`);
`noticed` and `intro_ended` → unlock, S 2. S 2: stopped → S 3. S 3:
timer; the glide `home` → waypoint 4 eased over 4 s; done → S 4, say
`START`, C26 (0xA, 0x30). S 4: collidable := `frame_flag`),
`update_boil_states` (S 5 C16, timer → 6; 6 C16, C15 → 7; 7 C15, C17 →
8; 8 C17, at 0.7 defer 1, at 0.999 counter − 1, 0 → 5; 9 stopped: by
C19 0 → 11, 5 → say `BOILS_GONE`, 10, else C12, 6; 11 timer → sound,
draw mode 1, `set_blink_state(1)` and `set_blink_step(3)` (presentation 13..12, 11..9; §0.2), 12),
`update_eye_states` (13 timer → 14; 14 C16, C15 → 15; 15 C15, C17 → 16;
16 two sounds by time, 0.4..0.75 C20, C17, stopped → 18 counter 2; 17
C17, counter 0 and no bubble left (`first_of_id` 0x460) → 13, timer
and counter > 0 → 18; 18 C17, 0.7 defer 1, stopped: counter − 1 = 0
and no bubble → 13, else 17; 19 and 21 C17, 0.7 defer 1, 0.999
counter − 1 = 0 → 13; 20 C17, timer → 21; 22 stopped → `hurried`; eye
hits 5 → say `BUBBLE_HINT`, 23, else solid off, 19),
`update_end_states` (24 stopped → 25; 25 C18; 26 C18, not
`shot_held` and the timer expired and the player within 1400 → a taunt
(random of five), 27; 29 stopped → state 30). Each `match` ends with
`_ => {}`.

`set_state`: the C9 entries for S 2..13 in `set_state`, S 14..28 in
`enter_late_state`, after `play_animation`; the order inside each
entry as the C.

### 6.3 The message hook (F4)

| Message | Helper | Reply |
|---|---|---|
| `AFTER_LOOP` | `on_after_loop`: 0 C21, 1 C23, 2 C24, 3 C25 | 1 |
| `DIALOG_ENDED` | C13 (text and choice from the argument's halves) | 1 |
| `SHOT_END` | inline: 0xE → not held; 0x19 → `door::messages::OPEN` to the door 0x46C, C26 (0xE, 0x10) | 4 after the new shot, else 3 |
| `SHOT` | C7 | 1 |
| `messages::BUBBLE_TIMED_OUT` | inline: S 17 → S 19 | 1 |
| `MAP_LOADED` (P1-02, P1-03) | inline: not `DEFEATED` or the parade → C22 | 1 |
| `PLAYER_NOTICE` | inline: `noticed`, lock 2 | 1 |
| `ACTIVATED` | inline: not `DEFEATED` → defer 0; `music_pending` → theme 1, cleared | 1 |
| `PLAYER_DIED` | inline: replay → say `REPLAY_DIED` | 1; 0 outside the replay |
| `PARTY_DEFEATED` | inline: theme 0, S 28 | 1 |
| `TARGET_POINTS` | `answer_target_points`: needs `frame_flag` and not `DEFEATED`; boils: the first exposed boil's point, none → 0; eye: `eye_point`; into `target_point`, the reply pointer `ReplyRef::WooFakFakTarget` (P1-22) | 1; 0 as said |
| `PRE_DRAW` | C5 | 1 |

## 7. Idioms

- C6 [D]: the C tests the mouth actor's handle (+0xA0) and then reads
  the handle to draw at a byte offset that is not +0xA0 in the readable
  copy (a pointer-arithmetic slip of the decompiled text); the plan
  draws the mouth actor; the porter confirms from the assembly.
- C25: the jiggy's spawn may grow the actor list; the C re-reads the
  boss from his marker before the shot. The port keeps his `MarkerId`
  and resolves it after the spawn (stage F: deferred spawns; the order
  kept).
- C12 loops until it finds a hidden boil: its callers run it only with
  at least one hidden boil (C13 `START`/`RETRY`: six hidden; S 9 with
  1..4 left; `BOILS_GONE` after the first pop). The port keeps the
  loop (the random draws' count is part of the contract).
- C13's choice is the argument's second half (0xCEB's answer).
- C20 [D]: K&R without a result.

## 8. Names

- N1 **boil**: one of six weak spots (bones by the ROM table);
  **exposed**, **hidden**, **popped** (`BoilState`).
- N2 **goal waypoint**: waypoint 0 or 1 (`waypoint`), the swim's goal;
  waypoints 2 (the player's place), 3 (the beaten height), 4 (the
  fight's start) are fixed points.
- N3 **mouth actor**: the 0x298 actor he keeps at bone 0xB: 5a-5's
  dummy jiggy (`collectibles::dummy_jiggy`, D7).
- N4 **hurried**: after an eye hit he swims at 900 to the next goal.

## 9. For the specification and the adapter

- Stub results: the parade, `DEFEATED`, `RETRY`, `SHOWING_FLAG`, the
  replay both ways; `target_player(0x400)` −1 and a slot; the bone
  queries found / not; `first_of_id(0x460)` none / some; the frame
  counter's masked value 0 and other.
- Bands: 400 (C15), 800 (C9, squared 640000), 1400 (S 26, squared
  1960000), eye hits 6, 5, 3, 1, 0; boils left 5, 4, 3, 0; animation
  times 0.4, 0.7, 0.75, 0.999.
- `TARGET_POINTS` through `ReplyRef::WooFakFakTarget` (P1-22, Q-5b8-6).
- DEVIATIONS rows (P1-11): C21 "lord woo fak fak: mouth actor spawn
  failed" (`anglerboss.c`:1130), C22 "lord woo fak fak: lure spawn
  failed" (:1145), C23 "lord woo fak fak: flare spawn failed" (:1169):
  the C writes through each spawn's result unchecked; guards never hit.

## 10. Considered and rejected

- **The eye and boil phases as two kinds of state machine**: rejected;
  one state set, the phase as `Phase` (the C's).
- **Boil part lists as code**: rejected; ROM tables read at run time (§8).

## 11. Open questions

- **Q-5b8-10 (this unit, against the registry, Q-5-7).** Actor 0x298,
  spawned at his mouth bone and drawn by him, is not a kind of this
  group; the plans read do not name it. Options: (a) the coordinator
  names its owner and name; (b) keep `ids::MOUTH_ACTOR`. Recommendation:
  (a); planned as (b) until then.
  **Answered (2026-12-12, P4-04):** the coordinator names the owner of
  actor 0x298; the owner's name wins at port time (the porter renames);
  until then `ids::MOUTH_ACTOR`.
  **Answered (2026-12-13, D7):** the owner is found: actor 0x298 is
  the dummy jiggy of `ch/dummyjigsaw.c` (`chdummyjigsaw_entrypoint_0`,
  read from its descriptor in the fork), 5a-5's
  `collectibles::dummy_jiggy` (`jiggy.md`, F16). The plan cites it;
  the id constant takes 5a-5's name at port time (P4-04).
  *Plan check 5b-8:* on main the name is
  `bt_game_content::collectibles::dummy_jiggy::DUMMY_JIGGY`.

## 12. Checks

- [x] The C of every function read in full; all 33 in §5 once.
- [x] Contract complete; stops and wraps "none" unless said.
- [x] Bands in §9; trap points marked (C31).
- [x] Closed sets: `BoilState`, `Phase`, `waypoint`.
- [x] Long functions split (F3, F4, F8).
- [x] No values of initialised data; no quoted C.
- [x] `cargo check` passes.
- [ ] Not checked: the assembly of C6 (the mouth actor's handle), C20,
      C31. `_capod_14`'s argument is settled by main (`keep_view:
      false`, `mr_patch.md` §0.5's plan check note).
