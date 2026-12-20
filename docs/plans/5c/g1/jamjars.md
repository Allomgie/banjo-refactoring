# Plan: `actors::npc::jamjars` and `jamjars::dummy` (from `overlays/su/mole.c`, `overlays/ch/jamjarsdummy.c`; decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Presentation +0x78 bits 23..20 are the live accessor `PresentationFlags::kind_index` / `set_kind_index` (PS-1); read `kind_presentation_field` as that accessor (Q-61-10, Q-62-6).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **PROGRESS NOTE of group 5c-1 (keep current; a resumed run starts here)**
>
> - **Cut into 8 units** (196 functions, 5,586 lines by `groups.py`):
>
>   | Unit | Plan | Modules | TUs | Functions | Lines of C |
>   |---|---|---|---:|---:|---:|
>   | U1 | `jamjars.md` | `actors::npc::jamjars`, `jamjars::dummy` | `su/mole.c`, `ch/jamjarsdummy.c` | 34 | 1,066 |
>   | U2 | `mole.md` | `actors::npc::mole::{hill, body}` | `ch/mole/hill.c`, `ch/mole/y.c` | 22 | 721 |
>   | U3 | `mole_spots.md` | `actors::npc::mole::spots` (5-0 N-7; the mapping's `move_tables`), `mole::intro_trigger` | the nine `ch/mole/_*.c` | 41 | 670 |
>   | U4 | `mole_training.md` | `actors::npc::mole::training` | `ch/mole/_training.c` | 15 | 409 |
>   | U5 | `mumbo.md` | `actors::npc::mumbo` | `ch/newmumbo.c` | 18 | 880 |
>   | U6 | `humba_wumba.md` | `actors::npc::humba_wumba` | `ch/humba.c` | 37 | 1,168 |
>   | U7 | `honey_b.md` | `actors::npc::honey_b` | `ch/honeyb.c` (22 of 23) | 22 | 549 |
>   | U8 | `dingpot.md` | `actors::npc::dingpot` | `ch/dingpot.c` | 7 | 217 |
>
> - **Read in full (C):** all 16 TUs (the six spots `_factory`, `_hailfire`,
>   `_lagoon`, `_mine`, `_prehist`, `_witchy` by a normalised diff against
>   `_cuckoo`: the same statements up to the data symbols). Docs: stage F
>   record, 5-0, 4a §4, §5, §8, §15, §16, the planner brief, the common
>   brief, ARCHITECTURE §4.3, §4.12 to §4.14 and the decision log,
>   PORTING_GUIDE §3, §6 to §8, VERIFICATION §3 and §4, REVIEW_CRITERIA §4
>   and §5, 5c-5's `jolly_roger.md` (§0 and the report), 5c-6's
>   `minigame.md` (§5) and `sub_game.md` (§4, §5); the callee rows of 4a g1
>   to g3, 4b g4, 4c, 4d L1, L3 (`callees.txt` of the scratch crate).
> - **Done:** U1 (this file), U2 (`mole.md`), U3 (`mole_spots.md`), U4 (`mole_training.md`), U5 (`mumbo.md`), U6 (`humba_wumba.md`), U7 (`honey_b.md`), U8 (`dingpot.md`)
>   and the group report (end of this file). **Next:** nothing; the
>   group is complete.
> - Scratch crate `workers/p5/g5c1`: 5c-5's stand-ins copied; the group's
>   own in `mentor_standin.rs`; one module per unit under `src/npc/`.
> - **Answers applied (2026-12-12):** all 23 ids of the group (Q-5c1-1 to
>   Q-5c1-23; `QUESTIONS_W5.md` P1-02, P1-03, P1-04, P1-06, P1-13, P1-17,
>   P1-20, P1-22, P1-23, P2-04, P2-07, P2-09, P2-17, P2-25, P2-26, P3-01),
>   each with its `Answered`/`Settled` line in the unit's §11 and the body
>   changed where the porter works; the scratch crate follows. Open: none
>   of the group's; the wave-4 and stage F sides (4a's flag table,
>   `ReplyRef::MoveTable`, the vertex list's `set_dirty`, 4b's
>   `request_health_display`, `progress::FLAG_0`) and 5a-5's
>   `release_to_host` are the owners' changes (`APPLY_C.md` §4).

## 0. The group (5c-1, mentors)

### 0.1 Conventions

5c-5's §0.2 (`5c-5/jolly_roger.md`) applies to every unit as written: K2
modules with `<kind>_entry()` and `<kind>_info()`; hooks generic over a
bundle `<Kind>World` with a blanket impl (K3, K4); K5's read-call-write;
the state number as `AnimationIndex` constants with a do-nothing last arm
(Q-5-9 (a)); local blocks as `KindState` structs (R-local); ROM tables as
`<Module>Data` in `Content::npc` (K6); code literals (dialogs, flags,
items, actor ids) as named constants of the module. Additions of this
group:

- **Floats that hold small whole numbers.** Jamjars keeps the lesson's
  move index in `target_yaw` (+0x54) and his talk step in `timer` (+0x58)
  as float *numbers* (converted, not bit-cast; T26 does not apply). Every
  read converts with `truncate_to_i32` where the C converts (a stop point,
  O9); every write stores the converted float.
- **Hill and spot** cross-link through `partner` (+0x3C, Q-5-5) and the
  hill's data block 0 (U2).

### 0.2 Flag views and fields the group touches (R-bit, L1)

