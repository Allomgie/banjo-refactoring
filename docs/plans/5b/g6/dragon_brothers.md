# Plan: `actors::bosses::dragon_brothers` (from `ch/dragonbrothers.c`, decomp `dd255b2`; the dragon)

> **Plan check 5b-6 (2026-12-22):** heading, §0 (pattern, flag table, demand, messages), the contract's callee names, §5's bound and §6's descriptor aligned with main 7459abb; every change old → new in `wave5/coord/plancheck/PC_5b-6.md` §4, missing items §5, open points §6.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **PROGRESS NOTE (group planner 5b-6; a resumed run starts here)**
>
> - **State (2026-11-21): done.** All six plans written (the table
>   below); the group report is final (last section of this plan). All
>   five TUs read in full (`dragonbrothers.c`, `fire/icestorm.c`,
>   `dino/boss.c`, `phlegm.c`, `bigterrysbits.c`) and `include/common.h`'s
>   actor. Declarations of all units compile in `workers/p5/g5b6`
>   (`tools/check.sh`, `cargo check`); `tools/cover.sh` checks that the
>   declared aliases cover all 143 functions of the five TUs.
> - **The cut (143 functions):**
>
> | Unit (plan) | Rust file | From | Functions |
> |---|---|---|---:|
> | `dragon_brothers.md` (this plan) | `dragon_brothers/mod.rs` | `dragonbrothers.c`: the dragon (0x377) | 31 |
> | `dragon_parts.md` | `dragon_brothers/{arena_pod, fireball, egg_shot, platform}.rs` | `dragonbrothers.c`: pods, fireball, egg shot, platform | 29 |
> | `storm.md` | `dragon_brothers/storm.rs` | `fire/icestorm.c` | 19 |
> | `terry.md` | `terry/mod.rs` | `dino/boss.c`: Terry (0x36F) | 34 |
> | `terry_parts.md` | `terry/{aftermath, arena_bits}.rs` | `dino/boss.c` (0x3D8), `bigterrysbits.c` | 14 |
> | `phlegm.md` | `terry/{phlegm, phlegm_spitter}.rs` | `phlegm.c` | 16 |
>
> - **Tools:** `workers/p5/g5b6/tools/` (`run.sh` runs a command into
>   `out.txt`; `digest.py` the per-function calls; `outline.sh` a range's
>   control lines; `lookup.sh` the callees' names in the plans;
>   `cover.sh`, `check.sh`).
> - **Answers applied (2026-12-12):** the catalog's answers
>   (`wave5/QUESTIONS_W5.md`) for all twelve ids Q-5b6-1..12, in this
>   plan and the unit plans, and where they touch the group P1-03's
>   message table (0x2F `DIALOG_STEP`, 0x49 `MAP_LOADED`), P1-24's
>   renames and P1-11's spawn guard; the scratch crate follows.
>   **Open:** nothing of the group's own; waiting on others: stage F's
>   neutral accessors (P1-17), the owners' names for the (P) demands
>   (4a: P2-24; 4b: P2-26; 4d L1: P2-32).

## 0. For the whole group (read with every plan of 5b-6)

### 0.1 The pattern

Two boss fights and their arena kinds. **The dragon brothers** are one
kind (0x377) placed in two maps: the map gives the brother (0x12C ice,
Chilly Willy; 0x12B fire, Chilli Billi), kept in presentation +0x78
bit 8 (P1-17's neutral accessor, wrapped as `is_ice()`; Q-5b6-2). The dragon drives four **pods** (0x378), a
**platform** (0x37B), spits **fireballs** (0x379); a pod hit by a
player's egg throws an **egg shot** (0x37A) back at the dragon. The
**storm** (`fire/icestorm.c`) drops rocks in the two brothers' outer
maps. **Terry** (0x36F) flies a route, spits **goo balls** (0x398) that
leave **goo blobs** (0x399); the **aftermath** kind (0x3D8) runs the
cutscene after the fight; `bigterrysbits.c` holds the nest's doors and a
breakable; the **phlegm spitter** (0x3A0) is the baby that spits before
the fight.

- **Modules** (K2): the mapping's, one file each (5b-4's form:
  `dragon_brothers/mod.rs` with child files, `terry/mod.rs` likewise).
  Child items Grunty-style `pub(super)` where the parent calls them (p).
- **Data blocks:** the dragon's block 0 is `Dragon` (0x68 bytes),
  block 1 the expression (R-view); Terry's block 0 is `Terry` (0x178
  bytes) with `TerryCamera` embedded; the egg shot's block 0 is
  `EggShot` (0x14). All by the descriptors' block sizes (R-zero). Views
  do not overlap (checked by offset).
- **Local blocks:** self-moving projectiles keep `Motion` with private
  O3 views (5b-3's pattern: fireball, egg shot, storm rock: `spin` over
  `anchor`, `velocity`); the goo ball and the blob keep `Motion` (R-motion:
  the move step moves them). The others have own structs (R-local:
  `DragonLocal`, `PodLocal`, `StormLocal`, `TerryLocal`, `SpitterLocal`,
  `AftermathLocal`); the platform's is unused.
- **Cross-kind access** goes through the partner (5-0 Q-5-5): the
  pods, the platform, the egg shot and the fireball keep the dragon
  (`kit::find` of 0x377, or the spawner) at +0x3C; they read the
  dragon's block (`pod_commands`, `platform_command`) and write
  `eggs_at_pod`, `eggs_in_flight`, `last_egg_type` (R-other, rows in
  `dragon_parts.md`).
