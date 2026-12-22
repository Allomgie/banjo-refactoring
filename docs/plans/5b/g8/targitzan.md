# Plan: `actors::bosses::targitzan` (from `ch/statueboss.c`, decomp `dd255b2`; Targitzan)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-8 (2026-12-22):** the callees, messages, flag accessors, bounds and module paths are aligned with main (`main` at `beda6cd`); the record of every change (old → new), the items main lacks (M1–M8) and the questions PC-5b8-1 to PC-5b8-9 (answered provisionally by D-W5-76 to D-W5-79, 2026-12-22) is `claude-workspace/wave5/coord/plancheck/PC_5b-8.md`. The plan's own questions keep their history: where an Answered line names a (P) item that main now has under another name, main's name in the plan's tables wins; `mr_patch.md` §0.6 maps every callee to main's item. Bounds follow rule 19a as `mr_patch.md` §0.1 states it (no group base trait); the shared boss shot is `actors::bosses::mr_patch::boss_shot` (PC-5b8-1, D-W5-76).

Read with `mr_patch.md` §0 (the group's pattern, fields, messages,
questions).

## 1. Summary

The totem boss of Mayahem Temple (0x447). The player is walked to the
arena point (or placed on a retry); he closes the door, rises, talks,
assembles (the shield rises, the guards appear) and fights in four
phases: his sections spin, the phase's joints that face the player
shoot darts, the player shoots the phase's hittable parts (a part hit
is out for 2.5 s); enough hits (by phase, 100 in easy mode) lose the
section (an exploding model, the top piece sinks), he calls minions
(5b-1's walker kind 0x112) and unwinds until they are gone. After the
fourth phase he talks, collapses on a HUD timer, explodes; a ring of
ten darts, the jiggy, the door opens. The shape: one kind with
`Targitzan` (block 0), a custom hit test (`custom_hits`), bone poses on
`Message::POSE` (P1-03's `POSE_BONES`).

## 2. Contract (ids C…, one per function, C n = F n)

No stop, no wrap, no draw unless said. `S` = the state, `B` the block.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chstatueboss_entrypoint_0` | – | – | – | the descriptor (§6.1) |
| C2 | `func_8080000C`; first update | B | `DEFEATED` and no parade → the title card (`show_map_intro_text(true)`), delete, return; C6; ignore hit sources 0x41; counters 0; the minion points (`props_of_id_and_selector` 0x154, selectors 0x32..0x35, one each), the player point (0x320, 0x32), the guard points (0x320, 0x33, ≤ 4 records in the block, the callee's limit 40: the port keeps at most 4 and reports a list past them, D-W5-79); parade → four sections shown, S 26, return; not `RETRY` → player forced, walk (running) with the notice callback to the player point (130), `shot_held`, the pod camera entered directly (track his marker, no target, node 0xC, flags 0x20), the title card; retry → four sections shown, player forced, placed, walk, S 6, say `RETRY`, defer 3 and 4, `skip_appear`, `shot_held`, the pod camera (0x12, 0x30), theme 1 | – | each branch |
| C3 | `func_80800298`; update | B | `keep_out_of_cylinder` (400, −100, 550, 2); S ≥ 7 → HUD 0xF3 := 16 − total hits; the jiggy's `collected_state` (5a-5, `func_800D0B68`, P1-24; `statueboss.c`:266) answers 0 → it follows bone 0xA (not below his y) (`move_collectible`); the state's step (§6.2); the spin mode: 1 C11, 2 C12; C22 (the loop's on: S 5's window or spin mode 1); C20 (may shoot in the spin states); C14 | – | each S and one other |
| C4 | `func_80800934`; message hook | many | §6.3 | – | each message; default 0 |
| C5 | `func_80800B74`; draw | – | part selectors 1..21 from `parts`; the standard draw | **Draws** the model | [D] no result |
| C6 | `func_80800BE0`; C2 | B | sections 0..3 hidden, 4 shown (C16); every phase's parts `HIT`; angles 0; joints rest; part timers 1..21 zero; phase 0 | – | – |
| C7 | `func_80800D30`; C8 | `parts` | the phase's parts `HITTABLE` | – | phases 0..3 |
| C8 | `func_80800DA8`; many | B, collidable | `play_animation`; entries: 2 shot (16, 48), `door::messages::CLOSE` to the door 0x450; 3 shot (0, 48), defer 3, theme 1; 5 four sections shown, intro text (0x18B9, 4), shot (6, 48), `door::messages::OPEN` to the shield 0x449, defer 4; 8, 12, 16 hits 0, phase 1, 2, 3, the section's model explodes (0x7C8..0x7CA at the section's angle); 9 say `PHASE`, shot (10, 48), then as 13, 17, 21: defer 1; 7 theme 2, flag `RETRY`, unlock replay 0x23, C27, then as 11, 15, 19: collidable, C7; 20 hits 0, not collidable, model 0x7CB; 23 shot (20, 48), say `DEFEATED`; 24 sound, HUD timer shown (4b g2's `enable_timer` (0, 1), F11, `func_800CE88C`, P4-01; `statueboss.c`:705) and started (0, 3 s, 3); 25 `visible` off, timer 6 | – | each S of the switch and one other; the fall-throughs kept (§7) |
| C9 | `func_808010A0`; C4 | B | by text: `START` S 5; `RETRY`, `FIGHT` S 7; `DEFEATED` C27, S 24; `INTRO` `intro_ended`; `PHASE` C27; `REPLAY_DIED` choice > 0 restart, else leave | – | each text and one other |
| C10 | `func_808011A0`; C13 | – | the section's bone (ROM table) | – | sections 0..4 |
| C11 | `func_808011B4`; C3 | `section_angles` | sections phase..4: angle += dt × speed (ROM), normalised | – | phases 0..4 |
| C12 | `func_8080124C`; C3 | `section_angles` | sections phase..4 not within 5 of 0: approach 0 at the speed's magnitude, normalised | – | angle 4.9 / 5.1 |
| C13 | `func_80801320`; C4 (`POSE`) | – | the bone override list (`animation::posing::bone_overrides_of`, `func_8010262C`, 12); with one: each section's bone rotated by its angle; bone 0x52 scaled (1, 2, 1); each joint's bone offset by its `offset` | – | list none / some |
| C14 | `func_80801448`; C3 | `parts`, `part_timers` | the phase's parts `HIT` with their timer expired → `HITTABLE` | – | timer before / at expiry |
| C15 | `func_80801518`; C4 (`SHOT`) | B | `hit_part` in the phase's list → `HIT`, timer 2.5, track 14, total + 1, the hit point into `last_hit_point`, hits + 1; needed (ROM by phase, 100 in `EASY`) reached → C8 the next state (ROM) | – | part in / not in the list; hits needed − 1 / = |
| C16 | `func_80801640`; C2, C6, C8, C25 | `parts` | the byte at the section's block offset (ROM table) := shown | – | sections 0..4 |
| C17 | `chstatueboss_entrypoint_1` | – | – | – | the custom hit table (hit test C19) |
| C18 | `func_80801694`; C19 | – | the phase's `HITTABLE` parts as bits (part − 1), complemented | – | – |
| C19 | `func_80801724`; the framework's hit test | `hit_part` | the boss from the marker; the cached model and the model's hit volumes; none → 0; the mask := C18 (the argument's mask unused); `collision::hit_volumes::sphere_hits_model` (`func_800B1F8C`; the services method `CollisionWorld::sphere_hits_model`) (position, rotation, scale) → `hit_part`; returns it | – | model none / some; hit none / a part. O6 exception: the hook's signature (§5 of REVIEW_CRITERIA) |
| C20 | `func_80801804`; C3 | `joints`, `dart_position`, `dart_yaw` | the main player present: each joint's bounce (OUT 0.6 s to −2, BACK 1.2 s to 0, REST); with `may_shoot` and the player targetable (`func_8010D248`): the player's focus; each phase joint (ROM): its timer stepped; at rest and its bone found and its yaw within 25 of the yaw to the player → defer 0, the dart's point and yaw, OUT, timer 0.6 | – | present / not; 24.9 / 25.1 degrees |
| C21 | `func_80801A6C`; C3 | – | the stomp sound at the time → shake (20, 0.8), rumble (3, 0.25) | – | at / not at the time |
| C22 | `func_80801AC4`; C3 | loop byte | the loop sound on / off | – | [D] no result |
| C23 | `func_80801AF0`; C3 | – | the first footstep time passed (ROM list): pitch (± 0.05 random), volume, sound | – | time none / one |
| C24 | `func_80801C78`; C3 | – | one sound at the position | – | [D] no result |
| C25 | `func_80801CA0`; C4 (`EXPLODED`) | `parts`, the top piece | the exploder of the message (the services method `exploder_of_message`, as `BreakServices`): radius 40, speed 1200..1600, dust (1, 1.25); by S 8, 12, 16, 20, 24 the section hidden (C16) and offset 80; sound; 6 particles; the top piece's y −= scale × offset | – | each S and one other (offset 0) |
| C26 | `func_80801E24`; many | `shot_held` | T-G1 start (track his marker, no target) | – | held both ways |
| C27 | `func_80801E90`; many | `shot_held` | T-G1 release (`main_release_pod(false)`) | – | held both ways |
| C28 | `func_80801ECC`; C4 (`AFTER_LOOP` 0) | – | dart 0x448 at `dart_position` with `dart_yaw` (`spawn_at_point`; none → panic "targitzan: dart spawn failed", P1-11's guard, `statueboss.c`:1074), its yaw; its speed: ROM by phase, 10000 with `FAST_DARTS`; sound | – | **trap point** (the yaw to int) |
| C29 | `func_80801F74`; C4 (`AFTER_LOOP` 2) | `top_piece` | the yaw to the player; ten darts 50 out and 100 up, 36 degrees apart (each none → panic "targitzan: ring dart spawn failed", P1-11's guard, :1097), the last speed of the table; sound; the jiggy to his position; replay → S 25; else `door::messages::OPEN` to the door 0x450, delete; the top piece deleted, none | – | **trap points** (ten yaws to int); replay both ways |
| C30 | `func_808020EC`; C4 (`AFTER_LOOP` 3) | `top_piece` | the top piece 0x44F at him (`spawn_at_actor`; none → panic "targitzan: top piece spawn failed", P1-11's guard, :1121), his scale ([D] passed as int bits), `top_piece` | – | – |
| C31 | `func_80802144`; C4 (`AFTER_LOOP` 1) | – | 1, 2, 3, 4 minions by S (9 / 13 / 17 / 21) at the minion points with their yaw (each none → panic "targitzan: minion spawn failed", P1-11's guard, :1148); appear effect (0x2A, 0.6); `run_first_update`; `ai::walker::lift_sight_limit::<W, Walker>` (5b-1 U1, PC_5b-1 §8; `S` = 5b-1's `ai::walker::Walker`: kind 0x112 is the warrior of `ch/warriorbaddy.c`, `actors::enemies::warrior` by D-W5-58, 5b-1 `walkers.md` §3; D7; reached through `TargitzanWorld: TargitzanServices + WalkerWorld`); `set_in_snapshot(false)` (behaviour bit 17, §0.2) | – | **trap points** (yaws to int); S 9, 13, 17, 21, other |
| C32 | `func_80802268`; C4 (`AFTER_LOOP` 4) | – | four guards 0x1C8 at the guard points with their yaw (`spawn_at`); variant 0x33; not `skip_appear` → appear effect now (0x20, 1.0) | – | **trap points** (yaws); skip both ways |
| C33 | `func_8080232C`; C3 | – | for bones 0x1E and 0x10 when found: the point pushed 80 outwards, at his y; `keep_out_of_cylinder` (300, −50, 250, 2) | – | bones found / not |

Exceptions: O6 at C19 (the hit-test hook keeps the C's out-parameter:
the hook type of 4a's `custom_hits`, an original entry signature). No
O7 exception. O5: none.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| data block 0 (0x1D4) | game state | `Targitzan` (T-T4) |
| local | – | not used |
| `timer` +0x58 | game state | 5-0's field (S 25) |
| the descriptor, the custom hit table, part / joint / section tables, spin speeds, hits, dart speeds, resume and next states, footstep times, sounds, particle scripts | initialised data | the descriptor, `custom_hits`; `TargitzanData` (T-T6) |

Offsets checked: parts +0x00..+0x17, part timers +0x18..+0x6F, angles
+0x70..+0x83, shorts +0x84..+0x8B, top piece +0x8C, dart point +0x90,
yaw +0x9C, joints +0xA0..+0xE7, hit point +0xE8, player point +0xF4,
minion points +0x10C..+0x16B, guard points +0x16C..+0x1CB, bytes
+0x1CC..+0x1D0.

## 4. Types

Declarations: `workers/p5/g5b8/src/targitzan/mod.rs` (compiled).

- **T-T1 `states`** (names p).
- **T-T2 `PartState(u8)`** `HIDDEN`, `HITTABLE`, `HIT` (O2; the
  section bytes in the same array hold 0 / 1).
- **T-T3 `JointState(i32)`** `REST`, `OUT`, `BACK` (O2), `Joint`.
- **T-T4 `Targitzan`** (`KindState`, `ShotHolder`); `phase`,
  `hit_part`, hit counters `i16` (the C's; `phase` indexes 0..3 and the
  angles 0..4), `top_piece: Option<MarkerId>`.
- **T-T5 `TargitzanContent`**, **T-T6 `TargitzanData`**.
- **T-T7 `custom_hits`** (main's `kit::custom_hits`: `use_custom_hits(world, actor, CustomHitsRef)`; the table is a `CustomHitsRef` place, `bt_game_content::handlers::TARGITZAN`, number 4 (D-W5-77; M5, added by this unit), which `bt_game`'s registry resolves to a `CustomHits` with the hook `hit_test: HitTestHook<W>` = `fn(&mut W, MarkerId, &Vec3, f32, &mut Vec3, u32) -> i32`).
- Constants (p): `ids`, `flags` (`RETRY` 0x88, `DEFEATED` re-exporting
  the global `GameFlag::TARGITZAN_BEATEN` 0x36F, which this unit adds
  beside `GameFlag`; `targitzan_temple::statue_doors` switches from its
  private constant to it in the same commit (D-W5-77)), `EASY` 0x681, `FAST_DARTS`
  0x682; 0x6AD is main's `ui::intro_text::SHOWING_FLAG`, set while a
  title card shows: the plan's `INTRO_HEARD` meant that, plan check
  5b-8), `texts`; the
  exploding models 0x7C8..0x7CC, HUD 0xF3, speaker 0xB2, replay entry
  0x23, track 14.

## 5. Functions (ids F…)

`<W>` is `TargitzanWorld` (`TargitzanServices + WalkerWorld`, `mr_patch.md` §0.1). Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chstatueboss_entrypoint_0` | `targitzan_info`, `_entry` | ported | C1 |
| F2 | `func_8080000C` | `first_update` | ported | C2 |
| F3 | `func_80800298` | `update` + `update_intro_states`, `update_fight_states`, `update_end_states` | split (246 lines) | C3 |
| F4 | `func_80800934` | `on_message` | ported | C4 |
| F5 | `func_80800B74` | `draw` | ported | C5 |
| F6 | `func_80800BE0` | `reset` | ported | C6 |
| F7 | `func_80800D30` | `arm_phase_parts` | ported | C7 |
| F8 | `func_80800DA8` | `set_state` + `enter_phase_state` | split (84) | C8 |
| F9 | `func_808010A0` | `on_dialog_ended(world, actor, text)` (+ choice) | ported | C9 |
| F10 | `func_808011A0` | `section_bone(world, section) -> i32` | ported | C10 |
| F11 | `func_808011B4` | `spin` | ported | C11 |
| F12 | `func_8080124C` | `unwind` | ported | C12 |
| F13 | `func_80801320` | `pose_bones` | ported | C13 |
| F14 | `func_80801448` | `update_part_timers` | ported | C14 |
| F15 | `func_80801518` | `on_shot(world, actor, attacker)` | ported | C15 |
| F16 | `func_80801640` | `set_section_visible(world, actor, section, bool)` | ported | C16 |
| F17 | `chstatueboss_entrypoint_1` | `custom_hits` | ported | C17 |
| F18 | `func_80801694` | `unhittable_mask -> u32` | ported | C18 |
| F19 | `func_80801724` | `hit_test` (the hook's signature) | ported (O6 exception) | C19 |
| F20 | `func_80801804` | `update_joints(world, actor, may_shoot)` | ported | C20 |
| F21 | `func_80801A6C` | `stomp(world, actor, time)` | ported | C21 |
| F22 | `func_80801AC4` | `update_loop_sound(world, actor, on)` | ported | C22 |
| F23 | `func_80801AF0` | `footsteps` | ported | C23 |
| F24 | `func_80801C78` | `rumble_sound` | ported | C24 |
| F25 | `func_80801CA0` | `on_exploded(world, actor, exploder)` | ported | C25 |
| F26 | `func_80801E24` | `mr_patch::boss_shot::start` | merged (T-G1) | C26 |
| F27 | `func_80801E90` | `mr_patch::boss_shot::release` | merged (T-G1) | C27 |
| F28 | `func_80801ECC` | `shoot_dart` | ported | C28 |
| F29 | `func_80801F74` | `collapse` | ported | C29 |
| F30 | `func_808020EC` | `spawn_top_piece` | ported | C30 |
| F31 | `func_80802144` | `spawn_minions` | ported | C31 |
| F32 | `func_80802268` | `spawn_guards` | ported | C32 |
| F33 | `func_8080232C` | `deflect` | ported | C33 |

33 originals: 29 ported, 2 split, 2 merged.

## 6. The cut

### 6.1 The descriptor

| update | alt. | draw | remove | handlers | first update | spawn | message | blocks |
|---|---|---|---|---|---|---|---|---|
| F3 | `follow_path` (hook) | F5 | `None` | `Some(HandlersRef::DAMAGEABLE)` | F2 | std | F4 | block 0 `Targitzan` |

### 6.2 The update (F3) and the set-state (F8)

`update`: the per-frame part of C3, then by S: `update_intro_states`
(S 1: while no title card shows (`SHOWING_FLAG` clear) the intro line once; `intro_ended` and
`noticed` → unlock, S 2; S 3: at 0.1 C24, C21 (0.35), stopped → say
`START`, S 4; S 4, 6, 23: C23; S 5: two sounds by time → shake (10,
0.8), rumble; the loop's window 0.6..0.99; stopped → say `FIGHT`,
S 6), `update_fight_states` (S 7: for bones 0x2D, 0x2C the point
pushed 120 outwards and `keep_out_of_sphere` (`_sudeflect_entrypoint_0`; the plan's `deflect_cylinder` was the wrong name) (0, 250, 2); spin, may
shoot; 11, 15, 19: spin, may shoot; 8, 12, 16, 20: C21 (0.65, 0.7,
0.7, 0.85), stopped → the next; 9, 13, 17: C23, unwind, no minion
(`first_of_id` 0x112) → C24, the next spin state; 21: C33, C23,
unwind, no minion → S 23; 10, 14, 18, 22: unwind), `update_end_states`
(24: C33; the HUD timer expired → shake (30, 0.8), rumble, the
deferred bouncing spawn (G2, 5 with his position and yaw as words),
model 0x7CC, defer 2, flag `DEFEATED`, theme 0; 25: timer → leave
replay; 26: C23). Each `match` ends with `_ => {}`.

`set_state`: C8's entries for S 2..9 and 23..25 in `set_state`, the
phase states 11..22 in `enter_phase_state`; the C's two fall-throughs
(9 into 13's, 7 into 11's) are calls of the shared tail.

### 6.3 The message hook (F4)

| Message | Helper | Reply |
|---|---|---|
| `DIALOG_ENDED` | C9 (text and choice from the argument's halves) | 1 |
| `SHOT` | C15 (the hit point from the argument's marker) | 1 |
| `SHOT_END` | inline: 0x10 → S 3 | 4; others 3 |
| `AFTER_LOOP` | by the argument: 0 C28, 1 C31, 2 C29, 3 C30, 4 C32 | 1 |
| `EXPLODED` | C25 | 1 |
| `PLAYER_NOTICE` | inline: `noticed`, lock 2 | 1 |
| `PLAYER_DIED` | inline: replay → say `REPLAY_DIED` | 1; 0 outside the replay |
| `PARTY_DEFEATED` | inline: theme 0, S from the resume table by phase | 1 |
| `POSE` | C13 | 1 |
| `ACTIVATED` | inline: `use_custom_hits` with C17's table (`handlers::TARGITZAN`, M5) | 1 |

## 7. Idioms

- The section bytes share `parts` with the part states; C16 writes the
  byte at the ROM table's offset (an index into `parts`, checked < 0x18
  by the table's values at port time; R-1.10 keeps the values out of
  the plan).
- C2 enters the pod camera directly (not through T-G1 start) and sets
  `shot_held`; kept so (the held test is not made there).
- C8's fall-throughs become shared tails (`enter_phase_state`'s arms
  call the common steps in the C's order).
- S 24 waits on the HUD timer's expiry (`timers::timer_expired`, `func_800CEAD0`, polled; no `TimerExpiry` place is needed).
- C29 deletes the actor (not in the replay) before it clears
  `top_piece`: the deletion is deferred (stage F), the block stays
  valid for the rest of the call.
- C30 [D]: the scale is passed as a float's bits in an int argument.

## 8. Names

- N1 **section**: one of five stacked parts (0 bottom .. 4 top piece's
  base); **phase** n removes section n − 1.
- N2 **part**: a hit volume of the model (1..21); hittable in its
  phase, out for 2.5 s after a hit.
- N3 **joint**: one of six dart muzzles; bounces when it shoots.
- N4 **top piece**: the 0x44F actor that sinks as sections go.

## 9. For the specification and the adapter

- Stub results: the parade, `DEFEATED`, `RETRY`, `EASY`, `FAST_DARTS`,
  `SHOWING_FLAG`, the replay both ways; `collected_state` 0 / 1; bones
  found / not; `first_of_id(0x112)` none / some; the HUD timer expired
  / not; the hit volumes' answer (none, a part in / not in the phase).
- Bands: hits needed − 1 / =, the joint's 25 degrees, the unwind's 5,
  animation times 0.1, 0.35, 0.6..0.99, 0.65, 0.7, 0.85.
- DEVIATIONS rows (P1-11): C28 "targitzan: dart spawn failed"
  (`statueboss.c`:1074), C29 "targitzan: ring dart spawn failed"
  (:1097), C30 "targitzan: top piece spawn failed" (:1121), C31
  "targitzan: minion spawn failed" (:1148): the C writes through each
  spawn's result unchecked; guards never hit. C2 "targitzan: guard
  point past four records" (the C writes every match of the search
  into four records; D-W5-79, the porter checks the map in
  P1-11_CHECKS form); a guard never hit.

## 10. Considered and rejected

- **A `bool` for the joint**: rejected; three steps (`JointState`).
- **Two arrays for part states and section bytes**: rejected; the
  table's offsets index one array (the C's), O1.

## 11. Open questions

- **Q-5b8-11 (this unit, against 5b-1 and the owner of kind 0x112).**
  The minions take 5b-1's `walker::lift_sight_limit::<W, S>`, whose `S`
  is the minion kind's block type; kind 0x112 is not in this group.
  Options: (a) the owner of 0x112 names its block type and the port
  uses it; (b) a call through the registry by actor id. Recommendation:
  (a); planned as (a) with the type left to that owner.
  **Answered (2026-12-12, P4-04):** the coordinator names the owner of
  kind 0x112's block type; the owner's name wins at port time (the
  porter renames); planned as (a).
  **Answered (2026-12-13, D7):** kind 0x112 is 5b-1's warrior
  (`ch/warriorbaddy.c`); its block type is `ai::walker::Walker` (T21,
  `walkers.md` §3); C31 calls `lift_sight_limit::<W, Walker>`.
- **Q-5b8-12 (this unit; recorded for the reviewer).** Faithful quirks
  kept as the C: C19 replaces the hook's mask argument with its own
  (C18); C20 steps each phase joint's timer in the facing test also
  while it bounces (a second step besides the bounce's); C25's offset
  is 0 outside the five states. No question to an owner.
  **Settled (2026-12-12, P3-13):** no decision asked; the faithful
  quirks stay recorded for the reviewer.
- **PC-5b8-3 (plan check 5b-8; T-T7). The `CustomHitsRef` place of
  Targitzan's custom-hit table.** Main has `MODEL` (1); D-W5-62 gave 2
  and 3 to the anemone and the octopus. Recommendation: allocate 4
  `TARGITZAN` in `bt_game_content::handlers`.
  **Answered (provisional, D-W5-77, 2026-12-22):** `CustomHitsRef` 4
  `TARGITZAN` (in BRIEF_RULES' list); this unit adds the constant and
  the registry entry (M5).
- **PC-5b8-4 (plan check 5b-8; §4). The flag 0x36F.** He sets it when
  beaten; main's `targitzan_temple::statue_doors` reads it through a
  private `TARGITZAN_BEATEN`. Recommendation: one constant beside
  `GameFlag`, as P2-27's 0x9C.
  **Answered (provisional, D-W5-77, 2026-12-22):** one
  `GameFlag::TARGITZAN_BEATEN` beside `GameFlag`, added by this unit;
  `targitzan::flags::DEFEATED` re-exports it and `statue_doors`
  switches to it in the same commit (a local hunk).

## 12. Checks

- [x] The C of every function read in full; all 33 in §5 once.
- [x] Contract complete; stops and wraps "none" unless said.
- [x] Bands in §9; trap points marked (C28, C29, C31, C32).
- [x] Closed sets: `PartState`, `JointState`, states.
- [x] O6: C19 (hook signature).
- [x] Long functions split (F3, F8).
- [x] No values of initialised data; no quoted C.
- [x] `cargo check` passes.
- [ ] Not checked: the assembly of C5, C22, C24, C30 ([D]).
      `_capod_14`'s argument is settled by main (`keep_view: false`,
      `mr_patch.md` §0.5's plan check note).
