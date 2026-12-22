# Plan: `actors::bosses::klungo` (from `ch/klungo.c`; decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Lifecycle bit 24 means "may be possessed"; its only reader is Bottles' revenge (Q-63-4). 6-3's porter renames `lifecycle_bit_24` / `set_lifecycle_bit_24` to `possessable` / `set_possessable` at every call site; until then the live name is used.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-5 (2026-12-22):** the names of §0 and of this plan are aligned to main at `3c78a01` (record `claude-workspace/wave5/coord/plancheck/PC_5b-5.md`, §4 lists each change old → new): the messages (`door::messages::{OPEN, CLOSE}`, `Message::DIALOG_AIM_YOURSELF` for 0x52, `Message::DIALOG_FRAME_SHOT` for 0x57), the flag views (§0.2), the demand rows G1–G5 (§0.3, now main's items or missing items), the callees' main items (§0.3 "Main's names"), the actor ids into `bt_game_content::actor_ids` (5-0 §4.3). Items still missing on main: PC_5b-5 §5. Order: this unit is ported after 5c-6's sub-game unit (`subsystems::minigame::sub_game`, not on main; D-W5-66) and after `klungo_parts.md`'s U4; PC_5b-5 §7. The check's questions are §11 Q-PC5-1, -2, -4, -6, answered provisionally (D-W5-65 to -67).

> **PROGRESS NOTE (group planner 5b-5; a resumed run starts here)**
>
> - **State (2026-11-21, done).** All five unit plans are written with
>   compiled declarations (`src/group.rs`, `klungo.rs`,
>   `klungo_parts.rs`, `mingy_jongo.rs`, `mingy_jongo_parts.rs`,
>   `grunty_fireball.rs`); §0 is written; the group report is the last
>   section of this file. Questions Q-5b5-1 to -18.
> - **Next:** nothing in scope.
> - **The cut into units** (145 functions, 5,526 lines by the mapping):
>
> | Unit (plan) | Rust modules | From | Functions |
> |---|---|---|---:|
> | `klungo.md` (this plan) | `bosses::klungo` | `ch/klungo.c` | 50 |
> | `klungo_parts.md` | `bosses::klungo::{doors, forcefield, leave, phial, spiral}` | `ch/klungo/{doors,forcefield,leave,phial,spiral}.c` | 37 |
> | `mingy_jongo.md` | `bosses::mingy_jongo` | `ch/evilmumbo.c` (target 1) | 25 |
> | `mingy_jongo_parts.md` | `bosses::mingy_jongo::{spell, arena_prop, flash}` | `ch/evilmumbo.c` (targets 2 to 4) | 20 |
> | `grunty_fireball.md` | `bosses::grunty::fireball` | `ch/grunty/fireball.c`, `fireballbig.c` | 13 |
>
> - **C read in full:** `klungo.c` (twice), `klungo/doors.c`,
>   `forcefield.c`, `leave.c`, `phial.c`, `spiral.c`, `evilmumbo.c`,
>   `grunty/fireball.c`, `grunty/fireballbig.c`.
> - **Documents read in full:** the three briefs (group, common part,
>   planner brief below its first `---`); `STAGE_F_RECORD.md`; 5-0's
>   `INTERFACE.md`; 5b-2's `REPORT.md`; 5b-3's `anemone.md`;
>   `PORTING_GUIDE.md` §3, §6–§8; `ARCHITECTURE.md` (family §4.3,
>   §4.12–§4.14 and the decision log); `VERIFICATION.md` §3–§4;
>   `REVIEW_CRITERIA.md` §4–§5; the mapping entries of the nine TUs;
>   4a's `INTERFACE.md` §4 tables; 4d L3's `camera.md`; 4d's
>   `INTERFACE.md` (the pod and dialog parts); 5c-6's `sub_game.md`;
>   5c-5's `jolly_roger.md` §0; `QUESTIONS_W4_W5.md` §D.
> - **Tools** (`workers/p5/g5b5/tools`, run as `wsl.exe -d ubuntu -- bash -l
>   workers/p5/g5b5/tools/<script>`
>   with `MSYS_NO_PATHCONV=1` from Git Bash): `fns.sh <tu>` (function
>   ranges and conversion lines; misses some K&R definitions),
>   `callees.txt` (the callees per TU), `sigs.py` → `sigs.txt` (signature
>   rows per callee), `pick.sh` (the rows of the callees matching
>   `re.txt`), `look.sh <alias…>` (the declarations with that alias in the
>   planners' crates), `check.sh` (cargo check).
> - **Answers applied (2026-12-12):** the catalog's answers
>   (`wave5/QUESTIONS_W5.md`) for all eighteen ids Q-5b5-1..18, in this
>   plan and the unit plans, and where they touch the group P1-11's spawn
>   guard (Q-5b2-12's reading) and P1-03's message table; the scratch
>   crate follows. **Open:** nothing of the group's own; waiting on
>   others: the owners' names for the (P) demands (4a, 4b, 4c: P2-24,
>   P2-26, P2-28), stage F's neutral accessors and the presentation bit 5
>   view (P1-17, P1-18), 4b's name for the `Motion` speed view (P2-08).

## 0. For the whole group (read with every plan of 5b-5)

### 0.1 The pattern

The group is 5-0's **bosses** family, three of them: Klungo's three
fights (with his arena parts), Mingy Jongo's fight (with his spell, the
arena props and the flash) and the fireballs of Grunty's fight (5b-4
plans Grunty; this group plans only her two fireballs). Each module is
one kind or a few kinds after 5-0's K2, with private hooks named by the
original's aliases (`hooks!` in the declarations). There is **no
library**; the shared code is 5c-5's `actors::npc::dialog_shot` (§0.5)
and 5c-6's sub game.