Every neutral accessor below is one entry of 4a's flag table, named by
its position (stage F's words), one per storage field or bit range; each
kind wraps a private view named by its use (P1-17, D1, P3-19; wave-4
change: part A's P1-17 work item). The names by position are the scratch
crate's; 4a's plan check may give a meaning-name, which then wins.

| Where | Bits | Neutral accessor | Views (private, per kind) |
|---|---|---|---|
| lifecycle +0x64 | 20 | `kind_latch` (P3-19) | jamjars "hill asked for"; hill "forced walk started"; body "upper parts shown" |
| | 19 | `kind_latch_2` (P1-17) | hill "ready" (read by jamjars); body "lower parts shown"; mumbo "swap locked" |
| | 17 | `lifecycle_bit_17` (P1-17, Q-5c1-3) | body `muted` (cleared on a message) |
| | 16 | `visible` (4a g3) | body (state 5) |
| ids +0x6C | 8..0 | `kind_value` (5c-5 D2) | jamjars "pending state"; dummy "model variant"; humba "wigwam"; honey b companion "needed upgrades" |
| territory +0x70 | 15..10 | state number | every kind |
| | 22 | `territory_bit_22` (P1-17, Q-5c1-3) | mumbo (byte +0x72 bit 6) |
| behaviour +0x74 | 30 | `kind_behaviour_bit` (5c-5 D3; P1-17's bit-30 accessor) | hill "texture direction"; mumbo, humba "talking" |
| | 29 | `kind_behaviour_bit_29` (P1-17) | jamjars/hill "ability known"; humba "on the Isle" |
| | 15..7 | `placement_value` (4a g2) | the spots' move index; humba's private view `shot_phase` (P1-20, Q-5c1-4) |
| | 3..0 | `behaviour_bits_3_0` (P1-17, Q-5c1-3) | mumbo's `draw_mode` |
| presentation +0x78 | 23..20 | `kind_presentation_field` (5c-5 D3) | jamjars "player hold"; hill "mode"; body "mode"; dummy "fade phase" |
| | 13..11 | `presentation_bits_13_11` (P1-17, Q-5c1-2) | jamjars shot phase |
| | 8 | `presentation_bit_8` (P1-17, Q-5c1-2) | jamjars "activity radius cleared" |
| | 13..12 | `presentation_bits_13_12` (P1-17, Q-5c1-2) | mumbo `glow_command` |
| | 11..9 | `presentation_bits_11_9` (P1-17, Q-5c1-2) | mumbo `glow_level` |
| activity +0x7C | 12 | `frame_flag` (F) | dummy (variant 2) |
| | 14 | `activity_bit_14` (P1-17, Q-5c1-3; byte +0x7E bit 6, the bit 5d-4 asks for too) | training intro |
| +0x3C | – | `partner` (Q-5-5) | spot ↔ hill ↔ body; mumbo's carried actor |
| +0x54 | – | `target_yaw` | jamjars move index (number); training category |
| +0x58 | – | `timer` (T25) | jamjars talk step (number); dummy phase length |

### 0.3 Messages (P2-18; 5c-5's §0.4 for the shared ones)

Shared with 5c-5 as named there: 0x0B `SHOT_END`, 0x1F `PRE_DRAW`, 0x29
`RESOURCES_ACQUIRED`, 0x2A `RESOURCES_RELEASED`, 0x2E `DIALOG_ENDED`, 0x2F
`DIALOG_STEP`, 0x30 `DIALOG_CHOICE`, 0x32 `PLAYER_NOTICE`, 0x3D
`AFTER_LOOP`, 0x49 `MAP_LOADED` (4a g2 N47, the sender's name; Humba's
set-up runs on it; P1-02, Q-5c1-18), 0x52 `DIALOG_CAMERA`, 0x57
`DIALOG_SHOT` (global, P1-03), 0x95 `ACTIVATED`. The argument's
halves of 0x2E/0x2F are read as `i16` (dialog high? see 5c-5: the kinds
read both halves). The group's own (P1-01, P1-03, **Q-5c1-5**): 0x21 and
0x23 are **module constants** of their sending modules (P1-01 rule 2;
the number has other meanings elsewhere), 0xA1 and 0xAC keep their
global names:

| Id | Name | Sender → receiver | Reply |
|---|---|---|---|
| 0x21 | `jamjars::messages::MOVE_TABLE` | jamjars to its own marker; the spot's hook answers | the spot's table in the pointer register (`ReplyRef::MoveTable`, P1-22, **Q-5c1-6**) |
| 0x23 | `honey_b::messages::UPGRADES_BOUGHT` | honey b to every honey-b companion (actor 0x4B8) | none |
| 0xA1 | `Message::WIGWAM_ENTERED` | the wigwam prop's code to humba (U6) | 1 |
| 0xAC | `Message::DIALOG_CAMERA_NODE` | 4d L1's pod (dialog camera event, P3-20's `ReplyRef::DialogCamera`) | the pod dialog's step, or 3 |

### 0.4 The dialog shot (5c-5's `npc::dialog_shot`, Q-5c5-1)

| Copy | phase kept in | end (F-S1) | frame | node shot | answer 0x57 |
|---|---|---|---|---|---|
| jamjars | presentation 13..11 | `80800408` = F-S1 (merged) | `808002E0`: differs (pod dialog participants, preset framing) | `8080037C`: differs (no track, fixed enter flags) | – |
| mumbo | data block 0 byte | `8080009C` = F-S1 (merged) | `80800000`: differs (`aim_at` the marker) | – | own (no phase test) |
| humba | variant field | `808001E4`: F-S1 behind a flag (differs) | `80800028`: differs (aim, side 0; phase 3) | `8080015C`, fixed `808000D4` | = F-S5 (merged) |

Only the copies that are the same statements merge (PORTING_GUIDE §6.7);
the others are each kind's own function over `ShotPhase`. **Q-5c1-1**
(P1-04): humba's fixed shot **writes** phase 3 (`HELD`); 5c-5's merges
stand for its own kinds (none of them writes 3), and 5c-5's note is
corrected to say so (`5c-5/jolly_roger.md` §0.5).

### 0.5 Demand of the group (R-up)

| Item | Original | Owner | Planned as |
|---|---|---|---|
| D1 | `ReplyRef::MoveTable(MoveTableRef)` | stage F (F3) | the typed variant (P1-22, **Q-5c1-6**; stage F change: part A's work item) |
| D2 | presentation bits 13..11, 8, 13..12, 11..9 | 4a's flag table (P1-17) | one neutral accessor per range, named by position (§0.2), **Q-5c1-2** |
| D3 | behaviour bit 29 | 4a's flag table (P1-17) | `kind_behaviour_bit_29()` / `set_…` |
| D4 | `func_800907C0` (4c `func_800F8418`) | 4c | **withdrawn** (found in U5): 4c-1's `api_main_player.md` names it `main_player_move_to(point)`; the plan uses that name |
| D5 | `_ncpoddialog_entrypoint_8` on the event's camera | 4d L1 | `PodWorld::set_pod_dialog_node(camera, node) -> i32` (the block's `set_node`, reached by the camera) |
| D6 | `func_800C78CC` (`bt_audio::music::zone::suspend_or_resume_zone_music`) | 4a (`MusicWorld`) | `MusicWorld::suspend_zone_music(suspend: bool)` |
| D7 | 4c's drone walk (`func_8008F8B0`, `F8D8`, `F904`, `F938`, `F964`, `F990`, `F9F8`) | 4c | 4c-1's names (`main_player_reset_drone_walk`, …, `main_player_walk_to`) as listed in `api_main_player.md` |
| D8 | `CollectiblesWorld` (`D035C`, `D175C`, `D1824`, `D1A04`, `D1A6C`) | 5a-5 | as 5a-5 names them (5c-5 D7); `D1A6C` (item capacity) is **new**: `item_capacity(item)` |
| D9 | `ProgressWorld::ability_used`, `learn_ability_announced` | 4b g4 | as 4b names them |
| D10 | the paid Glowbo released to its host (target, `released`, `ends_at_host`; Mumbo U5, Humba U6) | 5a-5 | `glowbo::release_to_host(world, glowbo, point)` (P2-17, **Q-5c1-16**; 5a-5 adds it) |
| D11 | the vertex copy's dirty bit (Humba's pre-draw, U6) | 4a g1 / `bt_render` | `set_dirty(true)` on the vertex list reached through `vertices_with` (P2-25, **Q-5c1-19**; wave-4 change: part A's work item) |
| D12 | `func_800A1658` (the health display request, Honey B U7) | 4b (`subsystems::ui`) | `request_health_display(transformation)` into 4b's block as (P) (P2-26, **Q-5c1-22**; wave-4 change: part A's work item) |
| D13 | progress flag 0 (Mumbo U5, Honey B U7, Jolly 5c-5) | 4b g4 (`subsystems::progress`) | one neutral constant `progress::FLAG_0` whose doc lists every reader; each kind's local alias by its use (`NO_PAID_FLAG`, `GREETED`) (P1-06; wave-4 change: part A's work item) |

