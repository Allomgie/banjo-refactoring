# Plan: `actors::npc::chuffy::{self, cab, glow}` (from `ch/uffy.c`, `ch/uffyglow.c`, decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `RESUME` → `Message::POSSESSED` (1); `RESPAWN` → `Message::RELEASED` (2). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Progress note (group planner 5c-4, updated 2026-11-21).**
> - Cut into 9 units (§0.1): `chuffy` (this), `sabreman`, `gobi`,
>   `heggy`, `dippy`, `floaty`, `roysten`, `george_ice_cube`,
>   `transparent_fish`.
> - Done: all TUs read in full (`uffy.c`, `uffyglow.c`, `dippy.c` with the
>   pool's part, `floaty.c`, `mricecube.c`, `gobi/common.c`, `hailfire.c`,
>   `witchy.c`, `heggy.c` with the cover's part, `gold/fish.c`,
>   `sabreman.c`, `transparentfish.c`), plus `jollyroger.c`'s dialog-shot
>   helpers (the comparison of §0.5). The scratch crate holds the
>   stand-ins (copied from 5c-2) and the group's modules.
> - Status per unit: see the group report (end of this file).
> - **Done 2026-11-21**: all nine unit plans written, declarations in
>   `workers/p5/g5c4` (`cargo check` clean), group report below.
> - **Answers applied (2026-12-12):** all 7 ids of the group (Q-5c4-1 to
>   Q-5c4-7; `QUESTIONS_W5.md` P1-03, P1-13, P1-17, P2-08, P2-26, P3-04,
>   P4-02), with P1-02, P1-04, P1-18, P1-19, P1-24, P2-01, P2-25 and
>   P4-09 where they touch the group's rows; each id has its `Answered` or
>   `Settled` line in the unit's §11, the body says the decision; the
>   scratch crate follows. Open: messages 1 and 2 keep their provisional
>   names until 6-3 (P4-09); the wave-4 sides (4a's flag table, 4b's
>   blocks) are the owners' changes (`APPLY_C.md` §4).

## 0. The group (5c-4, escorts)

150 functions in 12 TUs, about 5,331 lines: the characters that are
carried, ride or travel: Chuffy the train and its glow, Sabreman and
Floaty (taxi-pack passengers), Gobi (in Witchyworld and in Hailfire Peaks),
Heggy, Dippy, Roysten, George the ice cube and the transparent fish.
Every TU is read in full. This section holds what all units share; each
unit's plan refers to it.

### 0.1 The cut