- **States** are `AnimationIndex` constants (`state::…`); every `match`
  on a state ends with `_ => {}`. The dragon's talk runs on `TalkStep`
  (+0x10, N17's phase between dialogs is its value 4).
- **Descriptors** (each plan's §6.1): 5-0's slots with 5b-2's standard
  values (spawn `construct_from_argument`; handlers
  `Some(HandlersRef::DAMAGEABLE)` for `func_80108ED0` and
  `Some(HandlersRef::CONTACT_ONLY)` for `func_80108EE8`
  (`subsystems::combat`); draw `set_standard_draw`, whose bound is
  `DrawWorld + ManagerWorld`, through a services method and a wrapper
  hook as jiggy's `standard_draw_hook`; the empty hook `do_nothing`
  (`fn(ActorIndex)` on main, so a slot of type `ActorHook<W>` wraps
  it, e.g. a non-capturing closure); the alternative update `follow_path`
  directly as `follow_path::<W> as ActorHook<W>` where the bound fits
  (main's doors), else through a wrapper as jiggy's `follow_path_hook`).
- **Messages** are `Message` constants (§0.4); a hook replies 1 when
  handled, 0 otherwise, unless a row says.
- **Bounds** (rule 19/19a; 5-0 §3.5 amendment): no group base trait and
  no macros (main has neither). Each unit a narrow services trait over
  `ActorWorld` (`+ ContentWorld` where it reads `Content`) and its
  blanket bundle: `DragonBrothersServices`/`DragonBrothersWorld` (the
  dragon); `DragonPartsServices: DragonBrothersServices` with
  `DragonPartsWorld` (the pods call `pods_open`, the parts read the
  dragon's block); `StormServices`/`StormWorld`; `TerryServices`/
  `TerryWorld`; `AftermathServices`/`AftermathWorld`; the nest's doors
  main's door-member pattern (`…Services: DoorWorld + ManagerWorld`);
  `PhlegmServices`/`PhlegmWorld`. A callee whose bound fits `ActorWorld`
  is called directly; any other is a services method with the port
  item's name and signature.
- **Data** (K6): `DragonBrothersContent`, `TerryContent` as fields
  `dragon_brothers`, `terry` of `Content::bosses` (`state.rs` `Bosses`,
  empty on main; the first unit of each adds its field); one struct per
  unit. Code
  literals (actor ids, text ids, flags, states, maps) are named
  constants of their unit.
- **Handles** of other actors are `Option<MarkerId>` (5b-4 §0.1).

### 0.2 Flag views and fields this group names or needs (R-bit, L1)

| Where | Bits / bytes | View | Owner | Readers / writers in the group |
|---|---|---|---|---|
| actor +0x3C | – | the partner (Q-5-5) | 5-0 | pods, platform, fireball, egg shot → dragon; special rock → controller |
| actor +0x18 (local) | – | `Motion` with O3 views (5b-3); its `impl KindState for Motion` comes with 5b-1's walker unit (D-W5-60) | main + 5b-1 U1 | fireball, egg shot, rock, goo ball, blob |
| actor +0x18 (local) | words | own structs (R-local) | this group | dragon, pod, storm controller, Terry, spitter, aftermath |
| actor +0x50, +0x54 | – | `target_pitch` (the dragon's turn speed; the ball's spin), `target_yaw` | 4a g1 | dragon, goo ball, Terry (`turn`) |
| actor +0x58 | – | `timer` (T25) | 5-0 | dragon, storm, rock, Terry, aftermath, spitter |
| actor +0x5E | byte | `Actor::health[2]` (main's `health: [u8; 3]` at +0x5C); Terry's private view `health` (Q-5b6-2, Q-5b6-10) | main | Terry |
| lifecycle +0x64 | 20 | `kind_latch` | 5-0 | dragon (draw), storm (ice), rock, egg shot, goo ball (from the spitter) |
| | 19 | `kind_latch_2` | main | dragon (hard mode), storm (special done), rock, goo ball (no range delete) |
| | 16 | `visible` | 4a g3 | dragon (hidden until the talk), Terry (states 14, 15) |
| | 29 | `player_driven` (kit::joy) | main | the blob (other blobs' bit 30 read too) |
| ids +0x6C | 8..0 | `ActorIds::kind_value` | main | dragon (the shot runs) |
| | 20..9 | `ActorIds::actor_id()` | main | blob (`SHOT`) |
| territory +0x70 | 15..10 | the state (`TerritoryFlags::kind_state`) | main | all |
| | 0 | `TerritoryFlags::sounds_are_positional` | main | rock, storm |
| behaviour +0x74 | 15..7 | the variant (`BehaviourFlags::placement_value`); the dragon and the pod subtract 50 | main | dragon, pod, storm, egg shot |
| | 30 | `talk_latched`/`set_talk_latched` (D-W5-8) | main | dragon (`DIALOG_ENDED` clears it) |
| | 29 | `kind_behaviour_bit_29`/`set_kind_behaviour_bit_29` (D-W5-9; not lifecycle 29): the pod camera entered | main | dragon's camera helpers |
| presentation +0x78 | 23..20 | `PresentationFlags::kind_index`/`set_kind_index`: the **egg type** of a pod and an egg shot | main | pod, egg shot, dragon |
| | 8 | **missing on main** (PC_5b-6 M1): neutral `presentation_bit_8`/`set_presentation_bit_8` (D-W5-9 form), wrapped as `is_ice()`: the brother (1 ice) (Q-5b6-2) | the dragon unit adds it | dragon, fireball, egg shot, platform |
| activity +0x7C | 12 | `ActivityFlags::drawn_this_frame` | main | dragon (breath) |
| marker +0x14 | halfword | `Marker::model`: the sprite's model (Q-5b6-2) | main | egg shot |
| marker +0x1A | 15..5 | `Marker::player()`: the attacker's slot (Q-5b4-5) | main | rock (`TOUCHED`) |
| marker +0x24 | 31..22 | `MarkerPacked::kind` | main | dragon, pod, fireball, rock (`TOUCHED`, only players) |
| marker +0x28 | 10 | `MarkerPacked::touches_triggers`/`set_touches_triggers` (Q-5b6-2) | main | egg shot (set) |
| cube prop +0x0A | 7..3 of the byte | `CubePropFlags::frame`/`set_frame` (the halfword's bits 15..11; Q-5b6-2) | main | egg shot |

### 0.3 Demand of the group (R-up)

| Item | Original | Owner | Planned as | Units |
|---|---|---|---|---|
| G1 | the fields of §0.2 formerly unnamed | main (§0.2's names) | main's views; presentation bit 8 missing (PC_5b-6 M1) | all |
| G2 | the node pod camera `_ncpod_entrypoint_8`, `_12`, `_16`, `_17`, `_20`, `_21`, `_25` | main `subsystems::camera::pod` | `Pod::set_pose` (8), `set_pod_camera_kind` (12), `enter_pod` (16), `leave_pod(camera, keep_view) -> CameraStep` (17), `start_node_camera` (20), `set_dialog_shot` (21), `set_dialog_side` (25); the pod through `pod_mut`; bound `PodWorld` → services methods (no `SpeakerCameraWorld`) | dragon |
| G3 | kit entries without a 5-0 row: `_subaddiefind_entrypoint_4`, `_9`; `_suchase_entrypoint_1`; `_subaddiejoy_entrypoint_9`; `_subaddieDll_entrypoint_0`, `_5`, `_6`; `_subaddiecustomhits_entrypoint_2`; `_subaddiedraw25d_entrypoint_2`; `_subaddiedialog_entrypoint_16`; `_suexpression_entrypoint_9`, `_10` | main | `kit::find::actors_of_id`, `count_of_id`; `kit::chase::may_chase`; `kit::joy::stick_strength_or_yaw`; `kit::util::leave_cube_grid`, `is_drilled_by`, `shake_if_drilled`; `kit::custom_hits::sphere_hits_model`; `kit::draw_2_5d::draw_billboard`; `kit::talk::dialog_may_start`; `Expression::ignore_dialog_once`, `update_expression` | all |
| G4 | the main-camera views `func_800A5144`, `_A51C0`, `_A5240`, `_A526C` | main `camera::facades` | `update_main_camera_now`, `reset_main_camera`, `set_main_dynamic_position`, `set_main_dynamic_rotation` | dragon |
| G5 | the camera controller `func_8010F9C0`, `_FE14`, `_FFB0` | main `camera::controller` | `set_mode`, `set_camera_pose`, `camera_pose`; the camera by `player_control::player_camera(world, slot) -> Option<CameraRef>` | Terry |

The units' other services are existing items of their owners, reached
through the units' services traits (no stand-in traits): 4d's dialog camera, pod camera (`ca/pod`
L1's `main_enter_pod_with_node_camera`, `main_release_pod`), cutscene
director, front end (replay), intro text, exploders (L5), egg effects
(`fx/egg`), appear effect; 4a's `kit::talk`, `kit::find`, `kit::audio`,
`kit::skeleton`, `kit::marker`, `kit::fade`, `expression`; 5a-1's door
library (`door::make_sliding`, `set_move_time`, `set_open_delay`,
`use_sound_preset`); 5a-5's jiggy (`func_800D1000`); 4b's flags, music,
HUD counter, segment test, map layers, the unaffected sound (`SoundWorld::play_sound_with_value`, `func_800C3FF0`);
4c's player API (`api_main_player.md`, `send_interrupt`,
`push_out_of_sphere`, `slot_of`).

### 0.4 Messages the group reads or sends (P2-18: the senders' names; P1-01, P1-03)

| Id | Name | Owner | Readers / senders in the group |
|---|---|---|---|
| 0x07, 0x08 | `door::messages::OPEN`, `door::messages::CLOSE` (main's module constants in `interactables::door::messages`) | main | Terry sends to the nest's doors |
| 0x0B | `SHOT_END` | 5a-1 | dragon, Terry, aftermath, rock (replies 4 or 3) |
| 0x0D | `Message::RELEASE_HELD` (the catalogue's; the collectibles registry sends it to the holder of a spawned collectible, here the dragon's jiggy; the catalogue wins, D-W5-12; replaces P1-03's module constant `FRAME_SUBJECT`) | main | dragon |
| 0x0E | `POD_NODE_REACHED` (P), global (P1-03; Q-5b6-8: the name fits) | 5b-2 | rock |
| 0x0F | `SKELETON_EXPLODED` | 4d L5 | fireball |
| 0x2E, 0x2F | `DIALOG_ENDED`, `DIALOG_STEP` (4a g3; P1-03, not `DIALOG_CUE`) | 4a g3 | dragon, Terry, storm, spitter |
| 0x31 | the module constant `terry::messages::TALK_REQUEST` (P1-03: 0x31 has no dialog meaning and no global; this group declares it as the receiver) | this group | Terry |
| 0x3D | `AFTER_LOOP` | 4a g2 | dragon, pod, Terry, storm, ball, spitter, aftermath |
| 0x3E, 0x3F, 0x40 | `TOUCHED`, `STRUCK`, `SHOT` | 4a g3 (Q-5b2-2) | dragon, pod, fireball, rock, Terry, ball, blob, breakable |
| 0x49 | `MAP_LOADED` (P1-02, 4a g2 N47; not `CUTSCENE_STEP`) | 4a g2 | aftermath |
| 0x52 | `Message::DIALOG_AIM_YOURSELF` (main's name; was `DIALOG_CAMERA`) | main | dragon |
| 0x54 | the module constant `dragon_brothers::egg_shot::messages::EGG_HIT` (P1-03; declared by the sender, P1-01) | this group | egg shot sends, dragon reads |
| 0x90 | `EXPLODED` (W4) | 4d L5 | fireball, rock, blob |
| 0x95 | `ACTIVATED` | existing | storm, ball, spitter |
| 0x96 | `PLAYER_DIED` (4d S5, W4; P1-03) | 4d S5 | dragon, Terry |
| 0x9F | `Message::PARTY_DEFEATED` (global, P1-03): **not yet in the catalogue** (PC_5b-6 M2); 5b-4's first unit adds it (D-W5-71), or the first 5b-6 unit integrated before it | 5b-4 | dragon, Terry |

Message 15 of the fireball is 0x0F; storm messages 0x12CF, 0x12D0 are
text ids of `DIALOG_ENDED`, not messages.

### 0.5 The group's questions

- **Q-5b6-1 (against 5-0's message table, P2-18). Message names.** 0x0D
  (the dragon frames a pod shot on the marker the reply pointer names;
  no sender found in the group) and 0x31 (Terry answers with a pod shot
  and a line) have no sender's name. 0x54 is sent and read inside the
  group (own, `EGG_HIT`). Recommendation: the senders' owners name 0x0D
  and 0x31; planned as provisional (§0.4).
  **Answered (2026-12-12, P1-03):** module constants by P1-01's rule
  (§0.4): `dragon_brothers::messages::FRAME_SUBJECT` (0x0D) and
  `terry::messages::TALK_REQUEST` (0x31), declared by the receivers
  while no sender is known, and `egg_shot::messages::EGG_HIT` (0x54).
  *Plan check 5b-6 (2026-12-22):* 0x0D is the catalogue's
  `RELEASE_HELD` on main (the registry's sender message, D-W5-35), so
  D-W5-12 applies: `Message::RELEASE_HELD` replaces `FRAME_SUBJECT`.
  0x31 and 0x54 are not in the catalogue and stay module constants.
- **Q-5b6-2 (L1, against stage F, 4a g2, 4b g2). Fields without a
  name:** actor +0x5E (a byte; Terry keeps his health there and shows it
  on the HUD), presentation +0x78 bit 8 (the brother; also set on the
  fireball, the egg shot and the platform by the map), behaviour +0x74
  bit 29 (the dragon's camera helpers test it; lifecycle bit 29 is
  `player_driven`, a different word), ids +0x6C bits 20..9 (the blob's
  `SHOT`), marker +0x14 (the egg shot sets its sprite model), marker
  +0x28 bit 10, cube prop +0x0A bits 7..3 (the egg shot's frame).
  Recommendation: the owners name them; planned as neutral accessors
  with the offsets in their doc, the brother as `is_ice()` over bit 8.
  **Answered (2026-12-12, P1-17):** one neutral accessor per field or
  bit range, named by position in 4a's flag table (all seven are in
  P1-17's merged list); the kinds wrap private views (`is_ice()`,
  Terry's `health`).
- **Q-5b6-3 (against the mapping and 5-0's registry, Q-5-7). Kind
  identities.** The mapping's guess about `bigterrysbits.c` (which entry
  point is which kind) does not match the descriptors: entry 0 is the
  entry door 0x461, entry 1 the breakable 0x365, entry 2 the exit door
  0x469 (`terry_parts.md` §6.1). The registry's rows follow the
  descriptors. Recommendation: the registry takes these; planned so.
  **Answered (2026-12-12, P2-34):** accepted: `bigterrysbits` by the
  descriptors (entries 0, 1, 2: 0x461, 0x365, 0x469); the mapping rows
  move with P4-05 at the porting.
- **Q-5b6-4 (against 4d L1). The node pod camera's names.** The dragon
  calls seven `nc/pod` entry points (G2) that the 4d interface plan does
  not list by name (L1's `pod_node_cam.md` plans them). Recommendation:
  L1's names; planned as `SpeakerCameraWorld` methods (plan check: main's
  `camera::pod` items, §0.3 G2), the rows say
  which entry point.
  **Answered (2026-12-12, P2-32):** as planned: L1 names the `_ncpod`
  entries (4d's block, part A's work item); the rows keep the entry
  points.
- **Q-5b6-5 (against 4a g1, g3). Kit entries without a 5-0 row** (G3).
  Recommendation: 4a's names where its plans have them (`kit::find`,
  `kit::joy`, `kit::chase`'s `find_nearest_chaser`, `kit::custom_hits`,
  `kit::util`); planned against those modules, the rows name the entry.
  **Answered (2026-12-12, P2-24):** the plans' names go into 4a's
  blocks as (P) (wave-4 change, part A's work item); 4a's names win
  where its plans have them.

The units' own questions continue the numbers: Q-5b6-6 (this plan),
-7 (`dragon_parts.md`), -8 (`storm.md`), -9, -10 (`terry.md`), -11
(`terry_parts.md`), -12 (`phlegm.md`).

## 1. Summary

The dragon in its arena (0x377; one kind, two brothers by the map). It
waits hidden until the player arrives, talks (the **talk steps**,
`TalkStep` +0x10), then fights in **rounds**: it raises its pods
(`pod_commands`), spits fireballs at the player, sweeps its breath; a
player's egg of the right element (fire on the ice brother, ice on the
fire brother) shot into a pod comes back as an egg shot that hits the
dragon (`EGG_HIT`). Health 6, or 12 in hard mode (lifecycle bit 19:
the other brother beaten, or the replay). The camera: the pod camera
with three presets cycled by the C buttons, the dialog camera, and the
return to the player. The end: the jiggy (0x3D), the flags, the replay's
exit. This plan has the kind, its states (`set_state` with 22 states),
the talk, the camera helpers, the turning.

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. `S` = the actor's state.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chdragonbrothers_entrypoint_0` | – | – | – | the descriptor (§6.1) |
| C2 | `func_80800000`; set-state | `pod_commands` | the same command into all four | – | commands 0 to 2 |
| C3 | `func_80800070`; first update | block, variant, brother, bit 19, `visible` | the director's running test first; `target_player` -1; variant − 50; brother from the map; ice → model with the animation kept; the 12 pod bytes cleared; `last_egg_type` 8, talk 4; not in a cutscene: both beaten → the jiggy by flag 0x1D2; this brother beaten → intro text, delete, return; replay → hard (ice only); else the other beaten → hard; health 12 / 6; seven fields cleared; the expression (speaker 0x75 / 0x76); cutscene → S1, return; `visible` cleared; phase flag 0x1D3 / 0x1D4 → S4 | – | each branch; replay on and off |
| C4 | `func_808003D8`; on remove | – | the expression's release | – | – |
| C5 | `func_808003F8`; pod | – | S in 7..13 | – | each S and one other |
| C6 | `func_80800438`; many | behaviour bit 29 | bit 29 set → `leave_pod` (`_ncpod_17`) of the player's camera (`player_control::player_camera`), bit 29 cleared | – | [D] the C's `int`; bit 29 both ways |
| C7 | `func_808004A4`; C26, C28 | camera | the anchor of the player, look rotation, yaw, `set_main_dynamic_position`, `set_main_dynamic_rotation`; mode 1 → `reset_main_camera` first | – | modes 0, 1 |
| C8 | `func_808005A4` | – | the preset's three values (ROM) | – | presets 0..2 (O6: result) |
| C9 | `func_8080063C`; C10 | camera yaw | the yaw gap, the player's velocity, remap | – | – |
| C10 | `func_808006C8`; update | camera fields, `camera_preset` | frame time; C9; the C buttons (`controller::hold_frames`, `shoulder_button_hold_frames`): preset + 1 wraps at 3, the sound (`SoundWorld::play_sound_with_pitch_and_volume`); C8; the pod's pose (`Pod::set_pose`, `_ncpod_8`) | – | presets 0..2 |
| C11 | `func_808008C8`; C26 | `DragonLocal` | the player's yaw, C8, `enter_pod` (`_ncpod_16`), C10, `update_main_camera_now` | – | – |
| C12 | `func_8080098C`; C17 | `camera` | by mode: pod (`enter_pod`, `set_pod_camera_kind`), speaker (dialog camera `_6`, `_8`), free (`set_dialog_side`, `set_dialog_shot`) | – | modes 0..2, [D] three words |
| C13 | `func_80800A80`; many | – | by `camera` (0, 2, 1): the pod's start or switch (`enter_pod`, `start_node_camera`) with the shot | – | subject `None` / marker (O4) |
| C14 | `func_80800B34`; C28 | behaviour bit 29 | `leave_pod` (`_ncpod_17`) as C6; restart → C11 | – | – |
| C15 | `func_80800B9C`; many | `control_locked` | lock / unlock the main player (`main_player_set_control_lock_at`, `set_main_player_control_lock`) | – | the third argument unread (O5) |
| C16 | `func_80800C08`; update | – | animation timer; frame parity; the breath bone's point (`kit::skeleton`); two particle scripts; the loop sound | **Draws** none | frame flag set and clear |
| C17 | `func_80800D20`; many | – | `dialog::start_dialog_without_choice` (`func_800C05B8`) with the brother's speaker | – | – |
| C18 | `func_80800D98`; many | `talk_step`, `target_player`, `platform_command`, `sweep_count` | talk 4 → leave; by step: 1 slot, replay unlock (`SessionWorld::unlock_frontend_entry`, `_gcfrontend_9`), the first-time flags (0x404/0x405 replaced), C17, C15, C13, C12, phase flags, music (`set_theme_phase`), … | – | steps 1, 3, 5, 6, 8, 11..17 and one other (`_ => {}`) |
| C19 | `func_8080110C`; C20 | – | the angle gap (`func_800F2094`) against limits | – | [D] the fourth argument unread (O5) |
| C20 | `func_808011C0`; set-state | `aim_yaw` | C19 | – | target or not |
| C21 | `func_808012B4`; many | many | §6.2 (leave, then enter) | – | each S of §6.2 and one other |
| C22 | `func_8080183C`; update | – | `set_collidable(false)`, by bit 19 and egg type the next S | – | – |
| C23 | `func_808018BC`; update | – | by bit 19 and egg type the next S | – | – |
| C24 | `func_80801924`; C29 | `health`, `hits_this_round`, `hit_once`, `pod_hits` | by S 8..13: health − 1, the HUD (`ui::show_counter`), S; else ignored | – | each S; health 1 → 0 |
| C25 | `func_80801A4C`; C26 C27 | `target_pitch` (turn speed) | frame time; accelerate towards `turn`, clamp ±75; yaw += | – | the clamp both ways |
| C26 | `func_80801C44`; update | yaw, `target_yaw` | the gap to the player's yaw + offset; C25 | – | – |
| C27 | `func_80801CEC`; update | – | C25 by the sweep (two gaps) | – | – |
| C28 | `func_80801D40`; message hook | many | §6.3 | – | each message of §6.3; default 0 |
| C29 | `func_80802534`; update | – | `main_player_stable` (`func_80090248`) and `main_player_can_talk` | – | [D] `int` |
| C30 | `func_80802574`; update | many | §6.2 | C16's | each S, `_ => {}` |
| C31 | `func_808034DC`; draw | – | mesh groups by lifecycle bit 20 (`set_part_selector`, `func_800DF744`), the standard draw | – | bit 20 both ways |

Exceptions: O6 at C8 (result), O5 at C15 and C19 (unread arguments). No
O7 exception.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| data block 0 (0x68) | game state | `Dragon` (T1) |
| data block 1 | game state | 4a g1's expression |
| local words 0..7 | game state | `DragonLocal` (T6, R-local) |
| `target_pitch` +0x50 | game state | the turn speed (4a's field, used as the C uses it: R-view) |
| the descriptor, animation table, presets, time lists, offsets, framings, particle scripts, sounds | initialised data | the descriptor; `DragonData` (T8) |

Offsets checked: pods +0x00..+0x0B (cleared as twelve bytes), health
+0x0C, talk +0x10, round +0x14, yaws +0x18, +0x1C, player +0x20,
camera +0x24..+0x4B, bytes +0x55..+0x64.

## 4. Types

Declarations: `workers/p5/g5b6/src/dragon_brothers/mod.rs` (compiled).

- **T1 `Dragon`** (`KindState`; fields and offsets in the file). Fixed:
  fields and types; names (p). `Default` is the zeroed block (R-zero).
- **T2 `PodCommand(u8)`** `LOWERED`, `RAISED`, `HIDDEN`; **T3
  `PlatformCommand(u8)`** `LOWERED`, `LOWER`, `RAISED`, `RAISE`; **T4
  `CameraMode(u8)`** `FREE`, `POD`, `SPEAKER` (5b-4's in a byte; O2).
- **T5 `TalkStep(i32)`** (O1; the porter names the steps).
- **T6 `DragonLocal`**, **T7 `CameraPreset`**, **T8 `DragonData`**,
  **T9 `DragonBrothersData`**, **T10 `DragonBrothersContent`**.
- Constants (p): `MAP_ICE` 0x12C, `MAP_FIRE` 0x12B, the flags 0x1D2 to
  0x1D8, 0x404 to 0x407, the jiggy 0x3D, the text ids 0x1296..0x12AF,
  0x12CA, 0x12CB, 0xCEB, the speakers 0x75, 0x76, the HUD items 0xF9,
  0xFA, the fireball 0x379, `KNOCK_BACK` (0x51).

## 5. Functions (ids F…)

`<W>` is `DragonBrothersWorld` (§0.1). Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chdragonbrothers_entrypoint_0` | `dragon_info`, `dragon_entry` | ported | C1 |
| F2 | `func_80800000` | `command_pods(world, actor, PodCommand)` | ported | C2 |
| F3 | `func_80800070` | `first_update` | ported | C3 |
| F4 | `func_808003D8` | `on_remove` | ported | C4 |
| F5 | `func_808003F8` | `pods_open(world, dragon) -> bool` | ported | C5 |
| F6 | `func_80800438` | `leave_pod_camera -> bool` (plan check: was `pod_camera_running`; C6) | ported | C6 |
| F7 | `func_808004A4` | `return_camera(world, actor, reset: bool)` | ported | C7 |
| F8 | `func_808005A4` | `camera_preset(world, preset) -> Vec3` | ported (O6) | C8 |
| F9 | `func_8080063C` | `camera_lead -> f32` | ported | C9 |
| F10 | `func_808006C8` | `update_pod_camera` | ported | C10 |
| F11 | `func_808008C8` | `start_pod_camera` | ported | C11 |
| F12 | `func_8080098C` | `set_camera_mode(world, actor, CameraMode, shot) -> i32` | ported | C12 |
| F13 | `func_80800A80` | `pod_shot(world, actor, shot, flags, Option<MarkerId>)` | ported | C13 |
| F14 | `func_80800B34` | `restart_pod_camera(world, actor, restart)` | ported | C14 |
| F15 | `func_80800B9C` | `set_player_locked(world, actor, locked)` | ported (O5) | C15 |
| F16 | `func_80800C08` | `breath_effects` | ported | C16 |
| F17 | `func_80800D20` | `say(world, actor, text, options)` | ported | C17 |
| F18 | `func_80800D98` | `talk_step` + `talk_fight_steps` | split (96 lines) | C18 |
| F19 | `func_8080110C` | `gap_class -> i32` | ported (O5) | C19 |
| F20 | `func_808011C0` | `aim_yaw(world, actor, use_target) -> f32` | ported | C20 |
| F21 | `func_808012B4` | `set_state` + `leave_state`, `enter_attack_state`, `enter_other_state` | split (152) | C21 |
| F22 | `func_8080183C` | `end_volley` | ported | C22 |
| F23 | `func_808018BC` | `end_sweep` | ported | C23 |
| F24 | `func_80801924` | `egg_hit(world, actor, egg)` | ported | C24 |
| F25 | `func_80801A4C` | `turn_by(world, actor, turn)` | ported | C25 |
| F26 | `func_80801C44` | `face_player(world, actor, offset)` | ported | C26 |
| F27 | `func_80801CEC` | `sweep_turn` | ported | C27 |
| F28 | `func_80801D40` | `on_message` + §6.3's six helpers | split (225) | C28 |
| F29 | `func_80802534` | `player_can_talk -> bool` | ported | C29 |
| F30 | `func_80802574` | `update` + §6.2's six helpers | split (330) | C30 |
| F31 | `func_808034DC` | `draw` | ported | C31 |

31 originals: 27 ported, 4 split.

## 6. The cut

### 6.1 The descriptor

| update | alt. | draw | remove | handlers | first update | spawn | message | blocks |
|---|---|---|---|---|---|---|---|---|
| F30 | `follow_path` | F31 | F4 | `Some(HandlersRef::CONTACT_ONLY)` | F3 | std | F28 | block 0 `Dragon`, block 1 the expression |

### 6.2 The update (F30) and the set-state (F21)

`update`: frame time, block; `watch_player` (from S 5 on, not died: the
player in the arena by transformation 0x10000, transformed or not;
during the fight states 7..14, 16..18: C6 → C11 or C7, the player's yaw
into the local); S 23 or not (the camera's frame); the first-time hint
by brother (`last_egg_type` 2 / 3, flags 0x406 / 0x407: lock, the hint,
the dialog's end); then the state's step: `talk_states` (S 3, 4, 23:
talk steps, `player_within_cylinder` and C29 start the talk),
`attack_states` (S 5..13: C26, the breath times `first_passed`, the
fireball's `AFTER_LOOP`, the timer, C22), `sweep_states` (S 14..19:
C27, C16, the sweep count against 2 or 4, C23), `end_states` (S 20,
22); last `update_hud_and_camera` (blink unless `blink_disabled`; C10;
`health_shown` → the HUD). Every helper ends its `match` with `_ => {}`.

`set_state`: the leaving switch on the old S (3, 4, 5, 6, 23, 15, 20,
21, 16, 17: lock, pods, music) in `leave_state`; the new S stored
(`play_animation`); entering: `enter_attack_state` (S 5, 6, 8..12: C2,
C20, `set_collidable`, the fireball's timer, the egg type in
presentation 23..20) and `enter_other_state` (S 2, 14..17, 19..23:
lock, talk steps, music, flags, the HUD). The order of the original's
calls is kept inside each helper.

### 6.3 The message hook (F28)

| Message | Helper | Reply |
|---|---|---|
| `PLAYER_DIED` | inline: `player_died`; replay → C17 (0xCEB) | 1; 0 outside the replay |
| `PARTY_DEFEATED` | inline: music 0, `health_shown` off, C6 → C7 | 1 |
| `AFTER_LOOP` | inline: the fireball at the rotated offset (`spawn_at_point`), its bit 19 and partner; the C writes through the result unchecked: `None` panics "dragon: fireball spawn failed", a guard never hit (P1-11 as for Q-5b2-12; §9) | 1 |
| `egg_shot::messages::EGG_HIT` | `egg_hit_message`: `eggs_at_pod` − 1 by the egg's variant; matching egg type → C24; else in S 8, 9, 10, 13 the hint once (flags 0x1D7 / 0x1D8) | 1 |
| `TOUCHED` | `touched`: `visible`, the toucher a player (marker kind 0), S 8..18, the player present, not in a busy state, noticeable → `send_interrupt(KNOCK_BACK)` | 1 |
| `DIALOG_ENDED` | `dialog_ended`: by text (0x1296..0x129D, 0x12A1..0x12A4, 7, 1, 2, 3, 6, 12, 13) the talk steps, the camera, the replay's exit | 1 |
| `DIALOG_STEP` (0x2F, P1-03) | `dialog_step`: step 1 outside the replay, the jiggy 0x3D not yet spawned (`is_spawned`, `func_800D0A9C`, P1-24; `dragonbrothers.c`:1245) → the jiggy at the point (turned ±4 when facing within 10, a random choice) | 1 |
| `RELEASE_HELD` (0x0D, the catalogue's; was `messages::FRAME_SUBJECT`) | inline: C13 (shot 0x16, flags 0x400, the reply pointer's marker) | 1 |
| `SHOT_END` | `shot_ended`: 0x1A → talk 8; 0x14 → replay exit or C14, C15, C7; 0x16 → S 0x16 | 4; others 3 |
| `DIALOG_AIM_YOURSELF` (0x52; was `DIALOG_CAMERA`) | `frame_dialog_camera`: S 15 / 19 the point ahead by the scale (650, 600) and the framing; else the third framing | 1 |

## 7. Idioms

- The block through `block_mut::<Dragon>` in short borrows (K5); the
  partners' blocks the same way.
- The 12 pod bytes as three arrays of four (the C's `[3][4]`).
- Random draws (`func_800DC298` in `DIALOG_STEP`) through
  `EngineWorld::rng_mut`, in the original's order.

## 8. Names

- N1 **round**: one raise of the pods to the end of the sweep;
  `hits_this_round`, `attack_rounds`.
- N2 **egg type**: presentation 23..20 of a pod or an egg shot (the
  player's egg id minus the first egg id); 2 hurts the ice brother, 3
  the fire brother.
- N3 **hard mode**: lifecycle bit 19.
- N17's phase is a `TalkStep`; N18's parts are the pods, platform,
  fireballs, egg shots.

## 9. For the specification and the adapter

- Stub results: `_glcutDll_entrypoint_20` both ways, the replay both
  ways, every flag both ways in C3 and C18.
- The C buttons through `EngineWorld`'s input; the preset wraps at 3.
- [D]: C6 and C29 are K&R `int`; the callers read the word.
- **DEVIATIONS row (P1-11 as for Q-5b2-12):** the fireball spawn of
  `AFTER_LOOP` (`dragonbrothers.c`:1113) panics on `None` where the
  console writes through null; unreachable while 0x379's descriptor has
  the standard constructor (`P1-11_CHECKS.md` §1). A guard never hit.

## 10. Considered and rejected

- **Two kinds for the brothers**: rejected; one descriptor, the map
  decides (O1).
- **`Motion` for the dragon's local**: rejected; the move steps never
  move it (R-local).
- **A `Brother` enum field in `Dragon`**: rejected; the bit is the
  actor's (presentation +0x78), read by the parts too (Q-5b6-2).

## 11. Open questions

- **Q-5b6-6 (this unit).** `set_state`'s entering switch has states 2
  and 22 that only store; S 1 (the cutscene) has no case. Kept as the C
  (`_ => {}`); no question to an owner, recorded for the reviewer.
  **Settled (2026-12-12, P3-12):** no decision asked; the states without
  a case are kept (`_ => {}`), as planned.

## 12. Checks

- [x] All 31 functions declared with their aliases (`cover.sh`).
- [x] `cargo check` passes.
- [ ] Not checked: the assembly of the K&R functions (C6, C29).
- [ ] Not checked: 4d L1's names of the node pod camera (Q-5b6-4; P2-32:
  L1 names them).

## Group report

### Per unit

| Unit | Planned | Ported | Split | Merged | Deferred | Dropped | O6/O7 exceptions | Questions | Compiled |
|---|---:|---:|---:|---:|---:|---:|---|---|---|
| `dragon_brothers` | 31 | 27 | 4 | 0 | 0 | 0 | O6 C8; O5 C15, C19 | Q-5b6-6 | yes |
| `dragon_parts` | 29 | 28 | 1 | 0 | 0 | 0 | none (O1 quirks kept) | Q-5b6-7 | yes |
| `storm` | 19 | 19 | 0 | 0 | 0 | 0 | O6 C9, C10, C13, C14 | Q-5b6-8 | yes |
| `terry` | 34 | 31 | 3 | 0 | 0 | 0 | O6 C7, C20, C27; O5 C6, C7 | Q-5b6-9, -10 | yes |
| `terry_parts` | 14 | 14 | 0 | 0 | 0 | 0 | O5 C3; O6 C10 | Q-5b6-11 | yes |
| `phlegm` | 16 | 16 | 0 | 0 | 0 | 0 | O6 C11 | Q-5b6-12 | yes |

143 functions: 135 ported, 8 split (the eight originals over 80 lines), none merged, deferred or dropped.
Not checked in any unit: the assembly of the K&R functions without
`return` (marked [D] in the rows) and the mapping's `asm_review` of the
pod's state 9 (`dragon_parts.md` Q-5b6-7).

### For the group

- **Shared types:** no `group.rs` on main (plan check: no base bundle,
  no stand-ins; the messages are the catalogue's, the module constants
  `egg_shot::messages` and `terry::messages`, P1-01; §0.1, §0.4), `PodCommand`, `PlatformCommand`, `CameraMode`
  (5b-4's in a byte), `TalkStep`, `Dragon`, `Terry`, `TerryCamera`.
- **Against interface plans:** Q-5b6-1 (5-0's messages), Q-5b6-2 (stage
  F, 4a g2, 4b g2: field names), Q-5b6-3 (the mapping, 5-0's registry),
  Q-5b6-4 (4d L1), Q-5b6-5 (4a's kit).
- **Consistency with 5b-1..5b-5:** 5b-3's projectiles (`Motion` with
  O3 views), 5b-4's group pattern and `CameraMode`, 5b-2's message
  names; no difference found that needs a question beyond these.