- **The data blocks** (R-block): Klungo, Mingy Jongo and the Klungo door
  keep a struct in data block 0 (`Klungo`, `MingyJongo`, 5a-1's `Door`);
  the two bosses keep 4a g1's expression in data block 1.
- **The local block**: a kind that moves keeps `Motion` (R-motion; the
  move steps of 4b read it whatever the kind) with O3 views of the words
  it uses otherwise (Klungo's jump); a kind that does not move keeps an
  own struct (R-local).
- **The sub game** (5c-6 T-S3, 0x18 bytes) lives in the boss's data block
  and is driven through 5c-6's entry points (`start`, `set_shot_set`,
  `set_view`, `frame_players`, `run_shot`, `close`, `show_intro`). The
  fights' camera shots come from the ROM row of the fight.
- **The states** are the territory bits 15..10 (5-0 K2) as
  `AnimationIndex` constants in `<module>::state`; each update and
  `enter_state` is a `match` that ends with a do-nothing arm (Q-5-9).
- **The ROM content** is `<Module>Data` in `Content::bosses` (K6); the
  declarations' `Bosses` holds one per module.

### 0.2 Flag views and fields this group names or needs (R-bit, L1)

| Where | Bits | View | Owner | Readers / writers in the group |
|---|---|---|---|---|
| territory +0x70 | 31..25 | `territory_group()` (stored plus one) | 4a | Klungo (the split's copy test; the volume search) |
| | 24 | main's `TerritoryFlags::alternates()` (read only; the setter `set_alternates` is missing on main: PC_5b-5 M3) | 4a | Klungo's first update sets it (Q-5b5-3) |
| | 15..10 | the state (`kind_state()`) | 5-0 | every kind |
| | 9..4 | `territory_volume()` (plus one) | 4a | Klungo's jump target |
| presentation +0x78 | 5 | main's `PresentationFlags::overlay_resident()` (D-W5-56); Klungo wraps it as the private view `placed_by_map()` (Q-PC5-6, D-W5-67) | 4a / stage F | Klungo's first update (Q-5b5-3) |
| territory +0x70 | 22 | no view on main: the neutral accessor `TerritoryFlags::territory_bit_22` / `set_territory_bit_22` (P1-17's list) is missing (PC_5b-5 M4) | 4a | Mingy Jongo sets it at the peel (Q-5b5-14) |
| presentation +0x78 | 23..20 | main's `PresentationFlags::kind_index()` / `set_kind_index` (D-W5-9) | 5-0 | Mingy's `parts_lost` |
| | 17..16 | `fading()` and the fade state | 4a g1 | the spell (not fading → counts its turning) |
| | 13..12, 11..9 | main's `PresentationFlags::blink_state()` / `set_blink_state` (13..12) and `blink_step()` / `set_blink_step` (11..9) | 4a | Mingy's disguise peel (direction, frame) (Q-5b5-14) |
| behaviour +0x74 | 30 | main's `BehaviourFlags::talk_latched()` / `set_talk_latched` (a framework bit: `kit::talk` reads it, D-W5-8) | 4a | Mingy's `talking` (Q-5b5-14) |
| | 29 | main's `BehaviourFlags::kind_behaviour_bit_29()` / `set_kind_behaviour_bit_29` (D-W5-9) | 4a | Mingy's `steps_sound` (Q-5b5-14) |
| | 3..0 | the draw mode: main's `BehaviourFlags::draw_mode()` and `draw::set_draw_mode` (`func_8010A85C`) | 4a g1 | Mingy (1, 2) |
| activity +0x7C | 12 | main's `ActivityFlags::drawn_this_frame()` / `set_drawn_this_frame` (the plans' "frame flag") | stage F | the phial's trail (sets it), the spiral, Mingy (reads) |
| | 14 | `active` (`set_active`) | F, 4a g1 | the doors |
| components +0x94 | 19..18 | the expression slot | 4a g1 | Klungo, Mingy Jongo, the spiral |
| ids +0x6C | 8..0 | the nine-bit neutral accessor (`kind_value`) | 5-0 | the spiral's shot phase (5c-5's D2), Mingy's peel count and spells left, the spell's light (nine bits kept, P1-13; Q-5b5-15), the big fireball's slot |
| lifecycle +0x64 | 20 | `kind_latch` (5-0) | 5-0 | Mingy `revealed`, the big fireball "stopped homing" |
| | 19 | `kind_latch_2()` (D1 of 5b-2; stage F's neutral accessor, P1-17) | 4a | Mingy `retry_flag` (read by the spell), the arena prop's pending one-shot |
| | 16 | `visible` | 4a g3 | Mingy, the arena prop |
| marker +0x24 | 31..22 | the marker's kind: main's `MarkerPacked::kind()` | stage F | the locked doors (0x331) |
| actor +0x3C | – | the partner (Q-5-5) | 5-0 | Mingy's spell, prop and flash (his marker) |
| actor +0x58, +0x9B | – | `timer` (T25), the alpha | 5-0, 4a g1 | every kind; Klungo writes the phial's timer; the forcefield scales the alpha for its draw |
| local +0x24 | – | `Motion::speed`'s word; an O3 view by bit pattern per kind (P2-08); main has no named view of the word (`Motion::speed` is an `f32`), so each kind keeps a private view through `f32::to_bits` / `from_bits` (Q-PC5-4, D-W5-67) | 4b (Q-5b1-2) | the phial's flight time (Klungo writes it), the fireballs' light id (Q-5b5-17) |

No `unknown_<offset>` byte of `Actor` is touched that the tables above do
not name (L1; checked against the callers' offsets in the five units).

### 0.3 Demand of the group (R-up)

| Item | Original | Owner | Planned as | Units |
|---|---|---|---|---|
| G1 | `func_800F4AF4`, `func_800F4B20` | 4c (facade row "–") | **on main:** `subsystems::camera::player_control::{force_camera, clear_forced_camera}`; the narrow services declare `force_camera(player: PlayerSlot, mode: u8)` and `clear_forced_camera(player: PlayerSlot)` as other kinds' services do (Q-5b5-4) | klungo, mingy_jongo |
| G2 | d11's camera target | 4a g3 (`kit::talk`) | `camera_target: Option<&Vec3>` in `kit::talk::start_dialog` (Q-5b5-11): **missing on main** (main takes `&Vec3` and passes `Some` on), PC_5b-5 M2 | klungo_parts (spiral) |
| G3 | `func_800BFA1C` | 4b | **on main:** `world::spatial::map_query::in_map_bounds` (`GeometryWorld::in_map_bounds(&Vec3) -> bool`) (Q-5b5-12: 4b's name wins) | klungo_parts (phial) |
| G4 | `func_80090178`, `_80090248`, `_80090708`, `_80090734`, `func_8008FA60`, `func_800F4CC0`, `_800F4CEC`, `func_800D2498`, `func_800C05B8`, `func_8008FB10`, the drone walk's `func_8008F8B0`…`F990` | 4c, 4d L4, 4b | **on main** (Q-5b5-13: the owners' names win): `main_player_has_transformation_in`, `main_player_stable`, `set_main_player_control_lock`, `main_player_set_control_lock_at`, `main_player_can_talk_on_button`, `ControlMaskStack::pop` / `push`, `ui::show_counter`, `dialog::start_dialog_without_choice`, `main_player_push_out_of_cylinder`, `main_player_reset_drone_walk` … `main_player_walk_to` (`mingy_jongo.md` §5 lists each) | mingy_jongo |
| G5 | behaviour 29, presentation 13..9, territory 22 | 4a's flag table (P1-17; wave-4 change) | on main: `kind_behaviour_bit_29`, `blink_state`, `blink_step`; **missing:** territory bit 22 (PC_5b-5 M4); private names here (Q-5b5-14) | mingy_jongo |
| D1 | lifecycle bit 19 | 4a's flag table (P1-17) | 5b-2's D1: `kind_latch_2()` | mingy_jongo, mingy_jongo_parts |

The units' other services are existing items of their owners, reached
through stand-in traits in the declarations (no new demand): 4d L9's
`keep_out_of_sphere` (`DeflectWorld`), 4a g1's fade, audio and
expression kits, 4a g3's route, find, marker, skeleton and talk kits,
4b's move steps (`PhysicsWorld`), the progress flags (`ProgressWorld`),
the session's replay entries (`SessionWorld`), 4d L1's pod and player
camera, 4d L3's dialog camera, 4d L4's intro text, 4d L5's exploder,
4d L2's cutscenes, 5c-6's sub game, 5a-1's door library.

**Main's names (plan check 5b-5).** Where §2 and §6 of the five plans
describe a callee in words or by an old stand-in name, the port calls
main's item: "in a cutscene" → `ending_cutscene_runs`
(`_glcutDll_entrypoint_20`); "replay" / "no replay" →
`SessionWorld::in_replay_mode` (`func_800D395C`); the replay entries →
`SessionWorld::{unlock_frontend_entry, leave_replay_entry,
restart_replay_entry}` (`_gcfrontend_entrypoint_9`, `_10`, `_11`);
"target class n" / "class n" → `markers::set_draw_layer` (`func_8010A800`,
a `DrawLayer`); "target classes 0x40" → `draw::set_target_classes`
(`func_8010A828`); the drone walk → the drone's methods
`reset_walk`, `set_pass_through`, `set_on_arrival`, `walk_to`
(`actors::player::state_machine::drone`; the main player's
`main_player_*` forms for Mingy) with the arrival callback main's
`player_sense::forward_player_notice` (`func_8010D5DC`); the deferred
bouncing reward → `DeferredCalls::push` with `deferred::spawn_bouncing`
(`_chbaddiesetup_entrypoint_5`, `_10`); the territory volumes →
`ZoneBounds::{territory_volume_at, open_territory_group_at,
territory_volume_count, territory_volume}`; the marker's bounds →
`markers::bounds` (`func_800EC75C`); a positional one-shot with a
delay → `cutscene::play_positional_sound_later` (`func_800C9C70`); the
light list → `bt_render::lighting::light_list` through the services
(as `subsystems::effects::lights::LightServices` names the methods).
Actor ids that another kind spawns, sends to or searches for are
constants in `bt_game_content::actor_ids` (5-0 §4.3), added by the unit
that ports the first user.

### 0.4 Messages the group reads or sends (P2-18: the senders' names; P1-01, P1-03)

| Id | Name | Owner | Readers (r) / senders (s) |
|---|---|---|---|
| 0x07, 0x08 | `door::messages::OPEN`, `door::messages::CLOSE` (5a-1's module constants on main; `door::OPEN` is an animation state) | 5a-1 (`door`) | Klungo (s), his doors (r) |
| 0x0A | no global name (P1-01, P1-03): Klungo's module constant `klungo::messages::COPY_GONE`; the fireballs import 5b-4's `hag1::messages::CAST` (their sender is Grunty) | this group / 5b-4 | Klungo (s, r: to and from his own kind), the fireballs (r) (Q-5b5-1) |
| 0x0B | `SHOT_END` | 5a-1 | Klungo, the spiral, Mingy Jongo, the arena prop (r; replies 4 or 3) |
| 0x1C | `VISIBILITY_QUERY` (global, P1-03; **not yet in the catalogue on main**: its first ported user adds it, PC_5b-5 M5) | 5b-3 (Q-5b3-1) | Mingy's spell (replies 2 or 1) |
| 0x1F | `PRE_DRAW` | 4a g1 | Klungo, the spiral, Mingy Jongo, the spell, the flash |
| 0x29, 0x2A | `RESOURCES_ACQUIRED`, `RESOURCES_RELEASED` | 4a | Klungo, the spiral |
| 0x2C | `OWNER_GONE` (4d T3, W4) stays global; Klungo's meaning is the module constant `klungo::messages::PHASE_OVER` (P1-01, P1-03) | 4d / this group | Klungo (s to his copies and the forcefield; r), the forcefield (r) (Q-5b5-1) |
| 0x2E | `DIALOG_ENDED` | 4a g3 | Klungo, the spiral, Mingy Jongo |
| 0x32 | `PLAYER_NOTICE` | 4a g3 | Klungo, Mingy Jongo |
| 0x3D | `AFTER_LOOP` | 4a g2 | Klungo, Mingy Jongo |
| 0x3F | `STRUCK` | 4a g3 | the Klungo doors |
| 0x40 | `SHOT` | 4a g3 | Klungo, the phial, Mingy Jongo, the spell, the fireballs |
| 0x4F | `DISMISS` (W4, P1-03) | 4d L9 | Klungo (s), the phial trail (r) |
| 0x52 | `Message::DIALOG_AIM_YOURSELF` (the catalogue's name) | 4d L3 | Klungo, Mingy Jongo |
| 0x57 | `Message::DIALOG_FRAME_SHOT` (the catalogue's name; 5c-5's `DIALOG_SHOT` is this message) | 5c-5 | Klungo, the spiral, Mingy Jongo |
| 0x90 | `EXPLODED` (W4) | 4d L5 | Mingy Jongo |
| 0x95 | `ACTIVATED` | existing | Klungo, the doors, leave, the fireballs |
| 0x96 | `PLAYER_DIED` (4d S5, W4; P1-03) | 4d S5 | Klungo, Mingy Jongo |
| 0x9B | `DROP_TO` (global, P1-03; **not yet in the catalogue on main**: its first ported user adds it, PC_5b-5 M5) | 5b-4 (Q-5b4-1) | the big fireball |
| 0x9F | `PARTY_DEFEATED` (global, P1-03; **not yet in the catalogue on main**: its first ported user adds it, PC_5b-5 M5) | 5b-4 (Q-5b4-1) | Klungo, Mingy Jongo |

### 0.5 The shared helper: 5c-5's `dialog_shot`

The spiral's four shot helpers are the copies 5c-5 merges into
`actors::npc::dialog_shot` (the phase in the nine id bits, no arm for
phase 3): thin wrappers in `klungo::spiral` with the aliases, after
Q-5c5-1. Mingy Jongo's camera helpers are **not** such copies (a fourth
camera mode, the forced player camera, and other pod calls): they stay
his own (REVIEW §5, "copies that differ"; Q-5b5-2, answered by P1-04:
the spiral merges into 5c-5's helper as 5c-5 plans it, with P1-04's
two added parameters; Mingy's helpers stay his). The
declarations carry a stand-in of 5c-5's items (`group::dialog_shot`).

### 0.6 The group's questions

- **Q-5b5-1 (against 5b-4's Q-5b4-1, 5b-2's and 5a-2's names, 4d T3).
  Two message ids carry a second meaning inside Klungo's fight.** 0x0A
  is Klungo's "a copy is gone" between his own actors (argument 0), while
  5b-4 names it `CAST` (Grunty to her spell), 5b-2 `PROJECTILE_LANDED`
  and 5a-2 `MUMBO_CAST`; 0x2C ends a potion's phase (to the copies and
  the forcefield) where 4d T3 names it `OWNER_GONE`. The framework only
  passes the number. Options: (a) one name per id, chosen by the author,
  every reader using it; (b) a private alias per meaning
  (`klungo::COPY_GONE = 0x0A`) next to the shared name. Recommendation
  (b) until the author settles (a); planned so (`group::messages`).
  **Answered (2026-12-12, P1-01):** P1-01's rule 2: Klungo's meanings
  are module constants for good, `klungo::messages::COPY_GONE` (0x0A)
  and `klungo::messages::PHASE_OVER` (0x2C), declared by Klungo's module
  (the sender); `OWNER_GONE` stays the global name of 0x2C (4d T3's), and
  0x0A has no global name.
- **Q-5b5-2 (joins Q-5c5-1). The spiral's shot helpers merge into
  5c-5's `dialog_shot`; Mingy Jongo's do not** (§0.5): a fourth camera
  mode (the forced player camera), the pod owner 3, and his
  `DIALOG_SHOT` replies 1 whether the camera takes or not (5c-5's
  answer replies 2 then). Recommendation: as 5c-5 decides for its own
  copies; Mingy's stay separate.
  **Answered (2026-12-12, P1-04):** (a) one R-param helper in 5c-5's
  `actors::npc::dialog_shot`; Klungo's spiral merges into it, Mingy
  Jongo's helpers stay his.
- **Q-5b5-3 (joins Q-5b1-5, against 4a §4.2 and stage F). Presentation
  bit 5 has a third reader, and territory bit 24 a second writer.**
  Klungo's first update sets up the fight (route, markers, retry) only
  when presentation bit 5 is set; the copies he spawns (`spawn_at_actor`)
  run the same first update and skip it, so the bit reads here as
  "placed by the map". It then sets territory bit 24, which stage F
  names `alternates` (the vertex-instance double buffer). Recommendation:
  the 4a plan check settles both bits with Q-5b1-5; planned with the
  views as named (`placed_by_map()` as a private reading of bit 5 next
  to 4a's name, `set_alternates(true)`).
  **Answered (2026-12-12, P1-18):** decided in the 4a plan check with
  Q-5b1-5: stage F keeps presentation bit 5's value and names a neutral
  view, which Klungo wraps as `placed_by_map()`; territory bit 24
  (`alternates`) goes into P1-17's list of neutral accessors.
- **Q-5b5-4 (demand against 4c's main-player facade). `func_800F4AF4`
  and `func_800F4B20` have a row without a name** in 4c's table.
  Klungo and Mingy Jongo force the player's camera into mode 20 and
  clear it again. Planned as `force_camera(player, mode)` and
  `clear_forced_camera(player)` (provisional); 4c names them.
  **Answered (2026-12-12, P2-28):** as planned: the names go into 4c's
  block as (P) (wave-4 change, part A's work item); 4c's names win.
- **Q-5b5-5 ([D] for the porter). Functions without a return value
  whose result a caller uses, and float arguments passed as integer bit
  patterns** (K&R definitions). Klungo: F11 (its reply is whatever the
  sub game's call left in the register), F22, F23, F40, F8; the float
  arguments of F12 (`turn_yaw`), F26 (the shake) and the dialog camera's
  scale in F7. Mingy Jongo and the fireballs: per their plans. The
  porter checks each against the assembly (`[D]`, VERIFICATION §3) and
  states the value in DEVIATIONS. Planned: the reply of F11 is 5c-6's
  `show_intro` result passed on; the floats are the floats the bit
  patterns encode.
  **Answered (2026-12-12, P2-10):** as planned, [D]: the porter reads
  the assembly in `oracle_build/us`; a missing return returns the
  callee's result; float bit patterns become `f32`; extra arguments a
  callee does not declare are dropped.

The units' own questions continue the numbers: Q-5b5-6 to -9
(klungo), -10 to -12 (klungo_parts), -13, -14, -16 (mingy_jongo), -15
(mingy_jongo_parts), -17, -18 (grunty_fireball).

## 1. Summary

Klungo, Grunty's minion, is a boss with three fights on three maps (a
ROM row per fight: the map, the flags, the replay entry, the model, ten
camera shots, the potion's timings, the speed, the lines and colours).

- **Arrival.** Placed by the map, he waits (or waits above and falls
  in), greets the player (the main player walks to the start prop by the
  drone facades), closes the arena doors, shows the fight's intro text
  and talks. On a retry he starts with the potion.
- **The cycle.** He drinks a potion chosen per fight (`choose_potion`;
  in replay mode by the fights done): **growth** (he grows and jumps at
  the player's predicted position), **invisibility** (he fades and walks
  the route, flickering), or **split** (he walks to room, splits into
  copies that walk the route; the copy struck last decides). Hit, he
  recovers and throws phials from inside his forcefield (3, 5, 7 by the
  hits; endless after flag 0x685), then drinks again.
- **Defeat.** At the third hit he collapses, opens the doors, says his
  last words and leaves along a path; on leaving the replay entry is
  left, or after the third fight the Cauldron Keep cutscene starts.

One K2 module, kind 0x41E (actor id 0xB3 in the descriptor), with its
copies being the same kind (`is_copy`).

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. `row` is the fight's ROM row.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chklungo_entrypoint_0` | – | – | – | the descriptor (§6.1) |
| C2 | `func_8080000C`; first update | block 0, speed, territory bit 24 | §6.2 (`set_up_fight`, `begin_encounter`) | **Draw:** none | presentation bit 5 (Q-5b5-3) |
| C3 | `func_808002D0`; update | block 0, motion, position, yaw, timer | `step_timer(potion_timer)`; C17; the states (§6.3); C41; the expression's look pause (not animation 0x264) and update | per state (§6.3) | all 64 states; 25, 30 and the unnamed do nothing |
| C4 | `func_8080101C`; alternative update | – | `follow_path`, C45, C14; at the path's end: C22, then replay → `leave_replay_entry`, else fight 2 → `start_cutscene(0x15D, 0x5B)`; delete; the expression update | – | – |
| C5 | `func_808010E0`; C7 (`PRE_DRAW`) | throw step, state, alpha | `standard_pre_draw`; part selector 3 by the state; the env colour with the alpha on a copy | – | – |
| C6 | `func_808011B4`; draw | state | frustum test off in 13, 21, 22; `draw_with_hook` (the message pre-draw) | – | – |
| C7 | `func_80801220`; message | block 0 | §6.4 | – | default reply 0, handled 1 |
| C8 | `func_8080162C`; on remove | – | C38; C22; not a copy → `release_expression(slot 1)` | – | **[D]** (no return; Q-5b5-5) |
| C9 | `func_80801680`; C7 (`SHOT`) | state, `is_copy` | §6.4 | – | the argument is unread (not ported) |
| C10 | `func_80801744`; C7 (`DIALOG_ENDED`) | state, lines | §6.4 | – | the two halves of the argument |
| C11 | `func_80801848`; C7 (`DIALOG_FRAME_SHOT`) | sub game | `show_intro(sub game, text, argument)` | – | **[D]**: the reply is `show_intro`'s result (Q-5b5-5) |
| C12 | `func_80801888`; update | yaw | `turn_yaw(0.15, 4.0, 200.0)` | – | **[D]** float bit patterns; returns the call's result |
| C13 | `func_808018D4` | yaw | yaw := `yaw_towards(origin)` | – | – |
| C14 | `func_80801910` | – | `keep_out_of_sphere(position, scale·100, scale·130, mask 2)` | – | – |
| C15 | `func_80801964`; everywhere | animation, block 0, timer, motion, handlers | `play_animation`; C40; per state (§6.5); `set_handlers_enabled(enable)`; when asked C39 | – | recursion 6 → 9, 28 → 27 (kept) |
| C16 | `func_808020F0` | fade step, wait, alpha | step 0 → alpha 255; 2 → wait by fight (`next_float_in`); 4 → wait 1.5..2 | – | fight outside 0..2 leaves the wait (O4) |
| C17 | `func_8080220C`; C3 | fade step, wait | §6.3 (the fade cycle) | – | the step read unsigned; others nothing |
| C18 | `func_8080231C` | alpha | alpha − dt·speed, clamped at the target; `set_alpha_and_stop_fade` | – | **the alpha's conversion to an integer** (truncation); returns reached |
| C19 | `func_808023A4` | alpha | as C18 upwards | – | as C18 |
| C20 | `func_8080242C` | – | `current_map`; the rows' maps | – | −1 when no row (O4); `fight_row` with −1 panics "klungo: no fight row for this map" (P1-12, a glitch candidate; Q-5b5-6) |
| C21 | `func_80802480`; C7 | – | the row's ten shot ids | – | `Option<usize>` for −1 (O6) |
| C22 | `func_80802558` | sub game | `close` | – | **[D]** (no return) |
| C23 | `func_80802588` | sub game | `frame_players(shot, argument, 0)` | – | **[D]** (no return) |
| C24 | `func_808025CC` | sub game | `run_shot(row shot[index])` | – | index 0..9 |
| C25 | `func_80802634` | – | the two drinking cues (`play_one_shot_at_any`) | – | **[D]** (no return; result unused) |
| C26 | `func_808026CC` | – | the step frames passed → `start_shake` | – | **[D]** float bit patterns |
| C27 | `func_80802798`; 29 | – | first passed → `DeferredCalls::push` of the bouncing reward (5 words; `deferred::spawn_bouncing`) | – | – |
| C28 | `func_80802864`; 11 | growth source | no source → `new_one_shot`; then the source's pitch and volume by the timer | – | – |
| C29 | `func_808028E8`, `func_80802914` | – | `play_one_shot_at(…, time 0)` | – | **merged** (one function, the sound a parameter) |
| C30 | `func_80802940`; 3 | – | the landing sound, C31, `start_shake` | – | – |
| C31 | `func_8080299C` | – | eight dust particles in a ring, colour from the row | – | the RNG draws per particle in order |
| C32 | `func_80802B10`; 13 | – | first passed → C30's parts (stomp) | – | – |
| C33 | `func_80802B84`; C7 (`AFTER_LOOP`) | block 0, the spawned actors | §6.6 | – | spawn results unchecked by the C: `None` panics with a unique message per site (P1-11 as for Q-5b2-12, §6.6, §9) |
| C34 | `func_80802DF4` | the flag field 0x315 | §6.7 | – | no slot: the variant stays 0, reproduced (P1-13; Q-5b5-7) |
| C35 | `func_80802F30` | – | the vanish one-shot | – | – |
| C36 | `func_80802F58`; C17 | `said_vanish_line` | the faded one-shot; no dialog active and not yet said → `say(0x1630)` | – | – |
| C37 | `func_80802FCC` | growth source | `stop_source` | – | – |
| C38 | `func_80803000` | `camera_held` | `force_camera(main, 20)`; held := 1; C41 | – | – |
| C39 | `func_8080305C`; C15 | `camera_held` | held → `clear_forced_camera(main)`, held := 0 | – | **[D]** (no return) |
| C40 | `func_808030A4`; C3 | `camera_held` | held: dynamic mode ≠ 20 → held := 0; else `set_player_camera_target(main, position + 400 up, 0)`, `set_sway_reference` | – | – |
| C41 | `func_80803158` | – | `start_dialog(marker, text, options, position + 1, 0xAB)` | – | returns the dialog's result |
| C42 | `func_8080318C`; 17, 23 | duration | `set_duration(entry_duration · 300 / speed)` | – | speed 0 gives an infinite duration (as the C) |
| C43 | `func_808031E4` | – | 400 · speed / 300 | – | – |
| C44 | `func_80803208` | – | `play_footsteps(frames)` | – | – |
| C45 | `func_8080322C`; C15 (13) | jump target | §6.8 | – | – |
| C46 | `func_80803304` | – | `segment_hit` ±500 around the point | – | `Option<f32>` (O6) |
| C47 | `func_80803390` | – | the territory group's volumes; nearest by distance | – | `None` for a group without volumes (O6) |
| C48 | `func_80803464` | – | the point moved towards the volume by its distance | – | the first parameter is unread; **stop** when C47 gave none: panics "klungo: no territory volume for the jump" (O9, P1-12, a glitch candidate; Q-5b5-8) |
| C49 | `func_808034CC`; 19, 28 | – | both sides (±90° by 150) inside a territory volume | – | – |

Exceptions: O6 on C21, C46, C47 (`Option` for the C's sentinel); O7 on
C29 (merged); O9 on C48; [D] on C8, C11, C12, C22, C23, C25, C26, C39.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| data block 0 (0xA0 bytes) | game state | `Klungo` (T1, R-block) |
| data block 1 | game state | 4a g1's expression (slot 1, model 0xAB) |
| the local block (+0x18..+0x38) | game state | `Motion` (R-motion; T2's views) |
| actor `timer` (+0x58), yaw, target yaw, scale | game state | the framework's fields |
| territory bit 24, presentation bit 5 | game state | §0.2 (Q-5b5-3) |
| `D_808038A0` (3 rows of 0x84) | initialised data | `KlungoData::fights: [FightRow; 3]` (T3) |
| `D_80803A3C` (view and framing) | initialised data | `KlungoData::dialog_view` |
| the potion byte table, the replay-slot table `D_80803D04` | initialised data | `potion_by_variant`, `variant_by_replay_slot` |
| the sound rows, the footstep frames, the first-passed times, the dust emitter script | initialised data | `KlungoSounds` (T6) and fields of `KlungoData` (the porter adds the frames and times) |
| the descriptor `D_80803B6C` | initialised data | `klungo_info` |

## 4. Types

Declarations: `workers/p5/g5b5/src/klungo.rs` (compiled).

- **T1 `Klungo`** (data block 0, R-block, `Default` zero): `volley_size`
  (+0, written only), `throws_left` (+2; **wraps**: decremented without
  floor, `wrapping_sub`), `hits` (+4), `throw_step: ThrowStep` (+6),
  `fight: i16` (+8, O4), `potion_timer` (+0xC), `potion: Potion` (+0x10),
  `defeated: bool` (+0x12, O1), `fade_wait` (+0x14), `fade: FadeStep`
  (+0x18), `is_copy` (+0x1A, O1), `copies_left` (+0x1C), `copy_on_left`
  (+0x1E, O1: toggled), `leaving_frames` (+0x20, **wraps**), the four
  once-flags (+0x22..+0x28, O1), `music_on_activation` (+0x2A),
  `exit_path`, `exit_start` (+0x2C, +0x30), `home_y` (+0x3C),
  `drops_in`, `retry`, `forcefield_out`, `camera_held` (+0x40..+0x46,
  O1), `growth_sound: Option<SourceId>` (+0x48, O4), `potion_shot_done`
  (+0x49, O1), `exit_prop`, `start_prop` (+0x4C, +0x64, 4a's
  `FoundProp`), `route: SteerResult` (+0x7C), `sub_game: SubGame`
  (+0x88). The halfword flags are `bool` (O1: each written 0/1 and
  tested only).
- **T2** `KlungoMotion` views over `Motion` (O3): `jump_target` (the
  anchor), `jump_start` (the velocity's storage). The C stores the
  jump's start where the velocity steps keep the velocity; no step of
  states 12–13 moves by velocity, so the view is safe (§7).
- **T3 `FightRow`**, **T4 `FightShot`**, **T5 `KlungoData`**, **T6
  `KlungoSounds`**: the ROM's layout by meaning (R-1.10: no values).
- **T7** `ThrowStep` (O2: passed on as a part selector), `Potion` (O2:
  a byte of the ROM table; 0 when C34 finds no slot), `FadeStep` (O2;
  read unsigned, other values do nothing), `AfterLoop` (O2: the
  message argument).
- **T8** `state::*` (35 constants, §8); the actor ids (0x41E Klungo,
  0x41F/0x420 the doors, 0x421 the forcefield, 0x422 the phial, 0x423
  the phial's trail) are constants in `bt_game_content::actor_ids`
  (5-0 §4.3: spawned, sent to or searched by another kind), added by
  this unit.

## 5. Functions (ids F…)

`<W>` is the narrow `KlungoServices: ActorWorld + ContentWorld` (5-0
§3.5, amendment 2026-12-20; rule 19a for direct calls); what it reaches
is the stand-ins' list `BossWorld` + `SessionWorld` + `PhysicsWorld` +
`DeflectWorld` (`BossWorld` was a planner's stand-in, not a main
trait). Fixed unless (p). F*n* has the contract row C*n*.

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chklungo_entrypoint_0` | `klungo_info` (and `klungo_entry`) | ported | C1 |
| F2 | `func_8080000C` | `first_update` | ported (helpers §6.2) | C2 |
| F3 | `func_808002D0` | `update` | ported (helpers §6.3) | C3 |
| F4 | `func_8080101C` | `leave_along_path` | ported | C4 |
| F5 | `func_808010E0` | `prepare_draw` | ported | C5 |
| F6 | `func_808011B4` | `draw(world, actor, list)` | ported | C6 |
| F7 | `func_80801220` | `on_message(world, actor, message, argument) -> i32` | ported | C7 |
| F8 | `func_8080162C` | `on_remove` | ported | C8 |
| F9 | `func_80801680` | `shot` | ported | C9 |
| F10 | `func_80801744` | `dialog_ended(world, actor, dialog: i16, answer: i16)` | ported | C10 |
| F11 | `func_80801848` | `answer_dialog_shot(world, actor, shot: Shot) -> i32` | ported | C11 |
| F12 | `func_80801888` | `face_player -> bool` | ported | C12 |
| F13 | `func_808018D4` | `face_centre` | ported | C13 |
| F14 | `func_80801910` | `push_players_away` | ported | C14 |
| F15 | `func_80801964` | `enter_state(world, actor, state)` | ported (helpers §6.5) | C15 |
| F16 | `func_808020F0` | `set_fade_step(world, actor, FadeStep)` | ported | C16 |
| F17 | `func_8080220C` | `update_fade` | ported | C17 |
| F18 | `func_8080231C` | `fade_down_to(world, actor, target, speed) -> bool` | ported | C18 |
| F19 | `func_808023A4` | `fade_up_to` | ported | C19 |
| F20 | `func_8080242C` | `fight_of_map(world) -> i16` | ported | C20 |
| F21 | `func_80802480` | `shot_index(world, actor, shot: u32) -> Option<usize>` | ported | C21 |
| F22 | `func_80802558` | `close_camera` | ported | C22 |
| F23 | `func_80802588` | `frame_players(world, actor, shot, argument)` | ported | C23 |
| F24 | `func_808025CC` | `run_fight_shot(world, actor, index)` | ported | C24 |
| F25 | `func_80802634` | `drinking_sounds` | ported | C25 |
| F26 | `func_808026CC` | `footstep_shake` | ported | C26 |
| F27 | `func_80802798` | `collapse_effects` | ported | C27 |
| F28 | `func_80802864` | `growth_sound` | ported | C28 |
| F29 | `func_808028E8`, `func_80802914` | `cue_at_start(world, actor, sound)` | **merged** (2 aliases) | C29 |
| F30 | `func_80802940` | `landing_effects` | ported | C30 |
| F31 | `func_8080299C` | `dust_ring` | ported | C31 |
| F32 | `func_80802B10` | `stomp_effects` | ported | C32 |
| F33 | `func_80802B84` | `after_loop(world, actor, AfterLoop)` | ported (helpers §6.6) | C33 |
| F34 | `func_80802DF4` | `choose_potion -> Potion` | ported | C34 |
| F35 | `func_80802F30` | `vanish_sound` | ported | C35 |
| F36 | `func_80802F58` | `vanished_cue` | ported | C36 |
| F37 | `func_80802FCC` | `stop_growth_sound` | ported | C37 |
| F38 | `func_80803000` | `hold_camera` | ported | C38 |
| F39 | `func_8080305C` | `release_camera` | ported | C39 |
| F40 | `func_808030A4` | `track_camera` | ported | C40 |
| F41 | `func_80803158` | `say(world, actor, text, options) -> u32` | ported | C41 |
| F42 | `func_8080318C` | `set_walk_speed` | ported | C42 |
| F43 | `func_808031E4` | `route_distance(&Motion) -> f32` | ported | C43 |
| F44 | `func_80803208` | `footsteps` | ported | C44 |
| F45 | `func_8080322C` | `choose_jump_target(world, actor, side: f32)` | ported | C45 |
| F46 | `func_80803304` | `floor_height_at(world, actor, point) -> Option<f32>` | ported | C46 |
| F47 | `func_80803390` | `nearest_territory_point(world, actor, point) -> Option<usize>` | ported | C47 |
| F48 | `func_80803464` | `towards(point, distance, target) -> Vec3` | ported | C48 |
| F49 | `func_808034CC` | `room_to_split -> bool` | ported | C49 |

50 originals: 49 functions (F29 merges two); none deferred or dropped.
The helpers of §6 are cut (p).

## 6. The cut

One file `actors/bosses/klungo.rs` (about 900 lines of Rust expected),
the helpers in a private `helpers` module of it.

### 6.1 The descriptor

update F3, alternative update F4, draw F6, on remove F8, the framework's
handlers (`func_80108ED0`), first update F2, the framework's spawn
(`func_80107C2C`), message F7; data blocks 0 (`Klungo`) and 1 (the
expression); the actor ids of the descriptor.

### 6.2 The first update (F2)

1. Block 0's fight := F20. The fight's defeat flag (0x318 + fight) set
   → delete, end. In a cutscene (`ending_cutscene_runs`) → model 0x90C, enter
   `IN_CUTSCENE`, end.
2. **`set_up_fight`** (p): handlers off; `SteerResult::reset` at the
   position; the sub game `start`, `set_view(dialog_view)`,
   `set_shot_set(0xC)`; F16(SHOWN); speed := row speed; throws 1, hits
   0, volley := throws; potion := F34; `taunted` := fight ≠ 0.
3. **`begin_encounter`** (p), only when presentation bit 5 is set
   (Q-5b5-3): territory bit 24 := 1; the exit path and its start
   (`find_path_at_node_prop(0x3A1)`), the exit and start props
   (`props_of_id`). Then the first of: the row's retry flag set → the
   retry (music flag, main player forced to state 1, placed at the start
   prop, walk stopped, camera behind, F23(2, 1), F41(row retry line,
   0xE), enter `TALKING`, `retry` := 1); replay active (`in_replay_mode`) → fight 2: F41
   (0x1633, 0x44) and enter `ABOVE`; enter `GREETING`; else
   `show_map_intro_text(true)` (result unread), fight 2 → enter `ABOVE`.

### 6.3 The update (F3)

Step the potion timer; F17; then one helper per state group, each a
`match` on the state with a do-nothing arm; the tail is F40 and the
expression.

- **`update_arrival`** (1–8, 10, 27): 1 faces and pushes, shakes, a
  noticeable player within the row's radius who is in class
  (`has_transformation_in(main, 1)`) → `GREETING`; 2 the same with
  F41(0x1633) first; 3 falls (vertical −1000·dt, height by it) to
  `home_y`, then `LANDED` and F30; 4 stopped → `TALKING`; 5 nothing when
  `drops_in`, else as 6 and 8 (face, shake); 7 also: flag 0x6AD clear →
  F23(3, 1), F41(row intro line, 0xE), `TALKING`; 10, 27 shake.
- **`update_growth`** (9, 11–15): 9 drinks (F25), stopped → theme 0xB,
  the retry flag, `unlock_frontend_entry(row)`, flag 0xC07 + potion, then
  by the potion `GROWING`/`VANISHING`/`SPLITTING` with lines
  0x1624/0x1625/0x1626 (other potions: nothing); 11 the scale's remap
  (1 → 2.5 by the animation's timer, times the scale), push the main
  player out of the sphere (`push_main_player_out_of_sphere`), F28, stopped → potion timer from the row,
  F22, `GROWN`; 12 face, shake, potion over → F13, `DAZED`, the potion's
  shot once (`potion_shot_done`); else the timer expired → `JUMPING`; 13
  the position lerps from `jump_start` to `jump_target` (remap of the
  timer to 0..1), F32, stopped → as 12's potion test or `GROWN`; 14
  stopped → `DAZED`; 15 F29(tumble), defeated → F14, stopped → defeated
  → `DEFEATED`, else (taunted → F22) `THROWING`.
- **`update_invisibility`** (16–18): 16 shake, alpha 0 → F22, potion
  timer, `INVISIBLE`; 17 F42, F44, potion over → F16(FADING_IN),
  `THROWING`; then **`walk_route`** (0.7, range 40..100, steps 0x1305);
  18 stopped → `DEFEATED` or (F22) `THROWING`.
- **`update_split`** (19–24, 26): 19 turn towards the origin, steer
  (block 0), move 0x1305, F44, F49 → handlers on, `SPLITTING`; 20
  shake; 21/22 F29(appear), stopped → no skeleton point 3 or outside the
  territory → step 150 at ±90° (21: +90); send `COPY_GONE` (0x0A,
  argument 0) to 0x41E; `SPLIT_WALK`; 23 F42, F44, potion over and not
  a copy → send `PHASE_OVER` (0) to 0x41E (each frame, as the C);
  **`walk_route`** (0.6, range 40..60, steps 0x1325); 24 stopped →
  `DEFEATED` or `AWAITING_COPIES`; 26 face, shake, `count_of_id(0x41E)`
  is 1 → handlers on, `THROWING`.
- **`update_throwing`** (28): face; at 0.75 passed `defer_message(0)`;
  throw step 1 → 2; at 0.999 passed: throws − 1, zero → by the potion
  `GROWING`/`VANISHING`/(F49 → `SPLITTING` else `SEEKING_ROOM`), then
  `PHASE_OVER` (0) to 0x421 and `forcefield_out` := 0; throw step 0.
- **`update_defeat`** (29, 31–35): 29 F14, F27, stopped →
  `DOORS_OPENING`; 31 F14, timer expired → `COLLAPSING`; 32 F14, the
  collapse one-shot at 0.2, stopped → `LYING`; 33 F14, shake, timer
  expired → `LAST_WORDS`; 34 shake, F14; 35 F14, frames + 1 (wrapping),
  the first frame: yaw and target yaw := the exit prop's yaw, position
  := `exit_start`, `start_path(exit_path, 300, 1)`, `set_snap_to_floor`.
- **`walk_route`** (p; 17 and 23, O7: the same calls in the same order,
  the constants parameters): `route_distance`, `steer(yaw, target yaw,
  distance, options 0x4802)`, `turn_randomly_unless_blocked(block, 0x3F,
  chance, min, max)`, `turn_after_step(block, 0.15, 4.0, 120.0)`,
  `move_actor(steps)`. The helper takes `MoveSteps`.

The fade cycle (F17): 1 down to 0 (→ 2), 2 wait (→ F36, 3), 3 up to 48
(→ 4), 4 wait (→ 1), 5 up to 255 (→ 0); 0 and others nothing.

### 6.4 The message hook (F7) and its parts

`DIALOG_ENDED` → F10 with the halves; `SHOT_END` → F21: 2 → `DRINKING`,
reply 4; 6 → `FALLEN`, reply 4; else reply 3; `SHOT` → F9;
`AFTER_LOOP` → F33; `PHASE_OVER` → a copy: `COPY_VANISHING`; else
target class 0 and, argument 0: F41(0x1631) once (`said_split_line`),
`AWAITING_COPIES`; `COPY_GONE` → a copy: reply 0; no copies left →
F22, `SPLIT_WALK`, class 0, reply 0; else one less and
`defer_message(2)`; `DIALOG_AIM_YOURSELF` → `set_shot_scaled(dialog_view,
scale)`; `PLAYER_NOTICE` → not `drops_in` → `INTRODUCED`; `DIALOG_FRAME_SHOT`
→ F11; `ACTIVATED` → `set_model_keeping_animation(row model)`,
`music_on_activation` → theme 1, `acquire_route`;
`RESOURCES_ACQUIRED` → not a copy: `acquire_expression(slot 1, 0xAB)`,
`set_look_limits(70, 30)`, `set_range(1000)`; `RESOURCES_RELEASED` →
release; `PRE_DRAW` → F5; `PLAYER_DIED` → a copy or no replay: reply 0,
else F41(0xCEB); `PARTY_DEFEATED` → a copy: `COPY_VANISHING`, reply 0;
else theme 0, `TALKING`. Handled replies 1, others 0.

F9 (`SHOT`): 12/13 → `HIT_GROWN`; 16/17 → `HIT_INVISIBLE`; 23 → not a
copy: `HIT_SPLIT`, track 14, `PHASE_OVER` (1) to 0x41E; a copy: track
15, `PHASE_OVER` (0) to 0x41E.

F10 (`DIALOG_ENDED`): the greeting lines (0x1622/23/28/29/2B/2C) →
`DOORS_CLOSING`; 0x1627/2A/2D → `LEAVING`; 0x162F → F22, `THROWING`;
0x1633 → F41(0x1634), F23(1), `FALLING`; 0x1634 → `INTRODUCED`; 0xCEB →
answer > 0 `restart_replay_entry` else `leave_replay_entry`, then
nothing (the C falls into the no-op list); the no-op lines (0x1624–26,
0x1630–32, 0x1635–37) nothing; others → `WAITING`.

### 6.5 Entering a state (F15)

`play_animation(state)`, F39; then one helper per group; then
`set_handlers_enabled(enable)` and, when asked, F38. The helpers return
`(enable, hold)`.

- **`enter_arrival`** (2, 5–7): 2 `home_y`, `drops_in`, up 2500; 5
  F24(0), the drone walk to the start prop (speed 220 when dropping in,
  else 300), theme 1; 6 retry → F15(`DRINKING`) else F24(2), then
  `door::messages::CLOSE` to 0x41F; 7 `show_intro_text(0x18B9, fight + 0xB, 1, 0)`.
- **`enter_potion`** (9, 12–18, 20, 23–25): 9 F24(3); 12 timer from the
  row's jump wait (1.0 after `GROWING`), enable; 13 the side by the
  fight, the jump sound, F45, `jump_start` := position, enable; 14
  **`count_hit`**, the potion shot (not yet done, or defeated), F13,
  F24(4), then **`hit_reaction`**; 15 not from 14 and not yet said →
  F41(0x1632); 16 F35, F16(FADING_OUT); 17 speed from the row, target
  yaw := yaw, enable; 18 **`count_hit`**, **`hit_reaction`**,
  F16(FADING_IN); 19/26 handlers off; 20 copies by the hits (1, 2, 3)
  minus 1, `defer_message(2)`, class 2; 23 the potion timer, enable; 24
  **`count_hit`**, **`hit_reaction`**; 25 collidable off,
  `start_fade_out_and_delete`, class 2.
- **`start_volley`** (28): first time → F15(`TAUNTING`), F24(9),
  F41(0x162F, 0xE), `defer_message(1)`, `taunted`; else hold, throws by
  the hits (3, 5, 7; 10000 with flag 0x685), throw step 0, defer 1
  unless the forcefield is out.
- **`enter_defeat`** (29–31, 33–35): 29 theme 0, F37, the defeat sound,
  F13, F24(5), collidable off, `DISMISS` to 0x423, the defeat flag; 30
  F24(6), `door::messages::OPEN` to 0x41F and 0x420; 31 F24(7), timer 1.4; 33 timer 3;
  34 F23(3, 1), F41(row defeat line, 0xE); 35 F24(8), F41(row exit
  line, 0x44).
- **`count_hit`** (p; 14, 18, 24, O7: the same two steps first in each)
  hits + 1, three → `defeated`. **`hit_reaction`** (p; 14, 18, 24, O7:
  the same two calls after `count_hit` or the shot) F37 and the hit
  one-shot.

### 6.6 `after_loop` (F33)

Each spawn's `None` panics with its own message ("klungo: phial spawn
failed", "klungo: forcefield spawn failed", "klungo: copy spawn
failed"): the C writes through the result; a guard never hit (P1-11 as
for Q-5b2-12, `P1-11_CHECKS.md` §1; §9's DEVIATIONS row).

- **`throw_phial`** (0): spawn 0x422 (`spawn_at_point`) at the drawn
  point 4 (`drawn_point`), else at `model_centre`, with the yaw
  truncated to `i32`; its pitch (+0x44) := 180; **R-other**: its flight
  time (`Motion::speed`'s storage, the phial's O3 view `flight_time`) :=
  the row's with flag 0x683 set, else 0.3; its aim lead (`timer`) := the
  row's with flag 0x684 clear, else 0.2; its scale := Klungo's; throw
  step := `THROWN`. The phial's first update reads both
  (`klungo_parts.md`, phial C3).
- **`raise_forcefield`** (1): spawn 0x421 at `model_centre`, yaw 0, scale
  ×1.4, `forcefield_out`.
- **`split_off_copy`** (2): not `SPLITTING` → class 0, end; spawn 0x41E
  at Klungo; its territory group 0 → delete it, `COPY_GONE` to 0x41E;
  else toggle the side, the copy's `is_copy`, `run_first_update`, its
  scale, it enters 22 or 21 by the side.

### 6.7 `choose_potion` (F34)

The variant is the 3-bit field at flag 0x315. Replay active: the fights
done (flags 0xC08.. of the three) select a row of
`variant_by_replay_slot`; a match stores its variant, none leaves the
variant 0, reproduced (P1-13; Q-5b5-7). Not replay: the stored variant, 0 → a random
1..6, stored. Result: `potion_by_variant[variant][fight]`.

### 6.8 The jump target (F45)

The main player's predicted position (`predicted_position`, by the
side); F46 there and inside the territory → the target; else F47 and
F48 towards it, F46 again; else the position. The target is
`jump_target` (O3).

## 7. Idioms

- **The jump's start lives in the velocity's words** (+0x28). Keep the
  storage (T2's view): the oracle compares the local block.
- **Recursion of `enter_state`** (6 → 9, 28 → 27): the inner call plays
  its animation and sets the handlers; the outer one then sets them
  again. Keep the order; do not flatten.
- **`throws_left` and `leaving_frames` wrap** (`wrapping_sub`,
  `wrapping_add`): potion 0 (Q-5b5-7) lets the volley run below zero.
- **The fade's alpha** is converted to an integer by truncation each
  frame (C18, C19); the comparison is on the float.
- **23 sends `PHASE_OVER` every frame** while the potion is over; it
  is not a one-shot.

## 8. Names (ids N…)

- **N1 the states**: 1 `WAITING`, 2 `ABOVE`, 3 `FALLING`, 4 `LANDED`, 5
  `GREETING`, 6 `DOORS_CLOSING`, 7 `INTRODUCED`, 8 `TALKING`, 9
  `DRINKING`, 10 `IN_CUTSCENE`, 11 `GROWING`, 12 `GROWN`, 13 `JUMPING`,
  14 `HIT_GROWN`, 15 `DAZED`, 16 `VANISHING`, 17 `INVISIBLE`, 18
  `HIT_INVISIBLE`, 19 `SEEKING_ROOM`, 20 `SPLITTING`, 21/22
  `COPY_APPEARING_RIGHT`/`_LEFT`, 23 `SPLIT_WALK`, 24 `HIT_SPLIT`, 25
  `COPY_VANISHING`, 26 `AWAITING_COPIES`, 27 `TAUNTING`, 28 `THROWING`,
  29 `DEFEATED`, 30 `DOORS_OPENING`, 31 `FALLEN`, 32 `COLLAPSING`, 33
  `LYING`, 34 `LAST_WORDS`, 35 `LEAVING` (p).
- **N2** `Potion::{GROWTH, INVISIBILITY, SPLIT}`; `FadeStep::{SHOWN,
  FADING_OUT, HIDDEN, FLICKERING_IN, FLICKERED, FADING_IN}`;
  `ThrowStep::{IDLE, THROWN, AFTER}` (p).
- **N3** the module constants `klungo::messages::COPY_GONE` (0x0A),
  `klungo::messages::PHASE_OVER` (0x2C) (P1-01; Q-5b5-1).
- **N4** the speaker argument 0xAB `KLUNGO_SPEAKER` (the expression's
  model too).

## 9. For the specification and the adapter

- The adapter maps block 0's 0xA0 bytes field by field (T1; the bool
  halfwords as 0/1, `growth_sound` as the byte, `Potion` and `FadeStep`
  as halfwords), the local block as `Motion`, block 1 as 4a's
  expression.
- Stop point: C48 with no volume (O9); the input is an actor whose
  territory group has no volume. Not reachable on the three maps.
  **DEVIATIONS row (P1-12, a glitch candidate):** "klungo: no territory
  volume for the jump" where the console reads through null.
- Specification: the fight index −1 (C20) is unreachable (Klungo is
  placed only on the three maps); the port panics on it.
  **DEVIATIONS row (P1-12, a glitch candidate; Q-5b5-6):** "klungo: no
  fight row for this map" where the console reads the rows before the
  table (the flag read stays before it).
- **DEVIATIONS row (P1-11 as for Q-5b2-12):** the three spawns of §6.6
  panic on `None` where the console writes through null; unreachable
  while the descriptors 0x422, 0x421 and 0x41E have the standard
  constructor (`P1-11_CHECKS.md` §1). Guards never hit.
- The [D] items of Q-5b5-5 are compared on the assembly's value.
- Callback stubs: the draw hook (F6's pre-draw by message), the drone
  walk's arrival callback (`func_8010D5DC`, passed in 5's entry; the port
  passes main's `player_sense::forward_player_notice` as the hook, the
  oracle stubs it, I19).

## 10. Considered and rejected

- **One `enter_state` match of 35 arms**: about 270 lines; cut by group
  instead (§6.5).
- **A `KlungoState` enum** (the mapping's note): the state is the
  territory bits (5-0 K2); constants keep the oracle's numbers.
- **A copy as its own kind**: the copy is the same kind with
  `is_copy`; the C has one descriptor.
- **`Option<i16>` for the fight**: the C reads the rows with −1 too
  (the defeat flag 0x317); O4 keeps the value (Q-5b5-6).
- **A phial field of Klungo's own for the throw's spin**: the C writes
  the phial's `Motion::speed` and timer; R-other keeps the storage.

## 11. Open questions (ids Q…)

Group questions Q-5b5-1 to -5 in §0.6.

- **Q-5b5-6. The fight −1.** F20 returns −1 off the three maps and the
  first update then reads the defeat flag 0x317 and the rows before the
  table. Recommendation: panic in `fight_row` (unreachable; DEVIATIONS).
  Planned so; the flag read stays before it.
  **Answered (2026-12-12, P1-12):** panic with a unique message ("klungo:
  no fight row for this map") and a DEVIATIONS row marked as a glitch
  candidate (§9).
- **Q-5b5-7. `choose_potion` in replay with no matching slot** leaves
  the variant 0; the potion is then the table's row 0. With a potion
  outside 1..3 the drink and volley arms do nothing and the throws run
  below zero. Recommendation: faithful (wrapping), as planned.
  **Answered (2026-12-12, P1-13):** reproduce as planned: the potion row
  wraps (variant 0, the table's row 0, the throws below zero).
- **Q-5b5-8. The NULL volume** (C48 on F47's `None`): stop (O9).
  Recommendation as planned.
  **Answered (2026-12-12, P1-12):** panic with a unique message
  ("klungo: no territory volume for the jump") and a DEVIATIONS row
  marked as a glitch candidate (§9).
- **Q-5b5-9. The arrival callback `func_8010D5DC`** passed to the drone
  walk is the framework's (4a); 4c's facade takes it as a callback.
  Planned as a callback stub (I19).
  **Settled (2026-12-12, P3-12):** no decision asked; the arrival
  callback stays a stub (I19), as planned.

Questions of the plan check 5b-5 (`PC_5b-5.md` §6):

- **Q-PC5-1. 0x2C: `klungo::messages::PHASE_OVER` beside the
  catalogue's `Message::OWNER_GONE`.** The brief's rule is "never a
  second name for the same message"; the catalogue's meaning (a player
  leaves the form that owns the actor) is unrelated to a potion phase's
  end, and main already keeps a module constant of another meaning for
  0x2C (`CLOCKWORK_RECALLED`). Recommendation: keep P1-01's module
  constant; its doc names the shared catalogue id.
  **Answered (provisional, D-W5-65, 2026-12-22):** keep P1-01's answer:
  `klungo::messages::PHASE_OVER` stays a module constant whose doc names
  the catalogue id it shares; for the author's review (the brief's rule
  reads the other way).
- **Q-PC5-2. Klungo drives 5c-6's sub game, which is not on main**
  (`SubGame` in block 0; `start`, `set_view`, `set_shot_set`,
  `frame_players`, `run_shot`, `close`, `show_intro`). Recommendation:
  port after 5c-6's sub-game unit, no stand-in trait (as D-W5-29).
  **Answered (provisional, D-W5-66, 2026-12-22):** as D-W5-29: this
  unit is ported after 5c-6's sub-game unit; no stand-in traits.
- **Q-PC5-4. The bit-pattern view of `Motion::speed`'s word** (the
  phial's flight time, §0.2): P2-08 said 4b names it; main has none.
  Recommendation: a private O3 view per kind.
  **Answered (provisional, D-W5-67, 2026-12-22):** private per-kind
  views over `Motion::speed` (`f32::to_bits` / `from_bits`); no core
  item.
- **Q-PC5-6. Presentation bit 5 a second time**: Klungo is the second
  kind that reads main's `overlay_resident` with a kind meaning
  (`placed_by_map`); D-W5-56 planned a neutral rename if a second kind
  needs it. Recommendation: a private view now, the rename later.
  **Answered (provisional, D-W5-67, 2026-12-22):** a private view as in
  D-W5-56 (`placed_by_map()` over `overlay_resident`); the neutral
  rename is collected for a later PS step, not done by this unit.

## 12. Checks

- [x] Every function of the TU in §5 (50; one merge).
- [x] Contract rows for all; stop points, wraps and [D] named.
- [x] Declarations compiled (`cargo check`, `workers/p5/g5b5`).
- [x] Flag views against 4a's table and 5b-1's questions (§0.2).
- [x] Message names against 5b-4, 5c-5, 5a-1, 4d (§0.4).
- [x] Sibling plans: 5b-2's spawn results, 5b-3's stand-ins, 5c-5's
  `dialog_shot`, 5c-6's sub game.
- [ ] Not checked: the assembly of the [D] items (the porter); the
  ROM rows' values (R-1.10).

## Group report

Group 5b-5 (Klungo, Mingy Jongo, Grunty's fireballs): **done**. Five
unit plans, 145 functions, all planned; declarations compiled
(`cargo check` of `workers/p5/g5b5`, clean).

### Per unit

| Unit (plan) | Functions | Ported | Merged | Split (helpers) | Deferred | Dropped | O6 / O7 / O9 exceptions | Questions | Compiled |
|---|---:|---:|---:|---|---:|---:|---|---|---|
| `klungo.md` | 50 | 48 | 2 into 1 (F29) | `update` 6 helpers, `enter_state` 5, `first_update` 2, `after_loop` 3; `walk_route`, `count_hit`, `hit_reaction` shared under O7 | 0 | 0 | O6: C21, C46, C47; O7: C29; O9: C48 | Q-5b5-6 to -9 | yes |
| `klungo_parts.md` | 37 | 33 | 4 thin wrappers over 5c-5's `dialog_shot` | `doors::make_door` (O7) | 0 | 0 | O6: C21; O9: C2 | Q-5b5-10 to -12 | yes |
| `mingy_jongo.md` | 25 | 25 | 0 | `update` 4 helpers, the scene and state exits, the message hook 4 helpers | 0 | 0 | O9: C11 | Q-5b5-13, -14, -16 | yes |
| `mingy_jongo_parts.md` | 20 | 20 | 0 | `arena_prop::slide` (O7) | 0 | 0 | – | Q-5b5-15 | yes |
| `grunty_fireball.md` | 13 | 7 | 6 into 3 (first update, burst, trail; O7) | `update_light`, `create_light` (O7) | 0 | 0 | O7: C2, C6, C7 | Q-5b5-17, -18 | yes |

[D] items (the porter checks the assembly, Q-5b5-5): klungo C8, C11,
C12, C22, C23, C25, C26, C39; klungo_parts C9, C12, C13, C33 (and the
spiral's empty prop list, §7); mingy_jongo C4, C8, C20; mingy_jongo_parts
C7, C12; grunty_fireball C6, C7, C8.

Not checked in any unit: the assembly of the [D] items; the ROM
tables' values (R-1.10: the plans name their layout only).

### For the group

- **Shared types** (`src/group.rs`): the message names (`group::messages`;
  Klungo's module constants `COPY_GONE`, `PHASE_OVER` in `klungo.rs`,
  P1-01), `BossWorld` and the
  `bundle!`/`hooks!` macros, the owners' stand-ins (`SoundDesc`,
  `GameFlag`, `PathId`, `FoundProp`, `PodFlags`, `PodOwner`, `Shot`,
  `SubGame`, `KeepOutMask`, `ExploderOptions`, `EmitterScriptRef`,
  `ProgressWorld`, `SessionWorld`, `LightingWorld`, `KindLatch2` (P1-17),
  `KindValue`) and the stand-in of 5c-5's `dialog_shot`. `Motion` (5b-3's
  stand-in of 4b's demand) is shared by Klungo, the phial, the spell and
  the fireballs, each with O3 views.
- **Questions against interface plans and written group plans:**
  Q-5b5-1 (5b-4 Q-5b4-1, 5b-2, 5a-2, 4d T3: message ids 0x0A and 0x2C),
  Q-5b5-2 (5c-5 Q-5c5-1: the spiral merges, Mingy does not), Q-5b5-3
  (4a §4.2 and stage F with Q-5b1-5: presentation bit 5, territory bit
  24), Q-5b5-4 (4c: two facade rows without names), Q-5b5-11 (4a g3
  d11: a null camera target), Q-5b5-12 (4b: `func_800BFA1C`), Q-5b5-13
  (4c, 4d L4, 4b: Mingy's unnamed callees), Q-5b5-14 (4a §4.2: bits
  without a view), Q-5b5-15 (4a's light list and 5-0: a light id in nine
  bits), Q-5b5-17 (4b and Q-5b1-2: the fireballs' light in `Motion`'s
  speed word), Q-5b5-18 (5b-4: `CAST`'s argument layout). Group-internal:
  Q-5b5-5 ([D] list), -6, -7, -8, -9, -10, -16.
- **The cut** (lines of the TU files; the mapping's sum is 5,526):

| Unit | Rust modules | TUs | Functions | Lines |
|---|---|---|---:|---:|
| klungo | `bosses::klungo` | `ch/klungo.c` | 50 | 2,037 |
| klungo_parts | `bosses::klungo::{doors, forcefield, leave, phial, spiral}` | `ch/klungo/doors.c` (216), `forcefield.c` (150), `leave.c` (73), `phial.c` (404), `spiral.c` (235) | 37 | 1,078 |
| mingy_jongo | `bosses::mingy_jongo` | `ch/evilmumbo.c` target 1 | 25 | about 1,500 |
| mingy_jongo_parts | `bosses::mingy_jongo::{spell, arena_prop, flash}` | `ch/evilmumbo.c` targets 2–4 | 20 | about 520 |
| grunty_fireball | `bosses::grunty::fireball` | `ch/grunty/fireball.c` (161), `fireballbig.c` (220) | 13 | 381 |

- **Corrections to the mapping's notes:** the forcefield is Klungo's
  bubble during a volley (dismissed by 0x2C at the volley's end); the
  phial's "shared particle pool" is the trail actor 0x423 (50 sprites);
  Mingy Jongo's descriptor is `chevilmumbo_entrypoint_0`, the spell's
  `_1`, the arena prop's `_2`, the flash's `_3`.
- **Documents read:** as listed in the progress note at the top.
- **Not done:** nothing in scope. Usage per unit was not measured by
  this planner (no counter available inside the run).