| Unit (plan) | Modules (mapping targets) | TUs | Functions | Lines (C) |
|---|---|---|---|---|
| `chuffy.md` (this) | `chuffy` (33: the engine, the cab 0x316), `chuffy::glow` (6) | `uffy.c` (the 4 station functions are 4d L8's), `uffyglow.c` | 39 | 1,206 |
| `sabreman.md` | `sabreman` (27: Sabreman 0x346, the frozen block 0x347, the companion 0x1FE) | `sabreman.c` | 27 | 1,023 |
| `gobi.md` | `gobi` (17: `common` 4, `hailfire` 6, `witchy` 7) | `gobi/common.c`, `gobi/hailfire.c`, `gobi/witchy.c` | 17 | 510 |
| `heggy.md` | `heggy` (13) | `heggy.c` (the split-up cover, 3 functions, is 5a-3's) | 13 | 585 |
| `dippy.md` | `dippy` (13) | `dippy.c` (the pool, 7 functions, is 5d-4's) | 13 | 450 |
| `floaty.md` | `floaty` (12) | `floaty.c` | 12 | 405 |
| `roysten.md` | `roysten` (9) | `gold/fish.c` | 9 | 395 |
| `george_ice_cube.md` | `george_ice_cube` (8) | `mricecube.c` | 8 | 298 |
| `transparent_fish.md` | `transparent_fish` (12) | `transparentfish.c` | 12 | 459 |

Sum: 150 functions (the mapping's counts). One unit per mapping module;
Chuffy's glow joins Chuffy (it reads Chuffy's block through
`chchuffy_entrypoint_1`, R-other). All modules are
`bt_game_content::actors::npc::<module>` (D-14). None of the kinds is a
5-0 §6 family; the near copies the group has are §0.5's.

### 0.2 Conventions

As 5c-5's `jolly_roger.md` §0.2 and 5c-2's `alien_family.md` §0.2: kinds
(K2) with `<kind>_entry()` / `<kind>_info()`, hooks (K3/K5) as
`fn<W: <Kind>World>(world, actor, …)` over a bundle with a blanket impl,
the state number as `AnimationIndex` constants named by meaning with a
do-nothing last arm (Q-5-9 (a)), local blocks as `KindState` structs,
data blocks as the kit's types where the kit owns them, ROM tables as
`<Module>Data` in `Content::npc`, initialised data the code writes as
`Content::npc` state with the ROM's initial value, T26 for integers in
floats, literals as named constants. In addition:

- **K&R calls** ([D]): float bits passed through an integer register to
  an unprototyped callee (`func_80102FDC`, `func_80105A9C`,
  `func_8010A3E8`, `func_800EF1B8` with 500's bits, `_subaddieaudioquick_
  entrypoint_3` with a time's bits) are ported as the float (o32 delivers
  them so); calls without their argument (`func_80106790()` in the glow's
  spawn, `func_808011F8_chsabreman()`) pass the value the register holds
  (the rows say which).
- **Spawn and re-read** (`func_801084B0(…, &actor)`, `func_80108528`):
  the original re-reads its own pointer; with `ActorIndex` no alias (O8).
- **Callee names**: the names of the callee's plan where one names it
  (4a g1 `animation.md`: `has_passed` `func_80101E14`, `is_stopped`
  `func_80101DDC`, `timer` `func_80101F24`, `animation_id`
  `func_801022E4`, `timer_within` `func_80102320`, `first_passed`
  `func_80101E4C`, `set_timer` `func_80101EE4`, `set_duration`
  `func_80101CDC`; 4a g2: `spawn_at_point`, `spawn_at_actor`,
  `defer_message` `func_80108B04` (sends `AFTER_LOOP` with the argument),
  `reset_lighting_options`; 4a g3: `set_collidable` (`8010A570` false,
  `8010A590` true, `8010A5B0` the value), `set_prop_flag`,
  `clear_prop_flag`, `replace_prop_flag`, `yaw_to_player`,
  `squared_distance_to_player`, `player_within`, `turn_to_player_and_
  animate`, `player_or_camera_position`; `Actor::set_scale`,
  `set_active`, `set_target_yaw`, `set_target_pitch`, `turn_yaw_damped`,
  `turn_pitch_damped`, `yaw_reached`, `facing_target`, `yaw_towards`,
  `turn_yaw`, `set_collision_scale`; the stand-ins' service methods
  (`services.rs`); 5c-5's and 5c-2's names). A callee no plan names is
  written as its original with a provisional verb and is listed in §0.6
  (demand, R-up; the owner names it).

### 0.3 Flag views and fields the group touches (R-bit, L1)

P1-17 (Q-5c4-3): one neutral accessor per field or bit range, named by
position, in 4a's flag table (wave-4 change: part A's work item); each
kind wraps a private view named by its use (the "View" column says the
use).

| Where | Bits | View | Owner | Units |
|---|---|---|---|---|
| lifecycle +0x64 | 20 | `kind_latch()` / `set_kind_latch` (P3-19) | 5-0 | cab ("front touched"), glow ("Chuffy lifted"), gobi HFP ("arrived by cutscene"), heggy ("blue egg"), sabreman ("spell fed", companion "awake"), dippy ("shot running"), george ("fall sound played") |
| | 19 | `kind_latch_2()` (P1-17; 5c-5 D1) | 4a's flag table | cab ("back touched"), floaty ("music on"), gobi HFP ("player on him this frame"), heggy ("pink egg"), george ("model part 3") |
| | 17 | neutral accessor by position (read by Chuffy's first update; 4c g6 C21 reads it too) | 4a's flag table (P1-17, Q-5c4-3) | chuffy |
| | 16 | `visible()` / `set_visible` | 4a g3 | dippy, heggy (the egg), roysten, transparent fish (the item) |
| | 29 | neutral accessor by position | 4a's flag table (P1-17, Q-5c4-3) | transparent fish ("steered") |
| | 31 | neutral accessor by position (byte +0x64 bit 7) | 4a's flag table (P1-17, Q-5c4-3) | transparent fish (cleared on the item) |
| ids +0x6C | 8..0 | `kind_value()` (5c-5 D2) | 5-0 | chuffy (the puff cursor), transparent fish (the item row) |
| | 31..21 | neutral accessor by position (the actor's copy of its marker's id) | 4a's flag table (P1-17, Q-5c4-3) | transparent fish |
| territory +0x70 | 15..10 | the state number | 5-0 | every kind; the glow writes it without an animation through the setter `set_state_number` (P1-17, P1-19, Q-5c4-3) |
| | 31..25 | `territory_group()` | 4a g3 | roysten, transparent fish |
| | 9..4 | neutral accessor by position (the territory's volume index, stored plus one) | 4a's flag table (P1-17, Q-5c4-3) | transparent fish, dippy (written 1) |
| | 16 | neutral accessor by position (byte +0x71 bit 0) | 4a's flag table (P1-17, Q-5c4-3) | transparent fish (cleared on the item) |
| | 0 | the actor's sounds are 3D (4a g1) | 4a g1 | chuffy (the chug loop) |
| behaviour +0x74 | 30 | `kind_behaviour_bit()` (P1-17; 5c-5 D3) | 4a's flag table | chuffy ("board text said" outside state 8, "leaving wait runs" in state 8), cab (cleared on `DIALOG_ENDED`, never set), gobi HFP ("0x12C3 said") |
| | 20 | neutral accessor by position (byte +0x75 bit 4) | 4a's flag table (P1-17, Q-5c4-3) | sabreman (set in state 2, cleared in the first update), transparent fish (cleared on the item) |
| | 15..7 | `placement_value()` (the variant) | 4a g2 | floaty (slot, flag, row) |
| | 5 | `marker_fixed` | F | transparent fish (cleared on the item) |
| presentation +0x78 | 5 | "overlay residency" (F) against 5b-1's leash: stage F keeps the value and names a neutral view in 4a's plan check (P1-18; Q-5b1-5, Q-5c2-4) | F / 4a | floaty, sabreman (on `ACTIVATED`: delete) |
| activity +0x7C | 12 | `frame_flag()` | F | chuffy, transparent fish |
| actor +0x3C | – | `partner` (Q-5-5) | 5-0 | chuffy and cab (each other), glow (Chuffy), gobi HFP (the spawned 0x500), heggy (an egg), sabreman (the spell), companion (Sabreman) |
| actor +0x58 | – | `timer` (T25) | 5-0 | most kinds |
| actor +0x50, +0x54 | – | `target_pitch`, `target_yaw`; as words (T26) | 5-0 | floaty (pitch as a timer), sabreman (pitch as an `i32` hit count: T26), roysten (both as targets) |
| actor +0x5F | – | the actor's sound source (`SourceId`) | 4a g1 | chuffy, sabreman |
| actor +0x9B | – | the alpha (`Actor::alpha`, 4a) | 4a | floaty (written directly) |
| marker +0x18 | 20..17 | neutral accessor by position (the part of the model that was touched; 5a-4's `contact_kind`) | 4a's flag table (P1-17, Q-5c4-3) | chuffy |
| marker +0x1A | 15..5 | neutral accessor by position (the player a marker stands for; `player_of_marker`) | 4a's flag table (P1-17, Q-5c4-3) | cab, george (the shooter) |
| marker +0x24 | 31..22 | `kind_id()` of a marker (P1-17; 5c-2 D12, Q-5c2-8) | 4a's flag table | chuffy (the toucher is a player) |
| marker +0x14, +0x16 | – | the model and the animation word | 4a g2 | floaty, sabreman, heggy, chuffy |
| marker +0x20 | – | neutral accessor by position (an `i16`) | 4a's flag table (P1-17, Q-5c4-3) | floaty (written −80) |
| marker → prop +0x0A | 7..3 | neutral accessor by position (the prop record the marker points at) | 4a's flag table (P1-17, Q-5c4-3) | chuffy (set to 3 at init) |

### 0.4 Messages the group reads or sends (P2-18)

| Id | Name | Owner | Notes |
|---|---|---|---|
| 0x01, 0x02 | **provisional** per receiver `transparent_fish::messages::{RESUME, RESPAWN}` | this group | the fish's handler (Q-5c4-7). Sender: Bottles' revenge (`ch/evilspirit.c`, wave 6, 6-3); names settled with 6-3 (P4-09) |
| 0x0A | module constants (P1-01, P1-03: 0x0A has no global): `sabreman::companion::messages::WAKE` (Sabreman sends it), George's `0x439` receiver's own name | this group / 5b | sabreman to the companion; george to actor 0x439 with 999 |
| 0x0B | `SHOT_END` | 5a-1 | gobi HFP, dippy, sabreman |
| 0x18 | `HATCH` | 5a-5 | floaty, heggy |
| 0x1F | `PRE_DRAW` | 4a g1 | floaty, sabreman |
| 0x29 | `RESOURCES_ACQUIRED` | 4a | sabreman (palette) |
| 0x2E, 0x2F | `DIALOG_ENDED`, `DIALOG_STEP` | 4a g3 | the halves as 5c-5 §0.4 |
| 0x32 | `PLAYER_NOTICE` | 4a g3 | heggy |
| 0x3D | `AFTER_LOOP` (`defer_message`'s argument) | 4a g2 | chuffy, gobi HFP, floaty, heggy, sabreman (arguments 0, 1), transparent fish |
| 0x3E, 0x40 | `TOUCHED`, `SHOT` | 4a g3 | chuffy, cab, gobi HFP, floaty, roysten, sabreman; sabreman, george |
| 0x44 | `TAXI_EVENT` | 4c g6 | floaty, sabreman |
| 0x48 | `sabreman::companion::messages::SPELL_FED` (P1-03: as is) | this group | sabreman to the companion |
| 0x49 | `MAP_LOADED` (4a g2 N47, P1-02) | 4a g2 | gobi HFP, george |
| 0x4B, 0x4C | `MUMBO_SPELL`, `SPELL_DONE` | 5a-2 | sabreman |
| 0x52 | `DIALOG_CAMERA` | 5a-5 | gobi WW, heggy, roysten, sabreman, george |
| 0x57 | `DIALOG_SHOT` (global, P1-03) | 5c-5 | heggy, sabreman |
| 0x95 | `ACTIVATED` | 4a | most kinds |

### 0.5 Shared helpers and shared callees

**5c-5's `dialog_shot` (Q-5c5-1).** Sabreman's four pod helpers are
F-S1, F-S2, F-S3 and F-S5 (compared statement by statement with
`jollyroger.c`): the phase is data block 0's `i16` at +0x820 (read and
written as a half-word; the wrapper widens it to `ShotPhase` and narrows
it back), the pod owner 14, the framing Sabreman's row, the position the
actor's; no arm for phase 3 (as pawno's: not observable here; P1-04
corrects 5c-5's "no kind stores 3": Tiptup does); F-S3 with
`speaker: None` (P1-04); F-S5's copy tests the block for
null before reading the phase (data block 0 always exists: the
descriptor gives it 0x824 bytes; not observable). Heggy's four helpers
are **not** this shape (other phase numbers, the dialog camera's
`_gcdialogcamera_entrypoint_6`, a pod entry `_capod_entrypoint_20`, a
flag test in the end): private helpers of `heggy` (as 5c-2's Styracosaurus
mother; `heggy.md`; P1-04 keeps the "heggy shape" a copy). Dippy's shot helpers use the pod's node camera
directly (no phase): private (`dippy.md`).

**4c g6's taxi pack.** Floaty and Sabreman are taxi passengers. As 5c-2
(`groggy.md`): the `entrypoint_0` table is the kind's
`PassengerHandlers` (`floaty_passenger_handlers`,
`sabreman_passenger_handlers`); the place hook defers 4c g6's
`spawn_passenger`; the `TAXI_EVENT` handler is `taxi_event`. The
`_subaddietaxi_entrypoint_*` calls are 4c g6's F10 to F18 by their names
(`start_flight`, `fly`, `can_pick_up`, `restore`, `store_position`,
`start_drop`, `drop`, `landed`, `claim`, `start_fade_in`, `fade_in`);
`func_800CB3E0` is F1 `TaxiPack::state(slot)` (a `TaxiState`) and
`func_800CB698` F7 `set_state`. **Q-5c4-1**: 5c-2's `groggy.md` C15 and
`styracosaurus_children.md` C4 wrote `events(argument)` where the C calls
`func_800CB3E0`, which is F1's `state`, not `events` (`func_800CB518`);
this group plans `state`, and 5c-2's rows now say `state` (P4-02).

**4d L8's station table (Chuffy).** The four station functions of
`uffy.c` are L8's (`world::transit::chuffy`, a leaf of 4b-1's transit
root): Chuffy reaches them through `TransitWorld` (K4; DEMAND D1) and
reads the table's rows through it (`station_flags`, DEMAND).

### 0.6 Demand of the group (R-up)

| Item | Original | Owner | Planned as | Units |
|---|---|---|---|---|
| D1 | `func_8080000C`, `_110`, `_1DC`, `_264` of `uffy.c`; the station rows | 4b-1 / 4d L8 | `TransitWorld::{station_map, station_index, arrive_at_current_station, sent_elsewhere, station_flags}` (P2-26: into 4b's blocks as (P), Q-5c4-4) | chuffy |
| D2 | the views of §0.3 named by position | 4a's flag table | neutral accessors (P1-17, Q-5c4-3) | most |
| D3 | `_chbaddiesetup_entrypoint_1` (a deferred call with a marker) | 4a g2 | `defer_call(DeferredCall, marker)` (R-hook: an enum of the targets) | chuffy |
| D4 | `_sumumbofx_entrypoint_0, 1, 2, 5, 6, 8, 10, 11, 12, 14, 15, 16, 18, 22, 24, 27` | 4d L5 (`MagicEffect`) | L5's names where L5 names them, else provisional (`chuffy.md` C14, C15) | chuffy |
| D5 | `_chmumbopad_entrypoint_0`, `_chglowbo_entrypoint_6` | 5a-2, 5a-5 | `mumbo_pad::pad_model` (provisional), 5a-5's `queue_glowbo_reward` | chuffy |
| D6 | `_gcsectionskip_entrypoint_1`, `_glcutDll_entrypoint_21`, `_24`, `func_800FE734`, `func_800FE844`, `func_800D9290` | 4d L2 / L8, 4b | provisional (`skip_section`, `finish_cutscene`, `start_cutscene_at`, `transition_*`) | chuffy, gobi |
| D7 | the sound callees `func_800C4350`, `func_800C3058`, `func_800C2FDC`, `_subaddieaudioloop_entrypoint_4`, `_7`, `_subaddieaudioquick_entrypoint_3`, `_4`, the music `func_800FC618`, `func_800FCA90`, `func_800FCAE0` | 4a g1, `bt_audio` | `SoundWorld` / `MusicWorld` methods, provisional | chuffy, sabreman, floaty, gobi, george |
| D8 | the particle callees `func_800B53A4`, `func_800B5BE4`, `func_800BA22C`, `_450`, `_544`, `_930`, `_994`, `func_800E2588`, `_2594`, `_2720`, `_2A14` | 4a g1 (`bt_render`) | `RenderWorld` methods, provisional | chuffy, heggy, dippy, floaty, transparent fish |
| D9 | the kit's `subaddiepalette` 1 to 4, `subaddielink` 0, 1, 3, 4, `subaddieitem` 0, 2, 3, `subaddieDll` 4, 5, 6, 11, `subaddiejoy` 3, `subaddiesect` 0, 1, `subaddiefind` 2, `chbadshad` 2 | 4a g1 / g3 | provisional names in the rows; `subaddieDll` 4 is `clear_activity_radius(actor, clear)` (P2-25: the rows' former `kit::util::enable` renamed) | sabreman, heggy, gobi, fish, george, floaty |
| D10 | the passenger handlers of two kinds | 4c g6 | `floaty_passenger_handlers`, `sabreman_passenger_handlers` (5c-2's D11 form) | floaty, sabreman |
| D11 | `func_800C7074` (an ability), `func_800D3EF4` (a cheat page), `func_800D0C78` (a jiggy), `func_800CF700` | 4b g4 / 5a-5 | 4b's `learn_ability` / `unlock_cheat_page` (provisional), 5a-5's `collect_jiggy`; `func_800CF700` by its original | heggy, roysten, dippy |
| D12 | the pool's `chdippy_entrypoint_2` (a particle-end callback) and the two shared scripts of `dippy.c` | 5d-4 | a `fn` path into 5d-4's pool module (R-hook); the scripts in `DippyData` (Q-5c4-6) | dippy |
| D13 | 4c's player callees no plan named for these uses: `func_800F71D4`, `func_800F8300`, `func_800F82D4`, `func_800F690C`, `func_800F77E8`, `func_800F7C0C`; 4b's `func_800CD08C`, `func_800CC63C`; 4a's `func_8010C964`, `func_8010BA80`, `func_8010262C`, `func_8010D23C`, `func_8010C500` | 4c, 4b, 4a | provisional names in the rows (`ready_to_throw`, `face_point`, `is_large`, `put_player_at`, `send_interrupt`, `random_point_in_territory`, `territory_volume`, `move_with_collision`, `bone_transforms`, `player_free`, `player_near`) | floaty, roysten, george, transparent fish, dippy |

### 0.7 The group's questions

Q-5c4-1 to Q-5c4-4 are in §11 of this plan; the units continue the
numbers in their plans. The group report (end of this file) lists all.

## 1. Summary

Chuffy the train in his station maps (`uffy.c`, kind 0x2A5 with the
descriptor `chchuffy_entrypoint_0`): first frozen in the Glitter Gulch
Mine station until Mumbo levitates him (flag 0x9DE, the Mumbo magic
effect in data block 1), then a running engine with smoke puffs,
sparks, steam and three sounds, which arrives, waits and leaves by the
station flags of 4d L8's table. The **cab** (kind 0x316, `entrypoint_2`):
an invisible volume spawned beside Chuffy (the decomp's comments call it
"the cab door"; Q-5c4-2): it switches its model with Chuffy's freedom,
pushes the player out and, when the player stands in it, moves the player
to a stop prop. The **glow** (kind 0x30E, `uffyglow.c`): the magic glow
over Chuffy while he is lifted, fading in and out.

## 2. Contract (ids C)

Chuffy's data block 0 (0x2AC bytes, `ChuffyBlock`, T2) holds two sound
handles, the engine volume, six bone points, two timers and the ten smoke
puffs; data block 1 is the Mumbo magic effect (4d L5). Chuffy's local
block is read once (C14: words 0..2, never written by the TU). The cab
has no blocks; the glow has a local block (the levitation pose) and a
data block 0 (0x98, its bone poses). "Station" is 4d L8's index.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chchuffy_entrypoint_0`, `_2`; `chchuffyglow_entrypoint_1` | – | – | the descriptors (`chuffy_info`, `cab_info`, `glow_info`); Chuffy's handlers getter is `func_80108EE8` (4a g3's third table), the others `func_80108ED0` | – | the registry's rows | – |
| C2 | `chchuffy_entrypoint_1` (the levitation pose; called by the glow) | Chuffy's block (R-other: `ChuffyBlock` named), state | `actor_of_marker(marker)`; point := block's `cab_point`; angles: x := 90 − pitch from `cab_point` to `tail_point` (`func_800F1828`), y := the yaw between them (`func_800F1DF4`), z := 0; returns state < 4 | the state compared as a signed number | states 0..3 and not | – | – |
| C3 | `80800398` (levitate) | block | the pose as C2 from the own block; C15 | – | – | – | – |
| C4 | `80800410` (respawn a puff) | puff `i` | velocity := (random(−13, 13), random(10, 20), random(−13, 13)); **rise[i].x** := random(250, 450) [the C's second view of the array starts one word lower: its `[i][1]` is this row's x; C6 steps `.y`: kept, Q-5c4-2]; point := `smoke_origin` + z 25; scale := random(0.2, 0.4); timer := random_int(185, 250); frame := random_int(0, 6) | the draws in this order (`func_800DC178` floats, `func_800DC128` ints) | `i` 0..9 | 7 random draws | – |
| C5 | `80800524` (smoke set-up) | block, the marker's prop record | `puff_model` := 0x9DD; C4 for 0..9; the prop record's bits 7..3 of byte 10 := 3 (Q-5c4-3) | – | – | – | – |
| C6 | `8080059C` (the puffs) | block, `kind_value` (the cursor) | `dt := frame_delta`; per puff: timer < 10: respawn window > 0 → C4; else rise[i].y := 0, velocity zeroed, point := `smoke_origin`, scale 0. Timer ≥ 61 → scale + 0.12; else rise.y − 10, scale × 0.9. Timer −= random_int(6, 12); velocity.x += rise.y × dt; velocity.y, .z × 1.1; drawn := point + velocity. Then `puff_timer` > 0 → C4(cursor), cursor + 1, cursor 10 → window 0.2, cursor 0; `whistle_volume` := random(27000, 30000); else window −= `frame_delta` (a second read) | the cursor in the nine-bit field; the comparison of the timer signed | cursor 0..9; timers around 10 and 61 | random draws per frame | – |
| C7 | `80800818` (board text) | bit 30 | `say(marker, text, options | 4, position, 0x6F)`; bit 30 := 1 | – | – | – | – |
| C8 | `80800864` (Chuffy's message hook) | partner | `AFTER_LOOP`: `spawn_at_actor(CAB)` [unchecked: G1]; Chuffy's partner := the cab's marker, the cab's := Chuffy's. `TOUCHED` (argument: the toucher's marker): partner set, the toucher's `kind_id` 0 (a player): by the touched part (marker +0x18 bits 20..17, Q-5c4-3): 1 → the cab's latch := 1; `player_is(1)` (`func_80090178`) → `skip_section(1)` [`_gcsectionskip_entrypoint_1(0, 0, 0, 1, 0)`]; else bit 30 clear → C7(0x121E, 0). 2 → the cab's bit 19 := 1; `player_is(−1)` → `skip_section(2)`. Reply 1; others 0 | – | parts 1, 2, other; kind 0 and not | – | – |
| C9 | `808009CC` (update) | state, block | 1: flag 0x9DE → `store_progress_flag(0x9DE, false)`, `start_node_camera(marker, None, 0, 0)`, `set_main_player_control_lock_at(2, steam_point)` [`func_80090734`], C14, C18(2), engine volume 0, `defer_call(SpawnChuffyGlow, marker)` (D3). 2: C3. 3: C3; set 0x95 and 0x4ED; the cab: `set_model(CAB_MODEL_FREE 0x87A, its animation word)`, collidable; `has_passed` 0.73 or 0.75 → `start_shake_at(2, 100, 0.65, engine_point)`, one-shot (row A); timed one-shots (rows B, C at 0.9, 0.95); `timer` < 0.1: `random_float` < 0.04 → one-shot D at `cab_point`; else timer < 0.95 and draw < 0.04 → one-shot E; `has_passed(0.95)` → `store_progress_flag(0x9DF, true)`. 4: C3; the effect's `progress` < 0.05 → `release_magic_effect(1)` [`_sumumbofx_entrypoint_1`], C18(5); then as 5. 5: volume < 20000 → + 250. 6: `puff_timer` ≤ 0 → C18(7). 7: volume > 10000 → − 250; stopped → `store_progress_flag(0x66B, true)`; 0x6B7 → `end_cutscene`, `release_pod_camera`; else `start_cutscene_at(station_map(station_index(Destination)), −1, 0x70)` [G2], `func_800FE844(0)`, `func_800FE734(0)`. 8: `timer` > 0.75 → volume up as 5; bit 30: timer > 0 → − `frame_delta`; else C17 false → `end_cutscene`, `release_pod_camera`; C18(5). Bit 30 clear and stopped → bit 30, timer 2. Then by `animation_id`: 0x99 → C12, 0x9A → C11. Last: `puff_timer` −= `frame_delta` | the 4 falls into 5 [kept: a helper for 5's step called from 4] | states 1..8, other; volume at the bounds; the random draws | the random draws as C4 | – |
| C10 | `80800EF4`, `80800F54` (station cameras) | – | station := `station_index(CurrentMap)` [G3]; the row's arrival (column 2) / leaving (column 3) node ≠ −1 → `start_node_camera(marker, None, node, 0x2830)`; the leaving one also `show_map_intro_text(true)` (4b `chintrotext_entrypoint_2`) | – | node −1 and not | – | – |
| C11 | `80800FBC` (pulling out, animation 0x9A) | block | `random_float` < 0.25 → C24(1); C6; `timer_within(0.65, 0.72)` → C25; C26; C27; `first_passed(row F)` → one-shot G at `spark_point`, C23(5), `puff_timer` := 0.3; `first_passed(row H)` → one-shot G; `has_passed` 0.925 or 0.965 → one-shot I at `steam_point`, C22(5); `has_passed(0.7)` → `puff_timer` := 3; timed one-shot J at `cab_point` (0.88) | – | – | the draw | – |
| C12 | `8080115C` (running, animation 0x99) | block | `random_float` < 0.25 → C24(1); C26; C6; state ≠ 5 (read as the halfword's bits 15..10): `timer_within(0.21, 0.31)` → C25; C27; rows K, L as C11's F, H; `has_passed` 0.02 or 0.035 → as C11's steam; 0.59 or 0.49 → one-shot J at `engine_point` | the order of C26 and C6 differs from C11 [kept] | state 5 and not | – | – |
| C13 | `8080130C` (start the levitation) | block 1 | `acquire_magic_effect(1, 0x41, pad_model)` [`_sumumbofx_entrypoint_0` with `_chmumbopad_entrypoint_0(0)` as `i16`]; `start` [`_2`]; `set_radius(2.25)` [`_24`]; `set_rise(3)` [`_15`]; `set_colours(range, low, colour)` [`_12`; three ROM rows] | the pad model narrowed to `i16` | – | – | – |
| C14 | `808013E8` (the levitation step) | block 1, state, local | four `add_beam(effect, radius, height, from, to, offset, point, angles)` [`_6`; the offsets: two code literals, zero, two literals]; state 2: `is_ready` [`_27`] and `reached(4.6)` [`_5`] → `set_fall(4)` [`_18`], C18(3); state 3: `has_passed(0.8)` → `queue_glowbo_reward` [5a-5, `_chglowbo_entrypoint_6`]; stopped → `set_fade(2)` [`_16`], C18(4), `set_main_player_control_lock(0)`. Then target := local words 0..2 + y 500 [never written by the TU: the zeroed block's point], `set_target` [`_11`], `update` [`_14`] | `player_or_camera_position` is called first and its result unused [kept: a call with effects on nothing; dropped, §9] | states 2, 3, other | – | – |
| C15 | `8080167C` (stop the arrival cutscene) | – | `cutscene_runs(0x72)` → `release_pod_camera`, `func_800D9290`, `finish_cutscene` [`_21`], returns the map unchanged; else returns 0xD0 [O6: the C writes through the caller's pointer] | – | runs and not | – | – |
| C16 | `808016D0` (story cutscene at a station) | – | map 0xEC: 0x98 set, 0x588 and 0x8A clear → C15, `start_cutscene_at(0xEA, that map, 0x1F)`, true. Map 0x114: 0x588 → C15, `(0x114, −1, 0x35)`, true; else 0x189 and 0x15E → C15, `(0x114, −1, 0x38)`, true. False | the map passed as the C15 result (0xEC or 0xD0) | each branch | – | – |
| C17 | `808017D4` (set state) | state, bit 30, block | current state 5 → not collidable; `play_animation(state)`; by the state read back: 6 → C10 arrival, `puff_timer` := 1.2; 8 → `store_progress_flag(0x6E4, progress_flag(0x6B7))`, `replace_progress_flag(0x6B7, false)` was set → `start_cutscene(current_map, 0x72)`; bit 30 := 0; C10 leaving; `arrive_at_current_station` (L8 F3); 5, 1 → collidable | – | states 1, 5, 6, 8, other | – | – |
| C18 | `808018F8` (place at the station) | – | station := `station_index(CurrentMap)` [G3]; its here flag → `sent_elsewhere` → C17(6) else C17(5); else its destination flag → C17(8); else `delete_actor` | – | each branch | – | – |
| C19 | `808019A4` (draw) | position, block | position zeroed (each draw: the model is in map space); block 1 present → `set_env_colour(v, 255, v, 255)` with v := the effect's `glow` [`_10`]; `standard_draw`; the bone points: 7 → `smoke_origin`, 5 → `spark_point`, 8 → `engine_point`, 4 → `steam_point`, 10 → `cab_point`, 9 → `tail_point` (`model_points`, `func_800DBEFC`, in this order); block 1 → `draw_magic_effect`; state ≥ 6: the sprite batch (`func_800E2588(1)`, `begin(asset(puff_model))`, per puff `sprite(frame, drawn, (s, s, s), timer as shade)`, `end`) | the shade is the timer word | states < 6, ≥ 6 | – | – |
| C20 | `80801B8C` (first update) | block | handles 0, `whistle_volume` 0, volume 20000, `unread_48` := 1 [written, never read]; C5; map 0xD7 and `station_index(Here)` none → C17(1) or C17(5) by 0x95; else C18; lifecycle bit 17 clear → `defer_message(0)` | – | the map and not | – | – |
| C21 | `80801C78` (on remove) | block | each handle ≠ 0 → `stop_sound(handle)` [`func_800C2FDC`], 0; block 1 present → `release_magic_effect(1)` | – | – | – | – |
| C22–C24 | `80801CF8`, `80801D3C`, `80801D94` | block | `emit_particles(point, None, 1, count, script)`: steam at `steam_point`; sparks at `spark_point` only when `frame_flag`; the burst at `spark_point` | – | – | – | – |
| C25 | `80801EAC` (chug) | handle 0 | handle 0 := `update_loop_sound_at(handle, engine_point, true, row, territory bit 0)` [`_subaddieaudioloop_entrypoint_7`] | – | – | – | – |
| C26 | `80801F04` (engine) | handle 1 | none → `play_source(None, engine_point, row)` (`func_800C4350`); else `set_source_volume(handle, volume as i32)` [`func_800C3058`], `play_source(handle, engine_point, None)` | truncation to `i32` | – | – | – |
| C27 | `80801DDC` (whistle) | sound source, block | none → `play_source(None, smoke_origin, row)`; else `whistle_volume` > 2000 and `frame_flag` → volume, position; `whistle_volume` −= 1000 | truncation | – | – | – |
| C28 | `80801F84` (the cab's first update) | position | position zeroed | – | – | – | – |
| C29 | `80801FA4` (the cab's message hook) | model, bit 30 | `ACTIVATED`: `set_model(0x87A or 0x879 by 0x95, its animation word)`, `set_collidable(0x95)`. `DIALOG_ENDED`: bit 30 := 0 [never set on the cab]. `TOUCHED`: C30. Reply 1; others 0 | – | – | – | – |
| C30 | `80802060` (put the player off) | – | p := `player_of_marker(toucher)` (Q-5c4-3); `is_stable(p)` [`func_800F6C5C`] and `standing_on(p)` = the cab's marker → `position_of(p)`; the stop prop 0x4FB near it (`first_prop_near(row, point)`, `_gccubesearch_entrypoint_6`) → its position; else C2 with the cab's partner, the point moved 500 along the cab's yaw (yaw − 180 when the player's z < the point's z) [K&R: 500's bits, D], x := the player's x; `put_player_at(p, point)` [`func_800F77E8`] | C2's result and angles unused | prop found and not; z each side | – | – |
| C31 | `80802164` (the cab's update) | collidable, latch, bit 19 | `replace_prop_flag(!dialog_may_start-like: func_800DB9B0() == 0)`; 0x95: the player within the cab's cylinder (`within_cylinder(player, 130, box)`, `func_800F0064`) and between its two heights → `push_player(main, from, to, 80, 2, 2, 0)` [`func_800F7F00`]; latch and not `player_is(1)` → `keep_player_out_of_box(box A)` [`func_8008FA94`]; bit 19 and not `player_is(−1)` → box B | the boxes are ROM rows | each branch | – | – |
| C32 | `80800180_chchuffyglow` (the glow's update) | local, state, latch, alpha, block | C2(partner) into local (result dropped); state 1: timer ≤ 0 → alpha < 253 → alpha + 3, else state := 2 (the number only, no animation: `set_state_number`); else timer −= `frame_delta`. 2: latch clear → state 3. 3: alpha ≥ 7 → − 7; else `delete_actor`. Latch := C2 again. The centre := point × 1/150 + offset; the camera point; per bone i 0..4: point := the local point rotated by the angles with the offset ((i − 1.75) × 750) [`func_800EF4E4`]; rotation := `angles_to(local point, camera)` with y + 90, z := 180 − x, x := 0; scaled and moved by the vertex row | – | states 1..3; alpha bounds 6/7, 252/253 | – | – |
| C33 | `80800000_chchuffyglow` (the glow's draw) | block | `animation_of(actor)`, `set_pose_from_rotation(zero)` [`func_80102780`], the pose's bones: 3 := centre; 0x2A + i := point i, rotation i as a quaternion (`func_800D93A0`); `set_blend(2)`, `set_alpha(alpha)`, `set_pose`, `draw_model(zero, zero, scale, 0, the marker's model)` [`func_800DE448`] | – | – | – | – |
| C34 | `80800484_chchuffyglow` | – | nothing (empty on-remove) | – | – | – | – |
| C35 | `8080048C_chchuffyglow` (first update) | alpha, timer, latch | alpha 0, timer 5, latch := 1 (byte +0x65 bit 4) | – | – | – | – |
| C36 | `chchuffyglow_entrypoint_0` (the deferred spawn) | – | `actor_of_marker(the argument)` [K&R: the call has no argument, the register holds the marker: D]; `spawn_at_actor(GLOW)` [G4]; the glow's partner := the argument's marker | – | – | – | – |

G rows (O5: the port panics with a unique message; DEVIATIONS rows as
glitch candidates): **G1** C8 spawn none: "chuffy: no cab spawned";
**G2** C9 state 7 with no destination flag set (L8's note: the index −1
reaches `station_map`): "chuffy: leaving without a destination";
**G3** C10/C18 on a map that is no station: "chuffy: map is no station";
**G4** C36 spawn none: "chuffy glow: not spawned".

Exceptions: O6 for C15 (the map returned, not written). O9: no stop
points.

## 3. State (ids T)

- No state in `Content` beyond the ROM tables: **T1 `ChuffyData`**
  (`Content::npc.chuffy_data`): the sound rows A to L and their times
  (`TimedSound`), the particle scripts (steam, sparks, burst), the
  whistle and engine rows, the levitation colours, the cab's boxes and
  cylinder, the stop-prop search row, the glow's vertex rows and offset.
  The station table is L8's (`ChuffyTables`).

## 4. Types (ids T)

```rust
// chuffy.rs
/// T2. Data block 0 (0x2AC bytes; R-block). Offsets in the doc comments.
pub struct ChuffyBlock {
    pub chug_sound: SourceId,          // +0x00
    pub engine_sound: SourceId,        // +0x01
    pub engine_volume: f32,            // +0x04
    pub spark_point: Vec3,             // +0x08 bone 5
    pub smoke_origin: Vec3,            // +0x14 bone 7
    pub engine_point: Vec3,            // +0x20 bone 8
    pub steam_point: Vec3,             // +0x2C bone 4
    pub puff_timer: f32,               // +0x38
    pub whistle_volume: f32,           // +0x3C
    pub unread_40: [u32; 2],
    pub unread_48: f32,                // written 1.0, never read
    pub cab_point: Vec3,               // +0x4C bone 10
    pub tail_point: Vec3,              // +0x58 bone 9
    pub puffs: [SmokePuff; 10],        // struct of arrays in the C (+0x64 … +0x27C)
    pub respawn_window: f32,           // +0x278
    pub unread_2a4: u32,
    pub puff_model: i32,               // +0x2A8
}
/// One puff (the C keeps each field as an array of ten).
pub struct SmokePuff { pub point: Vec3, pub drawn: Vec3, pub velocity: Vec3,
    pub rise: Vec3, pub scale: f32, pub frame: u8, pub timer: i32 }
/// T3. The local block: words 0..2 read by C14 only (R-local).
pub struct ChuffyLocal { pub point: Vec3, pub unread: [u32; 5] }
/// T4. The glow's local block (C2 writes it) and data block 0 (0x98).
pub struct GlowLocal { pub point: Vec3, pub unread_24: u32, pub angles: Vec3, pub unread_34: u32 }
pub struct GlowBones { pub centre: Vec3, pub points: [Vec3; 5], pub rotations: [[f32; 4]; 5] }
pub mod states { /* FROZEN 1, LIFTED 2, LANDING 3, STARTING 4, IDLE 5,
                    ARRIVING 6, LEAVING 7, ARRIVED 8 */ }
pub mod glow_states { /* FADE_IN 1, SHOWN 2, FADE_OUT 3 */ }
```

Catalogue: `ChuffyBlock`, `SmokePuff`, `ChuffyLocal`, `GlowLocal`,
`GlowBones`, `ChuffyData`; the block 1 is 4d L5's `MagicEffect`.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chchuffy_entrypoint_0` | `chuffy_entry`, `chuffy_info` | ported | C1 | fixed |
| F2 | `chchuffy_entrypoint_1` | `levitation_pose(world, chuffy: Option<MarkerId>) -> (Vec3, Vec3, bool)` [O6] | ported | C2 | fixed |
| F3 | `chchuffy_entrypoint_2` | `cab::cab_entry`, `cab_info` | ported | C1 | fixed |
| F4 | `80800398` | `levitate` | ported | C3 | preferred |
| F5 | `80800410` | `respawn_puff(world, actor, puff: usize)` | ported | C4 | fixed |
| F6 | `80800524` | `init_smoke` | ported | C5 | fixed |
| F7 | `8080059C` | `update_smoke` | ported | C6 | fixed |
| F8 | `80800818` | `say_board_text(world, actor, text, options)` | ported | C7 | preferred |
| F9 | `80800864` | `on_message` | ported | C8 | fixed |
| F10 | `808009CC` | `update` | ported | C9 | fixed |
| F11 | `80800EF4`, `80800F54` | `arrival_camera`, `leaving_camera` | ported | C10 | fixed |
| F12 | `80800FBC`, `8080115C` | `pulling_out_effects`, `running_effects` | ported | C11, C12 | fixed |
| F13 | `8080130C` | `start_levitation` | ported | C13 | fixed |
| F14 | `808013E8` | `update_levitation(world, actor, point: &Vec3, angles: &Vec3)` | ported | C14 | fixed |
| F15 | `8080167C` | `stop_arrival_cutscene(world, map: i32) -> i32` | ported [O6] | C15 | fixed |
| F16 | `808016D0` | `start_story_cutscene(world) -> bool` | ported | C16 | fixed |
| F17 | `808017D4` | `set_state(world, actor, state: AnimationIndex)` | ported | C17 | fixed |
| F18 | `808018F8` | `place_at_station` | ported | C18 | fixed |
| F19 | `808019A4` | `draw` | ported | C19 | fixed |
| F20 | `80801B8C` | `first_update` | ported | C20 | fixed |
| F21 | `80801C78` | `on_remove` | ported | C21 | fixed |
| F22 | `80801CF8`, `80801D3C`, `80801D94` | `emit_steam`, `emit_sparks`, `emit_burst` (`count: i32`) | ported | C22–C24 | fixed |
| F23 | `80801EAC`, `80801F04`, `80801DDC` | `update_chug`, `update_engine_sound`, `update_whistle` | ported | C25–C27 | fixed |
| F24 | `80801F84` | `cab::first_update` | ported | C28 | fixed |
| F25 | `80801FA4` | `cab::on_message` | ported | C29 | fixed |
| F26 | `80802060` | `cab::put_player_off(world, actor, toucher: MarkerId)` | ported | C30 | fixed |
| F27 | `80802164` | `cab::update` | ported | C31 | fixed |
| F28 | `80800180_chchuffyglow` | `glow::update` | ported | C32 | fixed |
| F29 | `80800000_chchuffyglow` | `glow::draw` | ported | C33 | fixed |
| F30 | `80800484_chchuffyglow` | `glow::on_remove` (empty) | ported | C34 | fixed |
| F31 | `8080048C_chchuffyglow` | `glow::first_update` | ported | C35 | fixed |
| F32 | `chchuffyglow_entrypoint_0` | `glow::spawn_glow(world, owner: MarkerId)` (the `DeferredCall::SpawnChuffyGlow` target) | ported | C36 | fixed |
| F33 | `chchuffyglow_entrypoint_1` | `glow::glow_entry`, `glow_info` | ported | C1 | fixed |

39 originals (33 of `uffy.c`, 6 of `uffyglow.c`), all ported, none
merged, split or dropped; rows with two or three originals are separate
functions each with its alias. Bundles: `ChuffyWorld` (ActorWorld,
ContentWorld, ProgressWorld, CutsceneWorld, CameraWorld, PlayerWorld,
ManagerWorld, TransitWorld, SoundWorld, RenderWorld, FrameworkWorld,
EngineWorld, SpatialWorld, SectionSkipWorld, the magic effect's world);
the glow's `ChuffyGlowWorld` (ActorWorld, RenderWorld, FrameworkWorld,
EngineWorld, the camera).

## 6. The cut

`chuffy.rs` with inline `cab` and `glow` modules (one file: the glow
reads Chuffy's block type, the cab C2).

## 7. Idioms

- C4: one `SmokePuff` per index; `rise.x` written by C4, `rise.y` read and
  written by C6 (the C's two views; Q-5c4-2). The draw's shade is the
  puff's `timer`.
- C9: state 4 runs its own arm and then 5's (`fn engine_up(block)` called
  from both arms).
- C19 zeroes the position in the draw, as the C (the model is in map
  space).

## 8. Names (ids N)

N1 actors `CAB` (0x316), `GLOW` (0x30E); models `CAB_MODEL_FREE` (0x87A),
`CAB_MODEL_FROZEN` (0x879), `PUFF_MODEL` (0x9DD). N2 flags
`LEVITATE` (0x9DE), `LANDED` (0x9DF), `CHUFFY_FREE` (0x95), the station
flag 0x4ED, `LEFT_ONCE` (0x66B), `RIDING` (0x6B7), `ARRIVED_RIDING`
(0x6E4), the story flags of C16 (0x98, 0x588, 0x8A, 0x189, 0x15E). N3
texts `BOARD_TEXT` (0x121E). N4 cutscenes 0x70, 0x72, 0x1F, 0x35, 0x38.
N5 maps 0xD7 (the mine station), 0xEC, 0x114, 0xD0, 0xEA.

## 9. For the specification and the adapter

- C4, C6, C9, C11, C12: random draws (the RNG stub records them).
- C14: `player_or_camera_position`'s call is dropped (its result unused;
  a read, PORTING_GUIDE §6.7).
- C19: the bone points are written by the draw; the specification
  compares the block after the draw.
- G1 to G4: inputs that reach them (a spawn failure; no destination flag;
  a map without a station row).
- DEVIATIONS note (P1-13, Q-5c4-2): the smoke block's two views are
  reproduced, not fixed: C4 writes `rise.x`, C6 steps `rise.y` (defined
  behaviour, the oracle's).

## 10. Considered and rejected

- The smoke as the C's struct of arrays: rejected for `[SmokePuff; 10]`
  (the same fields; the draw and C6 walk by puff).
- "Fixing" C4's `rise.x` to `.y`: rejected (behaviour; Q-5c4-2).

## 11. Open questions

- **Q-5c4-1** (against 5c-2 `groggy.md` C15, `styracosaurus_children.md`
  C4): `func_800CB3E0` is 4c g6 F1's `state(slot)`; 5c-2 wrote
  `events(argument)`. This group plans `state`; the coordinator aligns
  5c-2's rows.
  **Settled (2026-12-12, P4-02):** `func_800CB3E0` is 4c g6 F1 `state`;
  5c-2's rows (`groggy.md` C15, `styracosaurus_children.md` C4, and the
  sick child's C7) now say `state`.
- **Q-5c4-2**: Chuffy's smoke block has two struct views in the decomp;
  the respawn writes the rise one word below where the update reads it
  (x against y). Planned as the C (`rise.x` written, `rise.y` stepped);
  recommendation: keep (a DEVIATIONS note, not a fix). Also: kind 0x316
  is planned as `chuffy::cab` (an invisible boarding volume with the
  cab models), not as "the cab door" of the decomp's comments.
  **Answered (2026-12-12, P1-13):** keep: the two views are reproduced
  (`rise.x` written, `rise.y` stepped) with a DEVIATIONS note, not a fix
  (§9); `chuffy::cab` as planned.
- **Q-5c4-3** (against 4a / F, P3-19): the views of §0.3 marked unnamed:
  lifecycle bits 17, 29, 31; ids bits 31..21; territory bits 9..4 and
  16; behaviour bit 20; marker +0x18 bits 20..17, +0x1A bits 15..5
  (`player_of_marker`), +0x20; the prop record byte; a setter of the
  state number without an animation (the glow).
  Recommendation: neutral accessors as P3-19's, named by the owner.
  **Answered (2026-12-12, P1-17):** one neutral accessor per field or
  bit range, named by position, in 4a's flag table (all of this list is
  in P1-17's merged list; wave-4 change: part A's work item); the kinds
  wrap private views (§0.3); the state number's setter without an
  animation is `set_state_number` (P1-19, shared with 5d-4's power hut
  light).
- **Q-5c4-4** (D1, against 4b-1 / 4d L8): `TransitWorld` carries L8's
  four functions and a row accessor of the station table for Chuffy's
  kind; recommendation as planned.
  **Answered (2026-12-12, P2-26):** as planned: `TransitWorld` for L8's
  station functions, the names into 4b's blocks as (P) (wave-4 change:
  part A's work item).

## Group report

Group planner 5c-4 (escorts), 2026-11-21. Scope complete: 150 of 150
functions planned in nine units.

### Per unit

| Unit | Planned | Ported | Merged | Split | Deferred | Dropped | O6/O7 exceptions | G rows | Own questions | Compiled |
|---|---|---|---|---|---|---|---|---|---|---|
| [chuffy.md](chuffy.md) | 39 | 39 | 0 | 0 | 0 | 0 | O6: C15 (the map returned, not written) | G1–G4 | Q-5c4-1..4 | yes |
| [sabreman.md](sabreman.md) | 27 | 23 | 4 (into 5c-5's `dialog_shot`, thin wrappers carry the aliases) | 0 | 0 | 0 | none | G1–G3 | none | yes |
| [gobi.md](gobi.md) | 17 | 17 | 0 | 0 | 0 | 0 | none | G1 | none | yes |
| [heggy.md](heggy.md) | 13 | 13 | 0 | 0 | 0 | 0 | none | G1–G3 | Q-5c4-5 | yes |
| [dippy.md](dippy.md) | 13 | 13 | 0 | 0 | 0 | 0 | none | G1 | Q-5c4-6 | yes |
| [floaty.md](floaty.md) | 12 | 12 | 0 | 0 | 0 | 0 | none | G1–G2 | none | yes |
| [roysten.md](roysten.md) | 9 | 9 | 0 | 0 | 0 | 0 | none | none | none | yes |
| [george_ice_cube.md](george_ice_cube.md) | 8 | 8 | 0 | 0 | 0 | 0 | none | none | none | yes |
| [transparent_fish.md](transparent_fish.md) | 12 | 12 | 0 | 0 | 0 | 0 | none | G1 | Q-5c4-7 | yes |

"Compiled" means the unit's declarations (`workers/p5/g5c4/src/npc/
<unit>.rs`, package `plan_5c_4`) pass `cargo check`; no test, gate or
fuzzer was run (none allowed).

**Not checked** (per unit, the same kinds): the assembly behind the K&R
notes (§0.2: float bits through integer registers, calls without their
argument) is inferred from the C and the o32 rules, not read in the
disassembly; the callee names marked provisional (§0.6 D4–D9, D11, D13)
are not confirmed by their owners; the decomp's struct views (Chuffy's
smoke block, Q-5c4-2) are taken as the C has them; the calls that
pass an argument the callee does not read (`_capod_entrypoint_14(actor)`,
`_subaddieskeleton_entrypoint_3` with a fourth argument) are taken as
having no effect of it, from the callees' plans, not the assembly.

### Questions

| Id | Unit | Against | Short |
|---|---|---|---|
| Q-5c4-1 | chuffy §0.5 | 5c-2 (`groggy.md` C15, `styracosaurus_children.md` C4) | `func_800CB3E0` is 4c g6 F1 `state`, 5c-2 wrote `events`; floaty and sabreman plan `state` |
| Q-5c4-2 | chuffy | – | Chuffy's smoke block's two views (rise.x written, rise.y stepped): keep; 0x316 as `chuffy::cab` |
| Q-5c4-3 | chuffy §0.3 | 4a / F (P3-19) | the unnamed views (lifecycle 17, 29, 31; ids 31..21; territory 9..4, 16; behaviour 20; marker +0x18, +0x1A (`player_of_marker`), +0x20; the prop byte; the bare state-number setter) |
| Q-5c4-4 | chuffy | 4b-1 / 4d L8 | `TransitWorld` for L8's station functions and rows |
| Q-5c4-5 | heggy | – | `HeggyPaths::words` holds path ids and egg markers: one array, two views |
| Q-5c4-6 | dippy | 5d-4 | the two shared particle scripts in `DippyData`; the pool's particle-end callback by path |
| Q-5c4-7 | transparent fish | coordinator | messages 1 and 2 have no sender in the group: provisional `RESUME`, `RESPAWN`. Sender: Bottles' revenge (`ch/evilspirit.c`, wave 6, 6-3); names settled with 6-3 (P4-09) |

All seven answered 2026-12-12 (P4-02, P1-13, P1-17, P2-26, P2-08, P3-04,
P1-03 with P4-09); each unit's §11 has the line.

Consistency with the round-1 groups: dialog shot as 5c-5's
`dialog_shot` (Sabreman merged; Heggy's and Dippy's helpers differ and
stay private, as 5c-2's Styracosaurus mother); message names as 5c-5's
§0.4 (§0.4 here); NPC conventions and stand-ins copied from 5c-2's crate
(`npc_standin.rs`, `standin_5c2.rs`); taxi passengers in 5c-2's form
(`*_passenger_handlers`, `place_passenger`, `pick_passenger_point`,
`taxi_event`). The one difference found is Q-5c4-1.

### For the coordinator

- **Shared types the group adds** (`standin_5c4.rs`): `TransitWorld` with
  `StationSearch` and `StationFlags` (Q-5c4-4); stand-ins `MagicEffect`,
  `ActorPalette`, `ActorLink`, `CarriedItem`, `TimedSound`, `DeferredCall`;
  marker traits `PaletteWorld`, `ItemCarryWorld`, `LinkWorld`,
  `MusicWorld`, `WaterFxWorld`, `SpellWorld`, `PathFollowWorld`,
  `SectionSkipWorld`, `ExploderWorld`; `player_of_marker` (Q-5c4-3). All
  are stand-ins for the owners' types (4a g1/g3 kit, 4d L5, `bt_audio`).
- **Questions against interface plans**: Q-5c4-1 (5c-2), Q-5c4-3 (4a /
  F), Q-5c4-4 (4b-1 / 4d L8), Q-5c4-6 (5d-4); demand D1–D13 (§0.6).
- **Content state**: `transparent_fish::FishItemTable` (the C's BSS, 20
  rows) and `sabreman::SabremanRules` (the approach record the update
  writes) live in `Content::npc` as state.

### The cut

| Unit | Modules | TUs | Functions | Lines (C) |
|---|---|---|---|---|
| chuffy | `chuffy`, `chuffy::cab`, `chuffy::glow` | `uffy.c`, `uffyglow.c` | 39 | 1,206 |
| sabreman | `sabreman`, `sabreman::rescued`, `sabreman::companion` | `sabreman.c` | 27 | 1,023 |
| gobi | `gobi::common`, `gobi::hailfire`, `gobi::witchy` | `gobi/common.c`, `gobi/hailfire.c`, `gobi/witchy.c` | 17 | 510 |
| heggy | `heggy` | `heggy.c` (without 5a-3's cover) | 13 | 585 |
| dippy | `dippy` | `dippy.c` (without 5d-4's pool) | 13 | 450 |
| floaty | `floaty` | `floaty.c` | 12 | 405 |
| roysten | `roysten` | `gold/fish.c` | 9 | 395 |
| george_ice_cube | `george_ice_cube` | `mricecube.c` | 8 | 298 |
| transparent_fish | `transparent_fish` | `transparentfish.c` | 12 | 459 |

All modules under `bt_game_content::actors::npc` (D-14). Plans:
`claude-workspace/wave5/plans/5c-4/<unit>.md`; declarations:
`workers/p5/g5c4/src/npc/<unit>.rs`.

### §3 documents read in full

The three briefs (`group_5c_4.md`, `group_b3_common.md`,
`planner_brief.md` below its first `---`); 5-0's `INTERFACE.md` with its
answers; `STAGE_F_RECORD.md`; 5c-5's `jolly_roger.md`; 5c-2's
`alien_family.md`; 5c-1's `jamjars.md` §0; ARCHITECTURE §4.3,
§4.12–4.16 and the decision log; PORTING_GUIDE §3, §6, §7, §8; RULES
(the ids); VERIFICATION §3; REVIEW_CRITERIA §4–5; QUESTIONS_W4_W5 lines
1–310; 4d L8's `chuffy.md`; 4c g6's `taxi_pack.md`. Partially: 4a's
`INTERFACE.md` kit tables and the 4a/4b/4c plans the name finder hit
(for callee names only). All twelve TUs of the group read in full, plus
the shared TUs' other parts where they touch the group.

### Scope not done

None. Out of scope as briefed: the other wave-5 groups (read only where
they touch this one), registry rows (Q-5-7), wave 4's modules.