### 0.6 The group's questions

Q-5c1-1 to Q-5c1-9 are in §11 of this plan; the units continue the
numbers: U2 Q-5c1-10, Q-5c1-11; U3 Q-5c1-12, Q-5c1-13; U4 Q-5c1-14,
Q-5c1-15; U5 Q-5c1-16, Q-5c1-17; U6 Q-5c1-18 to Q-5c1-20; U7 Q-5c1-21,
Q-5c1-22; U8 Q-5c1-23.

## 1. Summary

`su/mole.c` is Jamjars' lesson at a spot: notice the player, ask the
hill to raise the mole, check the form and the notes, teach the move
(learn the ability), run the tutorial and the practice, refill health,
send the mole down again. It is a library (5-0 R-lib): the nine spot
kinds (U3) call three entry points with their move table; the other 25
functions are its parts. `ch/jamjarsdummy.c` is the demonstration model
the lesson spawns: it fades in, waits for the lesson's cue flag or its
time, and fades out.

Shape: free functions over `ActorIndex` and `MoveTableRef` (O14); the
lesson's state number with named constants; the state setter keeps the
original's loop of exit, store, entry with redirects (C3); the player
hold is a transition table over a closed set (C20).

## 2. Contract (ids C-J…)

Unless a row says so: no wrap, no random draw. "idx" is the conversion of
`target_yaw` (`truncate_to_i32`, a stop point: NaN, infinities and values
outside the `i32` range; a value outside the table panics where the
original reads past its table [A: placements give 0 to the table's
length − 1]).

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw / domain | Adapter |
|---|---|---|---|---|---|---|
| C-J1 | `func_80800000` (C-J4 states, C-J8 0x30, C-J16) | r idx, the row's price | – | idx | returns the price as `s32` | the table by spot |
| C-J2 | `ep0` (the spots' first updates, the training) | w local point; r/w partner, lifecycle 20 | `first_prop_with_id_near(0x387, position)`; none: point := position moved 200 along yaw − 90 (`add_assign_xz_direction`); else the prop's position (`gspropctrl` 11); partner none and latch clear: `DeferredCalls::push(spawn_hill, [marker, with_model])`, latch := 1; `clear_activity_radius(actor, true)` (`_subaddieDll_entrypoint_4`, P2-25's name) | none | `with_model` 0 or 1 | the deferred words |
| C-J3 | `ep1` (C-J4 state 1) | w state, ids 8..0 := 0 | form test (5 forms); price ≠ 0 and `player_within(position, 0x177)` and (no ability or not learned): `show_counter(notes, count)`, `show_counter(price, price)`; `talk_button(position, 0xFA, 0)` | none | answers 0/1 → `bool`; `next_state` −1 or a state (O4) | – |
| C-J4 | `ep4` (the spots' updates) | r partner, idx, row; w presentation 8, behaviour 29 (own and hill's), state via C-J6 | once: `clear_activity_radius(actor, false)` (P2-25); ability sync (0x18 counts as known); by state (22 arms, below) | idx (after the bit-8 store and the kit call) | states 1..22; others nothing | hill by marker |
| C-J5 | `ep5` (C-J4) | w state | `main_player_has_transformation_in(mask)` unless mask is all ones | none | `ok_state` −1: answers whether allowed; else stores ok or denied, answers 0 | – |
| C-J6 | `ep2` (everywhere) | w state; r/w timer, local tick, flag 0x9F1, target_yaw | exit action of the old state; store; entry of the new; redirects loop (17 ↔ 20 → 9/18) | timer conversion in entry 7, **after** the state store | states 1..22 | – |
| C-J7 | `ep3` (the spots' message hooks) | as the events | 0x95 in a cutscene → state 12; 0x21 → reply pointer := table; 0x3D 4..6 → spawn 0xB7 at the point with yaw (converted) and variant event − 4, node shot; 0..3 → node shot, `appear_effect_now(bounce(…))`; 0x2E → C-J16 (0xD6C: answer 1 → 7, else 6); 0x2F by answer: hill modes 5/6 when teaching, intro text, deferred messages from the table; 0xAC → title node or 3; 0x0B by shot → frame, replies 4 (7/13/15/33: refill or lesson); 0x30 → price | idx (0x2F 4/5, 0xAC, 0x0B, 0x30); the yaw conversion (0x3D 4..6) | event 0x3D argument 0..6; 0x0B shots | the reply pointer |
| C-J8 | `func_808001E0` (C-J9) | r position, rotation, scale | point 150 along yaw + 15; `set_shot_scaled(row by preset)` (preset 0..3, others none); participant 0 position, rotation; side 1; `place_dialog_camera_at_player`; participant 1 position := the point | none | preset 0..3 | framing rows |
| C-J9 | `func_808002E0` | r/w presentation 13..11 | phase 0: `enter_pod(marker, 4, 0x800)`; 0,1: kind DIALOG, phase := 2; 0..2: C-J8, `set_dialog_shot` | none | phase 3..7 nothing | – |
| C-J10 | `func_8080037C` | r/w phase | 0: enter as C-J9; 0, 2: phase := 1; 0..2: `main_start_node_camera(None, node, flags)` | none | – | – |
| C-J11 | `func_80800408` | r/w phase | = F-S1 | none | – | – |
| C-J12 | `ep6` (none in the group) | w state | `player_sense_position` (unused), `talk_once_per_visit(actor, range, 0)` | the range's conversion (`(s32) arg2`) before any store | `next_state` −1 or a state | – |
| C-J13 | `ep7`, `ep9`, `ep11`, `ep13` | – | hill mode 1, 3, 4, 2 (`hill::set_mode`) | none | – | – |
| C-J14 | `ep8`, `ep10` (identical) | w state | `current_dialog() == -1`, hill flag 19, hill partner | none | as C-J5 | – |
| C-J15 | `ep12`, `ep14` (identical) | r hill state | – | none | answers 0/1 | – |
| C-J16 | `ep15` (C-J4 state 2) | – | a random text (three draws at most: one, then one more by form), C-J18 | none | **random**: `random_int_in` in the original's order | – |
| C-J17 | `ep16` (C-J7 0x2E) | r reply pointer, idx; w timer := 0, state | `send_to_marker(own, MOVE_TABLE)`, by state; 7: `start_track_if_free(0x10)`, `learn_ability_announced`, the first end message whose dialog matches → `defer_message`, state 22, else 17 | idx | table rows 8 (C-J7's second table) | – |
| C-J18 | `ep17` (states 4, 5, 6, 7, 9, 10, 15, 16, 17, 19; C-J16) | r/w timer (talk step) | find the body (C-J23); step 0: `start_dialog_without_choice` (camera target the body, or none with options by flag 0x578), step := 1; 1: current dialog is this one → 2; 2: no dialog → step 0, state | timer conversion, before any store (after C-J23's call) | step 0..2, others nothing | – |
| C-J19 | `ep18` (state 8) | r ids 8..0 | pending 2 or 4: player position − own; length ≠ 0: ratio; < 1: scale, add, `main_player_move_to` | the division (length ≠ 0 tested) | max 250 | – |
| C-J20 | `ep19` | r/w presentation 23..20 | the transition table (§7) | none | modes 0..4; 3 → 1 pops and pushes without storing [G] | – |
| C-J21 | `ep20` (state 8) | w state | `ability_used(ability)` | none | – | – |
| C-J22 | `func_80802178` | – | `nearest_to_point(position, 0x18F)` | none | – | – |
| C-J23 | `ep21` (deferred, C-J2) | spot partner; hill block 0 | `spawn_at_actor(0x247, spot)`; spot.partner := hill; `hill::set_spot`; `copy_lighting_options(hill, spot)`; with model: `set_model(hill, 0x629, …)` | the spawn's conversions (4a C5) | the words: marker, flag | the marker |
| C-J24 | dummy `func_80800000` (set phase) | w presentation 23..20, timer, local elapsed | phase 0: timer 2, alpha 255; 1: timer 5 (the same for the three variants); 2: timer 2, elapsed := 0 | none | phases 0..2 | – |
| C-J25 | dummy update | r/w elapsed, alpha | elapsed += frame time; variant 2: sparkle trail; phase 0/2: alpha by `remap_clamped`, converted, `set_alpha_clamped`; 0: ≥255 → 1; 1: flag 0x9F1 replaced by 0 was set → delete; timer < elapsed → 2; 2: ≤ 0 → delete | the alpha's conversion (timer 0: the remap divides by 0) | – | – |
| C-J26 | dummy on-remove (empty), first update, draw, getter | – | first update: `set_model(row.model, …)`, `play_animation(row.state)`, C-J24(0); draw: variant 2 sets `frame_flag`, else `set_standard_draw` | none | variant 0..2 | – |

**C-J4 by state** (the lesson's flow; each arm one call or one state
change): 1 C-J3 → form (C-J5) → first meeting / not learned (price vs
notes) / already learned / wrong form (pending 2 or 10); 2 C-J16; 4, 5, 6,
7, 9, 10, 15, 16, 17, 19 talk (C-J18) with their dialog (row's or a
literal); 8 hold 4, C-J19 (250), C-J21 → 17; 3 C-J14 → flags 0x40C,
0x424 (test-and-set) → 16, 19 or 7; 11, 21 C-J15 → 1; 14 C-J14 → pending
state; 18 hill mode 4 → 21; 20 refill tick (sound with pitch by
`remap_clamped`, `refill_health`); 12 → 13; 13, 22 nothing.

**Exceptions.** None of O6 or O7. O9: the stopping inputs are
`target_yaw` = NaN or ±2^31 (C-J4: after the presentation bit 8 store and
the kit call; C-J7, C-J17: before any store) and `timer` = NaN with state
7 (C-J6: the new state is stored first).

## 3. State (ids T-J…)

| Original | Class | Becomes |
|---|---|---|
| `MoleActorData` (the local block +0x18): the point (words 0..2), the refill tick (word 6) | game state | T-J3 `JamjarsLocal` (R-local); words 3..5 and 7: no code of the group names them (R-zero) |
| the spots' `MoveData` tables | initialised data | T-J1 rows in U3's `MoleSpotsData` |
| `D_80802510`, `_20`, `_30` (framing rows; the last also the event shots 4..6), `D_8080254C`, `D_8080255C`, `D_8080256C` (step messages), `D_808025B4` (lesson ends) | initialised data | T-J6 `JamjarsData` |
| `D_8080032C` (dummy rows), `D_80800300` (not read), `D_8080030C` (the descriptor's data) | initialised data | T-J9 `JamjarsDummyData`; the descriptor's block as 5-0 K2 |
| the dummy's local word 4 | game state | T-J8 `DummyLocal` |

## 4. Types (ids T-J…)

```rust
/// T-J1. A row of a spot's move table (`MoveData`, `su/mole.h`, 16 bytes; ROM).
pub struct MoveRow {
    pub allowed: TransformationMask, // +0x0 [O4: all ones = anyone, tested by `==`]
    pub cannot_afford_dialog: u16,   // +0x4
    pub tutorial_dialog: i16,        // +0x6
    pub already_learned_dialog: u16, // +0x8
    pub ability: i8,                 // +0xA [O4: -1 none; raw, also compared with 0x18]
    pub practice_ability: i8,        // +0xB: the ability whose "used" flag ends the practice
    pub price: u16,                  // +0xC
    pub intro_text: u8,              // +0xE: the intro text's index + 1; 0 none [O4]
    pub title_node: u8,              // +0xF: the pod dialog's node; 0 none [O4]
}
/// T-J2 [O14]. A spot's move table: the spot (U3's `MoleSpot`); rows by `move_row`.
pub struct MoveTableRef(pub MoleSpot);
/// T-J3 (R-local, 0x20 bytes at +0x18).
pub struct JamjarsLocal { pub point: Vec3 /* +0x18 */, pub refill_tick: f32 /* +0x30 */ }
/// T-J4 [Q-5-9 (a)]: the state number's constants (22, §8).
pub mod state { pub const IDLE: AnimationIndex = AnimationIndex(1); /* … */ }
/// T-J5 [O2: the setter switches on 0..4, nothing for the rest].
pub struct PlayerHold(pub u8); // FREE 0, LOCKED 1, AT_PLAYER 2, WALKED_IN 3, PRACTICE 4
/// T-J5a [O2]. The talk step in `timer`: IDLE 0, STARTED 1, SHOWN 2.
pub struct TalkStep(pub i32);
/// T-J5b [O2]. The framing presets 0..3 (C-J8); others frame nothing.
pub struct FramingPreset(pub i32);
/// T-J6 (ROM, K6).
pub struct JamjarsData {
    pub framing: [[f32; 4]; 3],        // presets 1, 2/3, 0 (D_80802510, _20, _30 words 0..3)
    pub dummy_shots: [i32; 3],         // D_80802530 words 4..6 (events 4..6)
    pub appear_shots: [i32; 4],        // D_8080254C
    pub appear_bounces: [i32; 4],      // D_8080255C
    pub step_messages: [StepMessage; 9], // D_8080256C
    pub lesson_ends: [LessonEnd; 8],   // D_808025B4 (Q-5c1-7)
}
pub struct StepMessage { pub dialog: i32, pub message: u32, pub unread: i32 } // O10: the third word travels with the row
pub struct LessonEnd { pub dialog: i32, pub message: u32 }
/// T-J7. The lesson's view of the actor (private; K5 locals).
/// T-J8 (R-local). The dummy: `elapsed: f32` (+0x28).
pub struct DummyLocal { pub elapsed: f32 }
/// T-J9 (ROM). `rows: [DummyRow; 3]`, `DummyRow { model: u16, animation: i16 }`.
pub struct DummyPhase(pub u8); // [O2] FADING_IN 0, WAITING 1, FADING_OUT 2
```

Catalogue: `MoveRow` (alias `MoveData`), `MoveTableRef`, `JamjarsLocal`
(alias `MoleActorData`), `PlayerHold`, `TalkStep`, `FramingPreset`,
`JamjarsData`, `StepMessage`, `LessonEnd`, `DummyLocal`, `DummyRow`
(alias `JamjarsDummyRecord`), `DummyPhase`. Grep done in
`mapping/types.toml` (MoveData, Mole: only the mapping's rows; no type).

## 5. Functions (ids F-J…)

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F-J1 | `func_80800000_sumole` | `lesson_price(world, actor, table) -> i32` | ported | C-J1 | fixed |
| F-J2 | `sumole_entrypoint_0` | `set_up(world, actor, with_hill_model: bool)` | ported | C-J2 | fixed |
| F-J3 | `_1` | `notice_player(world, actor, next: Option<AnimationIndex>, price: u32, ability: Option<AbilityId>) -> bool` | ported | C-J3 | fixed |
| F-J4 | `_4` | `update(world, actor, table)` | ported; cut (§6) | C-J4 | fixed |
| F-J5 | `_5` | `form_allowed(world, actor, allowed: TransformationMask, ok: Option<AnimationIndex>, denied: AnimationIndex) -> bool` | ported | C-J5 | fixed |
| F-J6 | `_2` | `set_state(world, actor, new: AnimationIndex)` | ported; cut | C-J6 | fixed |
| F-J7 | `_3` | `on_message(world, actor, message, argument, table) -> i32` | ported; cut | C-J7 | fixed |
| F-J8 | `func_808001E0_sumole` | `frame_lesson(world, actor, preset: FramingPreset)` | ported (private) | C-J8 | fixed |
| F-J9 | `func_808002E0_sumole` | `frame_for_dialog(world, actor, shot, variant, preset)` | ported (private; differs from F-S2) | C-J9 | fixed |
| F-J10 | `func_8080037C_sumole` | `start_node_shot(world, actor, node, flags: PodFlags)` | ported (private; differs from F-S3) | C-J10 | fixed |
| F-J11 | `func_80800408_sumole` | `end_shot(world, actor)` (wrapper over `dialog_shot::end_shot`) | merged with F-S1 | C-J11 | fixed |
| F-J12 | `_6` | `talk_once(world, actor, next: Option<AnimationIndex>, range: f32) -> bool`; no caller in the game (`dd255b2`) | ported | C-J12 | fixed |
| F-J13 | `_7`, `_9`, `_11`, `_13` | `raise_hill`, `raise_hill_for_reply`, `send_hill_away`, `lower_hill` (each `hill::set_mode` with its mode) | ported (four entries) | C-J13 | preferred (names) |
| F-J14 | `_8`, `_10` | `hill_ready(world, actor, next: Option<AnimationIndex>) -> bool` | merged (identical; two aliases) | C-J14 | fixed |
| F-J15 | `_12`, `_14` | `hill_at_rest(world, actor) -> bool` | merged (identical) | C-J15 | fixed |
| F-J16 | `_15` | `refuse_form(world, actor, allowed: TransformationMask, next) -> bool` | ported | C-J16 | fixed |
| F-J17 | `_16` | `dialog_ended(world, actor, dialog: i32)` | ported | C-J17 | fixed |
| F-J18 | `_17` | `talk(world, actor, dialog: i16, next: Option<AnimationIndex>, with_body: bool) -> bool` | ported | C-J18 | fixed |
| F-J19 | `_18` | `keep_player_near(world, actor, max_distance: f32)` | ported | C-J19 | fixed |
| F-J20 | `_19` | `set_player_hold(world, actor, hold: PlayerHold)` | ported | C-J20 | fixed |
| F-J21 | `_20` | `practice_done(world, actor, ability: AbilityId, next) -> bool` | ported | C-J21 | fixed |
| F-J22 | `func_80802178_sumole` | `mole_body_marker(world, actor) -> Option<MarkerId>` | ported (private) | C-J22 | fixed |
| F-J23 | `_21` | `spawn_hill(world, words: &[u32])` (a `DeferredHook<W>`) | ported | C-J23 | fixed |
| F-J24 | dummy `func_80800000` | `dummy::set_phase(world, actor, phase: DummyPhase)` | ported | C-J24 | fixed |
| F-J25 | dummy `func_808000E0` | `dummy::update` (hook) | ported | C-J25 | fixed |
| F-J26 | dummy `func_80800238` | `dummy::on_remove` (empty hook) | ported | C-J26 | fixed |
| F-J27 | dummy `func_80800240` | `dummy::first_update` | ported | C-J26 | fixed |
| F-J28 | dummy `func_808002AC` | `dummy::draw` | ported | C-J26 | fixed |
| F-J29 | `chjamjarsdummy_entrypoint_0` | `jamjars_dummy_entry()`, `jamjars_dummy_info()` (K2) | ported | C-J26 | fixed |
| F-J30 | – | `move_row(world, table, index) -> MoveRow` and `current_move(world, actor, table) -> MoveRow` (the conversion) | helper | C-J1 | preferred |

34 originals: 30 ported, 4 merged into two (F-J14, F-J15); F-J11 is a
wrapper of F-S1; F-J13 is four one-line entries. One-line contracts:
`set_up` places the lesson's point and asks once for the hill;
`notice_player` answers whether the talk button was pressed (and shows
the counters); `update` runs the lesson for one frame; `set_state` runs
the exit and entry actions, entries may redirect; `on_message` answers as
C-J7; `talk` answers true when the dialog has closed; `refuse_form`
answers as `talk`; `spawn_hill` panics on a stale marker (the original
reads through it).

**Bundle:** `JamjarsWorld: ActorWorld + LocalsWorld + ContentWorld +
FrameworkWorld + DeferredWorld + PlayerWorld + PlayerSenseWorld +
DialogWorld + PodWorld + DialogCameraWorld + ProgressWorld +
CollectiblesWorld + UiWorld + MusicWorld + SoundWorld + CutsceneWorld +
SpatialWorld + EngineWorld + EffectsWorld` (stand-ins fold some).

## 6. The cut

- `actors/npc/jamjars.rs`: T-J1 to T-J7, F-J1 to F-J23, F-J30.
  `jamjars/lesson.rs` (preferred): F-J4's arms and F-J6's actions;
  `jamjars/shot.rs`: F-J8 to F-J11.
- `actors/npc/jamjars/dummy.rs`: T-J8, T-J9, F-J24 to F-J29.
- **F-J4** (163 lines): the ability sync (`sync_ability_known`), then
  `match state` whose long arm is state 1 (`greet`, private: the C-J3,
  C-J5, flags, price chain answering the next state and pending state) and
  state 20 (`refill_step`). **F-J6** (86 lines): `exit_action(old, new)`,
  then the store, then `entry_action(new) -> Option<AnimationIndex>` (the
  redirect); the loop is `while let Some(next) = …`. **F-J7** (110
  lines): one private handler per event (`after_loop_event`,
  `dialog_step`, `shot_ended`). **F-J17** (84 lines): one `match` over
  the state; the lesson's end (`finish_lesson`) is its own helper.
- Repeated: "hill by partner" (`hill_of(world, actor) -> ActorIndex`, a
  re-lookup each time, K5); "the next state unless −1" (each F with
  `next: Option<…>` stores it, O4).

## 7. Idioms

- C-J20 is a 5×5 transition table: `match (old, new)` with an arm per
  pair the C names; the pair (WALKED_IN, LOCKED) pops and pushes and does
  **not** store the hold (the original's missing store, kept and
  commented as category G).
- C-J17's lesson-end search: the first row whose dialog equals the
  tutorial dialog (compared as `i16`); `defer_message` and state 22 for
  it, else state 17 — a `find` over the eight rows, in order.
- C-J7's step messages: every row (not the first) whose dialog equals the
  row's tutorial dialog defers its message — a filter, in order.
- C-J6's state 17 entry reads the health limit into the variable that
  held the new state (a register reuse): two names, `max_health`,
  `health`.

## 8. Names (ids N-J…)

| Original | Name |
|---|---|
| states 1..22 | `IDLE`, `WRONG_FORM`, `HILL_RISING`, `CANNOT_AFFORD`, `OFFER`, `DECLINED`, `LESSON`, `PRACTICE`, `HEALTH_FULL`, `ALREADY_LEARNED`, `HILL_SINKING`, `CUTSCENE`, `CUTSCENE_HIDDEN`, `HILL_RISING_FOR_REPLY`, `TOO_EXPENSIVE`, `FIRST_MEETING`, `REFILL_OFFER`, `GOODBYE`, `FIRST_LESSON_INTRO`, `REFILLING`, `HILL_LEAVING`, `LESSON_DEMO` (1..22 in order) |
| `unk6C_0` | pending state |
| `unk7A_11`, `unk7A_8` | shot phase, "activity radius reset" |
| `unk79_4` | player hold |
| `unk74_29` | ability known |
| the mole data's fields `unk0`, `unk18` | lesson point, refill tick |
| `D_8080256C`, `D_808025B4` | step messages, lesson ends |
| flags 0x9F1, 0x40C, 0x424, 0x422, 0x578, 0x660 | `LESSON_CUE`, `MET_JAMJARS`, `FIRST_LESSON_INTRO_SEEN`, `HEALTH_REFILL_SEEN`, `BOTTLES_ENERGY_RESTORED`, `ABILITY_ANNOUNCE` (the decomp's names where it has them) |
| jamjarsdummy | `dummy` (the demonstration model); `unk79_4` fade phase; local word 4 elapsed |

## 9. For the specification and the adapter

- State words: the actor (position, rotation, scale, partner, timer,
  target_yaw, the six flag fields above, the local block), the hill and
  the body by marker, the reply registers, flags 0x9F1, 0x40C, 0x422,
  0x424, 0x578, 0x660.
- **Narrowed domain (O5, P2-09, Q-5c1-9):** `target_yaw` holds whole
  numbers from 0 to the table's last index plus the stopping values.
  Evidence: its writers are the spots' first updates (from the placement
  value, U3 C-S2: data-driven, so the placement walk of the nine spots'
  variants, Q-5-9, is the evidence), state 1's entry and the 4.0 of C-J7.
- Specials: `target_yaw` 0.0 to the table's last index, 4.0, and NaN
  (O9); `timer` 0.0, 1.0, 2.0, 2.5 and NaN; health = max, max − 1 (C-J6
  17/20); price = notes, notes ± 1; `player_within` at 0x177 and 0x87;
  C-J19's ratio at 1.0 (distance 250 exactly), length 0; dummy alpha at
  255 and 0, `timer` = elapsed; dummy timer 0 (stop).
- Stubs (O13 `random_bool` for the 0/1 callees): the form test, the
  sense, `talk_button`, `current_dialog` (values −1, the dialog, other),
  the flags, `ability_learned`, `ability_used`, the hill's state; the
  random texts draw `random_int_in` with the original's bounds.
- Adapter: `MoveTableRef` from the spot's table address; the deferred
  words (marker, flag); the reply pointer (`ReplyRef::MoveTable`).
- Unit tests: the transition table of C-J20 (every pair), the redirect
  loop of C-J6 (17 → 20 → 9).

## 10. Considered and rejected

- One `JamjarsState` enum with exhaustive match: the field is six bits
  that other code (the hill, the spots' first updates) writes (Q-5-9 (a)).
- `target_yaw` read by `word_of`: the C converts numerically (T26 is for
  bit patterns).
- Merging F-J9/F-J10 into 5c-5's F-S2/F-S3: the statements differ
  (participants, enter flags, no track) (§6.7).
- A `&[MoveRow]` parameter: the rows live in `Content` and the world is
  borrowed mutably by every call (O14's typed reference instead).
- An `Option` for the pending state: 0 is a real write that C-J4 reads as
  the next state.
- One 6-bit accessor `kind_presentation_low` over presentation bits
  13..8 (Q-5c1-2 (a)): P1-17 gives one neutral accessor per bit range
  the kinds use (13..11, 8, 13..12, 11..9).

## 11. Open questions (ids Q-5c1-…)

- **Q-5c1-1 (against 5c-5's Q-5c5-1 note).** Humba writes phase 3; the
  note's claim "no kind writes 3" is not group-wide. Options: (a) keep
  5c-5's merges (its kinds still never write 3), correct the note; (b)
  reopen. Recommendation (a). Blocks: none (U6 plans its copies as its
  own).
  **Answered (2026-12-12, P1-04):** (a): 5c-5's merges stand and its
  note on phase 3 is corrected; Humba's copies stay her own.
- **Q-5c1-2 (against 5-0 P3-19).** Presentation bits 13..8 (byte +0x7A)
  are kind fields for Jamjars (13..11, 8) and Mumbo (13..12, 11..9); 5-0
  names no neutral accessor. Options: (a) a 6-bit
  `kind_presentation_low()`; (b) per-bit accessors. Recommendation (a).
  Plans assume (a) (D2).
  **Answered (2026-12-12, P1-17):** one neutral accessor per bit range in
  4a's flag table, named by position (13..11, 8, 13..12, 11..9), each
  kind's view private (§0.2, D2); the 6-bit form moves to §10.
- **Q-5c1-3 (against 4a §16).** Bits the group touches without an owner's
  name: lifecycle 17 (the body), territory 22 (Mumbo), behaviour 3..0
  (Mumbo's draw mode), activity 14 (byte +0x7E bit 6, the intro trigger).
  Recommendation: neutral accessors as for P3-19, each kind's view
  private. Plans use placeholders named by position in the stand-ins
  only.
  **Answered (2026-12-12, P1-17):** neutral accessors named by position in
  4a's flag table (`lifecycle_bit_17`, `territory_bit_22`,
  `behaviour_bits_3_0`, `activity_bit_14`, the last shared with 5d-4),
  each kind's view private (§0.2).
- **Q-5c1-4.** Humba keeps her shot phase in the variant field (behaviour
  15..7, `placement_value`), overwriting the placement. Recommendation:
  a private view over `placement_value` named `shot_phase`; the
  respawn record sees the overwritten value as the original does.
  **Answered (2026-12-12, P1-20):** a private view `shot_phase` over 4a
  g2's `placement_value`; the respawn record sees the overwritten value.
- **Q-5c1-5.** Provisional message names (§0.3). Recommendation: the
  names as given; the senders' owners (4d L1 for 0xAC) name theirs.
  **Answered (2026-12-12, P1-03):** 0x21 and 0x23 are module constants of
  their senders (`jamjars::messages::MOVE_TABLE`,
  `honey_b::messages::UPGRADES_BOUGHT`); 0xA1 `WIGWAM_ENTERED` and 0xAC
  `DIALOG_CAMERA_NODE` keep their global names (§0.3).
- **Q-5c1-6 (demand on stage F, D1 bundle of `QUESTIONS_W4_W5.md`).**
  `ReplyRef::MoveTable(MoveTableRef)`. Recommendation: the typed variant.
  **Answered (2026-12-12, P1-22):** the typed variant
  `ReplyRef::MoveTable(MoveTableRef)` (stage F change: part A's work item).
- **Q-5c1-7 (R-1.10, category D).** `D_808025B4` lies inside the
  27-word step table (its last nine words) and the loop of C-J17 reads 16
  words from it, past the step table into the following data. Options:
  (a) load `lesson_ends` from the same ROM range the original reads (the
  loader reads past the step table's symbol); (b) two views of one ROM
  range. Recommendation (a), with a note in the module doc.
  **Answered (2026-12-12, P2-07):** (a): `lesson_ends` extracted from the
  address range the code reads, typed by its rows, with a module-doc
  note; the decomp's symbols are aliases only.
- **Q-5c1-8 (category G).** C-J20: WALKED_IN → LOCKED does not store the
  hold; ported as is.
  **Answered (2026-12-12, P1-13):** reproduced as planned (the hold is not
  stored), with the category G comment of §7.
- **Q-5c1-9 (O5).** The move index is a float number; the specification
  narrows `target_yaw` to whole numbers within the table plus the
  stopping values (the writers: the spots' first updates, state 1's
  entry, 4.0 in C-J7). Recommendation: narrow, with that evidence.
  **Answered (2026-12-12, P2-09):** narrowed, with the O5 statement of §9
  (the placement walk for the spots' data-driven writes, the callers for
  the rest).

## 12. Checks

- [x] Every function of the mapping once (34); C read in full.
- [x] Stop points and wraps filled (no wraps).
- [x] Thresholds with specials (§9).
- [x] Pointers into tables: `MoveTableRef` (O14); the reply pointer (D1).
- [x] Closed sets: `PlayerHold`, `TalkStep`, `FramingPreset`,
  `DummyPhase` (O2); O4 for −1 arguments and the row's sentinels.
- [x] No `&mut` output (O6 none).
- [x] Grep for existing types (`types.toml`, the snapshot's framework).
- [x] Long functions cut (§6); no signature over seven parameters.
- [x] No values of data, no bodies, no quoted C.
- [x] Declarations compile: `workers/p5/g5c1/src/npc/jamjars.rs` (see
  the group report for the run).
- Not checked: the callers of `ep6` outside the group (a grep of the
  survey shows none in the build).

## Group report (5c-1, final answer of the planner brief §12)

**Status: done.** All 196 functions of the mapping are planned in eight
units; declarations of every unit compile in the scratch crate
`workers/p5/g5c1` (crate `plan_5c_1`; last `cargo check` after U8:
`Finished`, no errors; lints muted by the crate's `allow` attributes).

### The cut

| Unit | Plan | Modules | TUs | Functions | Lines of C |
|---|---|---|---|---:|---:|
| U1 | `5c-1/jamjars.md` | `actors::npc::jamjars`, `jamjars::dummy` | `su/mole.c`, `ch/jamjarsdummy.c` | 34 | 1,066 |
| U2 | `5c-1/mole.md` | `actors::npc::mole::{hill, body}` (+ `mole::state`, `MoleMode`) | `ch/mole/hill.c`, `ch/mole/y.c` | 22 | 721 |
| U3 | `5c-1/mole_spots.md` | `actors::npc::mole::spots` (mapping: `move_tables`, Q-5c1-12), `mole::intro_trigger` | the nine `ch/mole/_*.c` but `_training.c` | 41 | 670 |
| U4 | `5c-1/mole_training.md` | `actors::npc::mole::training` | `ch/mole/_training.c` | 15 | 409 |
| U5 | `5c-1/mumbo.md` | `actors::npc::mumbo` | `ch/newmumbo.c` | 18 | 880 |
| U6 | `5c-1/humba_wumba.md` | `actors::npc::humba_wumba` (+ `wigwam_extra`) | `ch/humba.c` | 37 | 1,168 |
| U7 | `5c-1/honey_b.md` | `actors::npc::honey_b` (+ `companion`) | `ch/honeyb.c` (22 of 23; `chhoneyb_entrypoint_2` is the UI's `infobar::icon_row`) | 22 | 549 |
| U8 | `5c-1/dingpot.md` | `actors::npc::dingpot` | `ch/dingpot.c` | 7 | 217 |

### Per unit

- **U1** `jamjars.md`: 34 planned (30 ported); merged 4 into two (ep8 + ep10,
  ep12 + ep14); `func_80800408` a wrapper of 5c-5's F-S1; split, deferred, dropped 0. O6/O7: no
  exceptions. Questions Q-5c1-1 to Q-5c1-9 (§11 above). Declarations
  compiled (`src/npc/jamjars.rs`). Not checked: callers of `ep6` outside
  the group (none in the survey).
- **U2** `mole.md`: 22 planned (hill 13, body 9); merged 0 (one private
  helper for the repeated viewing point); O6/O7 none. Q-5c1-10 (the body
  calls the hill's `set_mode` with itself, [G], keep the call), Q-5c1-11
  (one `mole::state` for both kinds). Compiled (`src/npc/mole.rs`,
  `mole/{hill,body}.rs`). Not checked: the [D] register readings
  (deferred hook's marker, the controller call without its argument)
  against the assembly.
- **U3** `mole_spots.md`: 41 planned; R-param (5-0 N-7): nine first
  updates merged into one (same statements, nine aliases), eight message
  hooks and nine updates as thin hooks over shared functions; the
  overworld hook its own; the intro trigger its own module. Q-5c1-12 (the
  key `MoleSpot` enum vs N-7's struct; module `spots` vs the mapping's
  `move_tables`), Q-5c1-13 (`void` message hooks pass the reply in the
  register, [D]). Compiled (`mole/spots.rs`, `mole/intro_trigger.rs`).
- **U4** `mole_training.md`: 15 planned; none merged; the option handler
  is the body of 5c-6's `MinigameWorld::mole_training_option_event`
  (P2-166; the trait impl is the game world's). Q-5c1-14 (the rows begin
  two bytes before the decomp's symbol), Q-5c1-15 (states without an exit
  unless the animation table chains them, [G]?). Compiled
  (`mole/training.rs`). Not checked: the descriptor's animation table.
- **U5** `mumbo.md`: 18 planned; merged 1 (end shot = F-S1). Q-5c1-16
  (the paid Glowbo's fields written by the host: demand D10 on 5a-5),
  Q-5c1-17 (the missing paid flag falls back to progress flag 0). Compiled
  (`src/npc/mumbo.rs`).
- **U6** `humba_wumba.md`: 37 planned (Humba 35, the small second kind 2);
  merged 0 (the 0x57 arm calls F-S5 with Humba's frame as its closure).
  Q-5c1-18 (0x49: 4a's `MAP_LOADED` vs 5c-5's `CUTSCENE_STEP`), Q-5c1-19
  (the vertex copy's dirty bit: demand D11), Q-5c1-20 (the greeting table
  overlaps the transformation table). Compiled (`src/npc/humba_wumba.rs`).
  Not checked: callees without an owner's name (`func_800F71D4`,
  `func_800F7F50`, `func_80016B30`), reached by alias.
- **U7** `honey_b.md`: 22 planned; none merged; `chhoneyb_entrypoint_2`
  is not this group's (mapping). Q-5c1-21 (progress flag 0 as "greeted",
  shared with Mumbo's fallback), Q-5c1-22 (`func_800A1658` unnamed:
  demand D12). Compiled (`src/npc/honey_b.rs`).
- **U8** `dingpot.md`: 7 planned; none merged; no new question
  (Q-5c1-23 unused; `_subaddieDll_entrypoint_4` under 5a-4's working name
  `clear_activity_radius`, Q-5a4-10). Compiled (`src/npc/dingpot.rs`).

### For the group

- **Shared types:** `MoveRow`, `MoveTableRef(MoleSpot)` (U1, U3, U4's
  library calls); `mole::state`, `MoleMode` (U2; U1 through the hill's
  entry points); 5c-5's `ShotPhase` and `npc::dialog_shot` (U1, U5, U6);
  `NpcContent` fields for every unit's ROM rows (K6); the group's
  stand-in trait `MentorWorld` (scratch only; the real callees are the
  owners' traits, K4). Progress flag 0 is shared by U5 and U7 as the
  original does (Q-5c1-17, Q-5c1-21).
- **Questions against interface plans and written group plans:**
  Q-5c1-1 (5c-5's Q-5c5-1 note), Q-5c1-2 and Q-5c1-3 (5-0 P3-19 / 4a
  §16: unnamed bits), Q-5c1-4 (4a g2's `placement_value` reused as a
  phase), Q-5c1-6 (stage F `ReplyRef`), Q-5c1-12 (5-0 N-7 and the
  mapping), Q-5c1-16 (5a-5), Q-5c1-18 (5c-5 against 4a g2), Q-5c1-19
  (4a g1 / `bt_render`), Q-5c1-22 (4b UI / 4d L3's stand-in).
- **Demand (§0.5):** D1 to D3, D5 to D12; D4 withdrawn (4c-1 names
  `func_800907C0` `main_player_move_to`).
- **Read in full:** the 16 TUs of the group (§0's progress note: the six
  spots by a normalised diff against `_cuckoo`), and the documents listed
  there. Read in part for U2 to U8: 4c-1 `api_main_player.md` (the rows
  the group calls), 4c `INTERFACE.md` rows, 4a g1 `animation.md` and
  `model_draw.md` rows, 4a g2 `spawn_respawn.md` N47, 4d L4
  `option_menu.md` (§5 and Q-4dL4-7), 5c-6 `minigame.md` (the trait) and
  `sub_game.md` (§2, §5), 5a-5 `glowbo.md` (§2, §3), 5a-4's notes on
  `subaddieDll_entrypoint_4`, the port's `bt_core::math` and `bt_render`
  sources named in the plans.
- **Not done:** nothing of the scope. Open for the port: the [D]
  readings marked in the contracts (missing returns, arguments left in
  registers, float bits in integer registers) are to be confirmed against
  the assembly of `oracle_build/us`, as each plan's checks say.
