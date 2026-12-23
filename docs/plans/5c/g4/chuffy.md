# Plan: `actors::npc::chuffy::{self, glow}` (from `ch/uffy.c`, `ch/uffyglow.c`, decomp `dd255b2`; the cab is the inline module chuffy::cab of the mapped `chuffy`)

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `RESUME` → `Message::POSSESSED` (1); `RESPAWN` → `Message::RELEASED` (2). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-4 (2026-12-22):** §2 names in full and the heading
> gives the TUs; §2.1 gives main's items of the calls (where a row's
> word differs, §2.1 wins); the rows' message names, flag views and
> callee words of the record's §4 now say main's. The services trait is `ChuffyTrainServices` (D-W5-95); D1, D3, D4, D5, D6, D10 of §0.6 and the views of §0.3 now say main's items.
> Record `claude-workspace/wave5/coord/plancheck/PC_5c-4.md`.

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
| | 17 | `LifecycleFlags::pending_delete()` (main, `flags.rs`) | 4a's flag table | chuffy |
| | 16 | `visible()` / `set_visible` | 4a g3 | dippy, heggy (the egg), roysten, transparent fish (the item) |
| | 29 | `LifecycleFlags::player_driven()` (main) | 4a's flag table | transparent fish ("steered") |
| | 31 | `LifecycleFlags::blocks_routes()` (main) | 4a's flag table | transparent fish (cleared on the item) |
| ids +0x6C | 8..0 | `kind_value()` (5c-5 D2) | 5-0 | chuffy (the puff cursor), transparent fish (the item row) |
| | 31..21 | `ActorIds::placement()` (main) | 4a's flag table | transparent fish |
| territory +0x70 | 15..10 | `TerritoryFlags::kind_state()` / `set_kind_state` (main) | 5-0 | every kind; the glow writes it without an animation through `set_kind_state` (P1-17, P1-19, Q-5c4-3) |
| | 31..25 | `territory_group()` | 4a g3 | roysten, transparent fish |
| | 9..4 | `TerritoryFlags::territory_volume()` / `set_territory_volume(v)` (main; stores v + 1, so the C's raw 1 is `set_territory_volume(0)`) | 4a's flag table | transparent fish, dippy (written raw 1) |
| | 16 | **not on main** (D-W5-70 names it `territory_bit_16`; 5b-2's shovel adds it; the first lander adds it, D-W5-78; record M-5c4-1) | 4a's flag table | transparent fish (cleared on the item) |
| | 0 | `TerritoryFlags::sounds_are_positional()` (main) | 4a g1 | chuffy (the chug loop) |
| behaviour +0x74 | 30 | `talk_latched()` (P1-17; 5c-5 D3) | 4a's flag table | chuffy ("board text said" outside state 8, "leaving wait runs" in state 8), cab (cleared on `DIALOG_ENDED`, never set), gobi HFP ("0x12C3 said") |
| | 20 | `BehaviourFlags::has_blob_shadow()` (main) | 4a's flag table | sabreman (set in state 2, cleared in the first update), transparent fish (cleared on the item) |
| | 15..7 | `placement_value()` (the variant) | 4a g2 | floaty (slot, flag, row) |
| | 5 | `marker_fixed` | F | transparent fish (cleared on the item) |
| presentation +0x78 | 5 | `overlay_resident` (main: a private view of the kind, D-W5-56) | F / 4a | floaty, sabreman (on `ACTIVATED`: delete) |
| activity +0x7C | 12 | `drawn_this_frame()` | F | chuffy, transparent fish |
| actor +0x3C | – | `partner` (Q-5-5) | 5-0 | chuffy and cab (each other), glow (Chuffy), gobi HFP (the spawned 0x500), heggy (an egg), sabreman (the spell), companion (Sabreman) |
| actor +0x58 | – | `timer` (T25) | 5-0 | most kinds |
| actor +0x50, +0x54 | – | `target_pitch`, `target_yaw`; as words (T26) | 5-0 | floaty (pitch as a timer), sabreman (pitch as an `i32` hit count: T26), roysten (both as targets) |
| actor +0x5F | – | the actor's sound source (`SourceId`) | 4a g1 | chuffy, sabreman |
| actor +0x9B | – | the alpha (`Actor::alpha`, 4a) | 4a | floaty (written directly) |
| marker +0x18 | 20..17 | `Marker::contact_kind()` (main, `markers.rs`) | 4a's flag table | chuffy |
| marker +0x1A | 15..5 | `Marker::player()` (main; a `PlayerSlot`) | 4a's flag table | cab, george (the shooter) |
| marker +0x24 | 31..22 | `MarkerPacked::kind()` (main) | 4a's flag table | chuffy (the toucher is a player) |
| marker +0x14, +0x16 | – | the model and the animation word | 4a g2 | floaty, sabreman, heggy, chuffy |
| marker +0x20 | – | `Marker::centre.y` (main: +0x1E is the `ShortVec3` centre) | 4a's flag table | floaty (written −80) |
| marker → prop +0x0A | 7..3 | `CubePropFlags::frame()` / `set_frame` (main, `cube_prop.rs`) | 4a's flag table | chuffy (set to 3 at init) |

### 0.4 Messages the group reads or sends (P2-18)

| Id | Name | Owner | Notes |
|---|---|---|---|
| 0x01, 0x02 | `POSSESSED`, `RELEASED` (global, the 2026-12-19 erratum; on main) | 4a | the fish's handler (Q-5c4-7). Sender: Bottles' revenge (`ch/evilspirit.c`, wave 6, 6-3) |
| 0x0A | module constants (P1-01, P1-03: 0x0A has no global): `sabreman::companion::messages::WAKE` (Sabreman sends it); George's receiver 0x439 is 5d-3 U8's hot pool (`world::environments::hailfire_peaks::hot_pool`), whose plan names it `messages::CHANGE` (plan check 5c-4, PC-5c4-2) | this group / 5d-3 | sabreman to the companion; george to actor 0x439 with 999 |
| 0x0B | `SHOT_END` | 5a-1 | gobi HFP, dippy, sabreman |
| 0x18 | `DONE_WITH_EGG` | 5a-5 | floaty, heggy |
| 0x1F | `PRE_DRAW` | 4a g1 | floaty, sabreman |
| 0x29 | `RESOURCES_ACQUIRED` | 4a | sabreman (palette) |
| 0x2E, 0x2F | `DIALOG_ENDED`, `DIALOG_STEP` | 4a g3 | the halves as 5c-5 §0.4 |
| 0x32 | `PLAYER_NOTICE` | 4a g3 | heggy |
| 0x3D | `AFTER_LOOP` (`defer_message`'s argument) | 4a g2 | chuffy, gobi HFP, floaty, heggy, sabreman (arguments 0, 1), transparent fish |
| 0x3E, 0x40 | `TOUCHED`, `SHOT` | 4a g3 | chuffy, cab, gobi HFP, floaty, roysten, sabreman; sabreman, george |
| 0x44 | `PASSENGER_ID` | 4c g6 | floaty, sabreman |
| 0x48 | `sabreman::companion::messages::SPELL_FED` (P1-03: as is) | this group | sabreman to the companion |
| 0x49 | `MAP_LOADED` (4a g2 N47, P1-02) | 4a g2 | gobi HFP, george |
| 0x4B, 0x4C | `MUMBO_SPELL`, `SPELL_DONE` | 5a-2 | sabreman |
| 0x52 | `DIALOG_AIM_YOURSELF` | 5a-5 | gobi WW, heggy, roysten, sabreman, george |
| 0x57 | `DIALOG_FRAME_SHOT` (global, P1-03) | 5c-5 | heggy, sabreman |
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
`PassengerHandlers` (`floaty::passenger_handlers`,
`sabreman::passenger_handlers`; `PassengerRef` is the actor id); the place
hook queues 4c g6's `spawn_passenger` (services `queue_spawn_passenger(&[u32; 6])`,
5a `battery`'s name); the `PASSENGER_ID` handler is `taxi_event`. The
`_subaddietaxi_entrypoint_*` calls are services by 5a `battery`'s names
(plan check 5c-4: `taxi_start_flight`, `taxi_fly`, `taxi_can_pick_up`,
`taxi_restore`, `taxi_store_position`, `taxi_start_drop`, `taxi_drop`,
`taxi_claim`, `taxi_start_fade_in`, `taxi_fade_in`; the rows' bare names
mean these);
`func_800CB3E0` is F1 `taxi_state(slot)` (a `TaxiState`) and
`func_800CB698` F7 `set_state`. **Q-5c4-1**: 5c-2's `groggy.md` C15 and
`styracosaurus_children.md` C4 wrote `events(argument)` where the C calls
`func_800CB3E0`, which is F1's `state`, not `events` (`func_800CB518`);
this group plans `state`, and 5c-2's rows now say `state` (P4-02).

**4d L8's station table (Chuffy).** The four station functions of
`uffy.c` are L8's (`world::transit::chuffy`, a leaf of 4b-1's transit
root): Chuffy reaches them through `TransitWorld` (K4; DEMAND D1) and
reads the table's rows through it (`station_flags`, DEMAND). **Plan check
5c-4 (main):** the four are free functions of `world::transit::chuffy`
(`station_map`, `station_index(StationSearch)`, `arrive_at_current_station`,
`sent_elsewhere`), bound `StationServices: TransitState + RomWords`; the
rows are `world.transit().chuffy_tables.station_flags` (`StationFlags`).
The unit's trait takes `StationServices` as a supertrait (as L8's own
`ChuffyServices: StationServices + ActorWorld`) and calls them directly;
`TransitWorld` has none of them.

### 0.6 Demand of the group (R-up)

| Item | Original | Owner | Planned as | Units |
|---|---|---|---|---|
| D1 | `func_8080000C`, `_110`, `_1DC`, `_264` of `uffy.c`; the station rows | 4b-1 / 4d L8 | on main: `world::transit::chuffy::{station_map, station_index, arrive_at_current_station, sent_elsewhere}` (bound `StationServices`), the rows `transit().chuffy_tables.station_flags` (plan check 5c-4; was `TransitWorld::…`, P2-26, Q-5c4-4) | chuffy |
| D2 | the views of §0.3 named by position | 4a's flag table | neutral accessors (P1-17, Q-5c4-3) | most |
| D3 | `_chbaddiesetup_entrypoint_1` (a deferred call with a marker) | 4a g2 | on main `DeferredCalls::push(hook: DeferredHook<W>, words)`; services `defer_call(&mut self, hook: DeferredHook<Self>, words: &[u32])` (5a `crates`' name) with the glow's spawn `fn` as the hook (plan check 5c-4; no enum) | chuffy |
| D4 | `_sumumbofx_entrypoint_0, 1, 2, 5, 6, 8, 10, 11, 12, 14, 15, 16, 18, 22, 24, 27` | 4d L5 (`MagicEffect`) | `HealEffects`' services names (a supertrait, as 5a `SpellServices`), `magic_intensity`, `magic_is_finished` (5a); `_10`, `_11`, `_12` new methods (§2.1; record M-5c4-3) | chuffy |
| D5 | `_chmumbopad_entrypoint_0`, `_chglowbo_entrypoint_6` | 5a-2, 5a-5 | `MumboPadWorld::spell_target(pad) -> i16` (main), 5a-5's `queue_glowbo_reward` | chuffy |
| D6 | `_gcsectionskip_entrypoint_1`, `_glcutDll_entrypoint_21`, `_24`, `func_800FE734`, `func_800FE844`, `func_800D9290` | 4d L2 / L8, 4b | on main: `TransitWorld::use_map_exit`, `force_cutscene_warp`, `CutsceneWorld::start_cutscene_keeping_music`, `Music::set_theme_suspended` / `set_theme_hold`, `CutsceneWorld::park_all_players` (§2.1) | chuffy, gobi |
| D7 | the sound callees `func_800C4350`, `func_800C3058`, `func_800C2FDC`, `_subaddieaudioloop_entrypoint_4`, `_7`, `_subaddieaudioquick_entrypoint_3`, `_4`, the music `func_800FC618`, `func_800FCA90`, `func_800FCAE0` | 4a g1, `bt_audio` | `SoundWorld` / `MusicWorld` methods, provisional | chuffy, sabreman, floaty, gobi, george |
| D8 | the particle callees `func_800B53A4`, `func_800B5BE4`, `func_800BA22C`, `_450`, `_544`, `_930`, `_994`, `func_800E2588`, `_2594`, `_2720`, `_2A14` | 4a g1 (`bt_render`) | `RenderWorld` methods, provisional | chuffy, heggy, dippy, floaty, transparent fish |
| D9 | the kit's `subaddiepalette` 1 to 4, `subaddielink` 0, 1, 3, 4, `subaddieitem` 0, 2, 3, `subaddieDll` 4, 5, 6, 11, `subaddiejoy` 3, `subaddiesect` 0, 1, `subaddiefind` 2, `chbadshad` 2 | 4a g1 / g3 | provisional names in the rows; `subaddieDll` 4 is `reset_activity_radius(actor, clear)` (P2-25: the rows' former `kit::util::enable` renamed) | sabreman, heggy, gobi, fish, george, floaty |
| D10 | the passenger handlers of two kinds | 4c g6 | `floaty::passenger_handlers`, `sabreman::passenger_handlers` (5c-2's D11 form; the taxi calls by 5a `battery`'s services names) | floaty, sabreman |
| D11 | `func_800C7074` (an ability), `func_800D3EF4` (a cheat page), `func_800D0C78` (a jiggy), `func_800CF700` | 4b g4 / 5a-5 | on main `ProgressWorld::learn_ability_announced` / `CheatWorld::unlock_cheat`, `collectibles::registry::collect_jiggy`; `func_800CF700` by its original | heggy, roysten, dippy |
| D12 | the pool's `chdippy_entrypoint_2` (a particle-end callback) and the two shared scripts of `dippy.c` | 5d-4 | a `fn` path into 5d-4's pool module (R-hook); the scripts in 5d-4's `DippyPoolData` (Q-5c4-6, D-W5-103) | dippy |
| D13 | 4c's player callees no plan named for these uses: `func_800F71D4`, `func_800F8300`, `func_800F82D4`, `func_800F690C`, `func_800F77E8`, `func_800F7C0C`; 4b's `func_800CD08C`, `func_800CC63C`; 4a's `func_8010C964`, `func_8010BA80`, `func_8010262C`, `func_8010D23C`, `func_8010C500` | 4c, 4b, 4a | provisional names in the rows (`ready_to_throw`, `face_point`, `is_large`, `throw_from`, `send_interrupt`, `random_point_in_territory`, `territory_volume`, `move_with_collision`, `bone_overrides_of`, `player_free`, `player_near`) | floaty, roysten, george, transparent fish, dippy |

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
| C1 | `chchuffy_entrypoint_0`, `chchuffy_entrypoint_2`; `chchuffyglow_entrypoint_1` | – | – | the descriptors (`chuffy_info`, `cab_info`, `glow_info`); Chuffy's handlers getter is `func_80108EE8` (4a g3's third table), the others `func_80108ED0` | – | the registry's rows | – |
| C2 | `chchuffy_entrypoint_1` (the levitation pose; called by the glow) | Chuffy's block (R-other: `ChuffyBlock` named), state | `actor_of_marker(marker)`; point := block's `cab_point`; angles: x := 90 − pitch from `cab_point` to `tail_point` (`func_800F1828`), y := the yaw between them (`func_800F1DF4`), z := 0; returns state < 4 | the state compared as a signed number | states 0..3 and not | – | – |
| C3 | `func_80800398_chchuffy` (levitate) | block | the pose as C2 from the own block; C15 | – | – | – | – |
| C4 | `func_80800410_chchuffy` (respawn a puff) | puff `i` | velocity := (random(−13, 13), random(10, 20), random(−13, 13)); **rise[i].x** := random(250, 450) [the C's second view of the array starts one word lower: its `[i][1]` is this row's x; C6 steps `.y`: kept, Q-5c4-2]; point := `smoke_origin` + z 25; scale := random(0.2, 0.4); timer := random_int(185, 250); frame := random_int(0, 6) | the draws in this order (`func_800DC178` floats, `func_800DC128` ints) | `i` 0..9 | 7 random draws | – |
| C5 | `func_80800524_chchuffy` (smoke set-up) | block, the marker's prop record | `puff_model` := 0x9DD; C4 for 0..9; the prop record's bits 7..3 of byte 10 := 3 (Q-5c4-3) | – | – | – | – |
| C6 | `func_8080059C_chchuffy` (the puffs) | block, `kind_value` (the cursor) | `dt := frame_delta`; per puff: timer < 10: respawn window > 0 → C4; else rise[i].y := 0, velocity zeroed, point := `smoke_origin`, scale 0. Timer ≥ 61 → scale + 0.12; else rise.y − 10, scale × 0.9. Timer −= random_int(6, 12); velocity.x += rise.y × dt; velocity.y, .z × 1.1; drawn := point + velocity. Then `puff_timer` > 0 → C4(cursor), cursor + 1, cursor 10 → window 0.2, cursor 0; `whistle_volume` := random(27000, 30000); else window −= `frame_delta` (a second read) | the cursor in the nine-bit field; the comparison of the timer signed | cursor 0..9; timers around 10 and 61 | random draws per frame | – |
| C7 | `func_80800818_chchuffy` (board text) | bit 30 | `start_dialog(marker, text, options | 4, position, 0x6F)`; bit 30 := 1 | – | – | – | – |
| C8 | `func_80800864_chchuffy` (Chuffy's message hook) | partner | `AFTER_LOOP`: `spawn_at_actor(CAB)` [unchecked: G1]; Chuffy's partner := the cab's marker, the cab's := Chuffy's. `TOUCHED` (argument: the toucher's marker): partner set, the toucher's `kind_id` 0 (a player): by the touched part (marker +0x18 bits 20..17, Q-5c4-3): 1 → the cab's latch := 1; `main_player_has_transformation_in(1)` (`func_80090178`) → `use_map_exit(1)` [`_gcsectionskip_entrypoint_1(0, 0, 0, 1, 0)`]; else bit 30 clear → C7(0x121E, 0). 2 → the cab's bit 19 := 1; `main_player_has_transformation_in(−1)` → `use_map_exit(2)`. Reply 1; others 0 | – | parts 1, 2, other; kind 0 and not | – | – |
| C9 | `func_808009CC_chchuffy` (update) | state, block | 1: flag 0x9DE → `store_progress_flag(0x9DE, false)`, `start_node_camera(marker, None, 0, 0)`, `main_player_set_control_lock_at(2, steam_point)` [`func_80090734`], C14, C18(2), engine volume 0, `defer_call(SpawnChuffyGlow, marker)` (D3). 2: C3. 3: C3; set 0x95 and 0x4ED; the cab: `set_model(CAB_MODEL_FREE 0x87A, its animation word)`, collidable; `has_passed` 0.73 or 0.75 → `start_shake_at(2, 100, 0.65, engine_point)`, one-shot (row A); timed one-shots (rows B, C at 0.9, 0.95); `timer` < 0.1: `random_float` < 0.04 → one-shot D at `cab_point`; else timer < 0.95 and draw < 0.04 → one-shot E; `has_passed(0.95)` → `store_progress_flag(0x9DF, true)`. 4: C3; the effect's `progress` < 0.05 → `free_magic_effect(1)` [`_sumumbofx_entrypoint_1`], C18(5); then as 5. 5: volume < 20000 → + 250. 6: `puff_timer` ≤ 0 → C18(7). 7: volume > 10000 → − 250; stopped → `store_progress_flag(0x66B, true)`; 0x6B7 → `end_cutscene`, `main_release_pod`; else `start_cutscene_keeping_music(station_map(station_index(Destination)), −1, 0x70)` [G2], `func_800FE844(0)`, `func_800FE734(0)`. 8: `timer` > 0.75 → volume up as 5; bit 30: timer > 0 → − `frame_delta`; else C17 false → `end_cutscene`, `main_release_pod`; C18(5). Bit 30 clear and stopped → bit 30, timer 2. Then by `animation_id`: 0x99 → C12, 0x9A → C11. Last: `puff_timer` −= `frame_delta` | the 4 falls into 5 [kept: a helper for 5's step called from 4] | states 1..8, other; volume at the bounds; the random draws | the random draws as C4 | – |
| C10 | `func_80800EF4_chchuffy`, `func_80800F54_chchuffy` (station cameras) | – | station := `station_index(CurrentMap)` [G3]; the row's arrival (column 2) / leaving (column 3) node ≠ −1 → `start_node_camera(marker, None, node, 0x2830)`; the leaving one also `show_map_intro_text(true)` (4b `chintrotext_entrypoint_2`) | – | node −1 and not | – | – |
| C11 | `func_80800FBC_chchuffy` (pulling out, animation 0x9A) | block | `random_float` < 0.25 → C24(1); C6; `timer_within(0.65, 0.72)` → C25; C26; C27; `first_passed(row F)` → one-shot G at `spark_point`, C23(5), `puff_timer` := 0.3; `first_passed(row H)` → one-shot G; `has_passed` 0.925 or 0.965 → one-shot I at `steam_point`, C22(5); `has_passed(0.7)` → `puff_timer` := 3; timed one-shot J at `cab_point` (0.88) | – | – | the draw | – |
| C12 | `func_8080115C_chchuffy` (running, animation 0x99) | block | `random_float` < 0.25 → C24(1); C26; C6; state ≠ 5 (read as the halfword's bits 15..10): `timer_within(0.21, 0.31)` → C25; C27; rows K, L as C11's F, H; `has_passed` 0.02 or 0.035 → as C11's steam; 0.59 or 0.49 → one-shot J at `engine_point` | the order of C26 and C6 differs from C11 [kept] | state 5 and not | – | – |
| C13 | `func_8080130C_chchuffy` (start the levitation) | block 1 | `create_magic_effect(1, 0x41, pad_model)` [`_sumumbofx_entrypoint_0` with `_chmumbopad_entrypoint_0(0)` as `i16`]; `start` [`_2`]; `set_radius(2.25)` [`_24`]; `set_rise(3)` [`_15`]; `set_colours(range, low, colour)` [`_12`; three ROM rows] | the pad model narrowed to `i16` | – | – | – |
| C14 | `func_808013E8_chchuffy` (the levitation step) | block 1, state, local | four `add_beam(effect, radius, height, from, to, offset, point, angles)` [`_6`; the offsets: two code literals, zero, two literals]; state 2: `is_ready` [`_27`] and `reached(4.6)` [`_5`] → `set_fall(4)` [`_18`], C18(3); state 3: `has_passed(0.8)` → `queue_glowbo_reward` [5a-5, `_chglowbo_entrypoint_6`]; stopped → `set_fade(2)` [`_16`], C18(4), `set_main_player_control_lock(0)`. Then target := local words 0..2 + y 500 [never written by the TU: the zeroed block's point], `set_target` [`_11`], `update` [`_14`] | `player_or_camera_position` is called first and its result unused [kept: a call with effects on nothing; dropped, §9] | states 2, 3, other | – | – |
| C15 | `func_8080167C_chchuffy` (stop the arrival cutscene) | – | `cutscene_runs(0x72)` → `main_release_pod`, `func_800D9290`, `force_cutscene_warp` [`_21`], returns the map unchanged; else returns 0xD0 [O6: the C writes through the caller's pointer] | – | runs and not | – | – |
| C16 | `func_808016D0_chchuffy` (story cutscene at a station) | – | map 0xEC: 0x98 set, 0x588 and 0x8A clear → C15, `start_cutscene_keeping_music(0xEA, that map, 0x1F)`, true. Map 0x114: 0x588 → C15, `(0x114, −1, 0x35)`, true; else 0x189 and 0x15E → C15, `(0x114, −1, 0x38)`, true. False | the map passed as the C15 result (0xEC or 0xD0) | each branch | – | – |
| C17 | `func_808017D4_chchuffy` (set state) | state, bit 30, block | current state 5 → not collidable; `play_animation(state)`; by the state read back: 6 → C10 arrival, `puff_timer` := 1.2; 8 → `store_progress_flag(0x6E4, progress_flag(0x6B7))`, `replace_progress_flag(0x6B7, false)` was set → `start_cutscene(current_map, 0x72)`; bit 30 := 0; C10 leaving; `arrive_at_current_station` (L8 F3); 5, 1 → collidable | – | states 1, 5, 6, 8, other | – | – |
| C18 | `func_808018F8_chchuffy` (place at the station) | – | station := `station_index(CurrentMap)` [G3]; its here flag → `sent_elsewhere` → C17(6) else C17(5); else its destination flag → C17(8); else `delete_actor` | – | each branch | – | – |
| C19 | `func_808019A4_chchuffy` (draw) | position, block | position zeroed (each draw: the model is in map space); block 1 present → `set_env_colour(v, 255, v, 255)` with v := the effect's `glow` [`_10`]; `standard_draw`; the bone points: 7 → `smoke_origin`, 5 → `spark_point`, 8 → `engine_point`, 4 → `steam_point`, 10 → `cab_point`, 9 → `tail_point` (`model_points`, `func_800DBEFC`, in this order); block 1 → `draw_magic_effect`; state ≥ 6: the sprite batch (`func_800E2588(1)`, `begin(asset(puff_model))`, per puff `sprite(frame, drawn, (s, s, s), timer as shade)`, `end`) | the shade is the timer word | states < 6, ≥ 6 | – | – |
| C20 | `func_80801B8C_chchuffy` (first update) | block | handles 0, `whistle_volume` 0, volume 20000, `unread_48` := 1 [written, never read]; C5; map 0xD7 and `station_index(Here)` none → C17(1) or C17(5) by 0x95; else C18; lifecycle bit 17 clear → `defer_message(0)` | – | the map and not | – | – |
| C21 | `func_80801C78_chchuffy` (on remove) | block | each handle ≠ 0 → `finish_source(handle)` [`func_800C2FDC`], 0; block 1 present → `free_magic_effect(1)` | – | – | – | – |
| C22–C24 | `func_80801CF8_chchuffy`, `func_80801D3C_chchuffy`, `func_80801D94_chchuffy` | block | `create_from_script(point, None, 1, count, script)`: steam at `steam_point`; sparks at `spark_point` only when `drawn_this_frame`; the burst at `spark_point` | – | – | – | – |
| C25 | `func_80801EAC_chchuffy` (chug) | handle 0 | handle 0 := `update_source(handle, engine_point, true, row, territory bit 0)` [`_subaddieaudioloop_entrypoint_7`] | – | – | – | – |
| C26 | `func_80801F04_chchuffy` (engine) | handle 1 | none → `run_sound_script(None, engine_point, row)` (`func_800C4350`); else `set_source_volume(handle, volume as i32)` [`func_800C3058`], `run_sound_script(handle, engine_point, None)` | truncation to `i32` | – | – | – |
| C27 | `func_80801DDC_chchuffy` (whistle) | sound source, block | none → `run_sound_script(None, smoke_origin, row)`; else `whistle_volume` > 2000 and `drawn_this_frame` → volume, position; `whistle_volume` −= 1000 | truncation | – | – | – |
| C28 | `func_80801F84_chchuffy` (the cab's first update) | position | position zeroed | – | – | – | – |
| C29 | `func_80801FA4_chchuffy` (the cab's message hook) | model, bit 30 | `ACTIVATED`: `set_model(0x87A or 0x879 by 0x95, its animation word)`, `set_collidable(0x95)`. `DIALOG_ENDED`: bit 30 := 0 [never set on the cab]. `TOUCHED`: C30. Reply 1; others 0 | – | – | – | – |
| C30 | `func_80802060_chchuffy` (put the player off) | – | p := `player_of_marker(toucher)` (Q-5c4-3); `is_stable(p)` [`func_800F6C5C`] and `standing_on(p)` = the cab's marker → `position_of(p)`; the stop prop 0x4FB near it (`nearest_prop_with_ids_nearby(row, point)`, `_gccubesearch_entrypoint_6`) → its position; else C2 with the cab's partner, the point moved 500 along the cab's yaw (yaw − 180 when the player's z < the point's z) [K&R: 500's bits, D], x := the player's x; `throw_from(p, point)` [`func_800F77E8`] | C2's result and angles unused | prop found and not; z each side | – | – |
| C31 | `func_80802164_chchuffy` (the cab's update) | collidable, latch, bit 19 | `replace_prop_flag(!dialog_may_start-like: func_800DB9B0() == 0)`; 0x95: the player within the cab's cylinder (`is_point_in_circle_xz(player, 130, box)`, `func_800F0064`) and between its two heights → `offer_climb_at(main, from, to, 80, 2, 2, 0)` [`func_800F7F00`]; latch and not `main_player_has_transformation_in(1)` → `main_player_push_out_of_box(box A)` [`func_8008FA94`]; bit 19 and not `main_player_has_transformation_in(−1)` → box B | the boxes are ROM rows | each branch | – | – |
| C32 | `func_80800180_chchuffyglow` (the glow's update) | local, state, latch, alpha, block | C2(partner) into local (result dropped); state 1: timer ≤ 0 → alpha < 253 → alpha + 3, else state := 2 (the number only, no animation: `set_state_number`); else timer −= `frame_delta`. 2: latch clear → state 3. 3: alpha ≥ 7 → − 7; else `delete_actor`. Latch := C2 again. The centre := point × 1/150 + offset; the camera point; per bone i 0..4: point := the local point rotated by the angles with the offset ((i − 1.75) × 750) [`func_800EF4E4`]; rotation := `angles_to(local point, camera)` with y + 90, z := 180 − x, x := 0; scaled and moved by the vertex row | – | states 1..3; alpha bounds 6/7, 252/253 | – | – |
| C33 | `func_80800000_chchuffyglow` (the glow's draw) | block | `animation_of(actor)`, `rotation_angles(zero)` [`func_80102780`], the pose's bones: 3 := centre; 0x2A + i := point i, rotation i as a quaternion (`func_800D93A0`); `set_blend(2)`, `set_alpha(alpha)`, `set_pose`, `draw_model(zero, zero, scale, 0, the marker's model)` [`func_800DE448`] | – | – | – | – |
| C34 | `func_80800484_chchuffyglow` | – | nothing (empty on-remove) | – | – | – | – |
| C35 | `func_8080048C_chchuffyglow` (first update) | alpha, timer, latch | alpha 0, timer 5, latch := 1 (byte +0x65 bit 4) | – | – | – | – |
| C36 | `chchuffyglow_entrypoint_0` (the deferred spawn) | – | `actor_of_marker(the argument)` [K&R: the call has no argument, the register holds the marker: D]; `spawn_at_actor(GLOW)` [G4]; the glow's partner := the argument's marker | – | – | – | – |

G rows (O5: the port panics with a unique message; DEVIATIONS rows as
glitch candidates): **G1** C8 spawn none: "chuffy: no cab spawned";
**G2** C9 state 7 with no destination flag set (L8's note: the index −1
reaches `station_map`): "chuffy: leaving without a destination";
**G3** C10/C18 on a map that is no station: "chuffy: map is no station";
**G4** C36 spawn none: "chuffy glow: not spawned".

Exceptions: O6 for C15 (the map returned, not written). O9: no stop
points.

### 2.1 Main items of the calls (plan check 5c-4, 2026-12-22)

Reach by rule 19a (as 5c-11's §2.1): **direct** for pure functions,
`Actor`/`Framework` methods and items bound by `ActorWorld`; else a
method of `ChuffyTrainServices` (D-W5-95) with the name and signature given
(a world trait's name first, then a content precedent's, else the port
item's). The first column is the rows' word where a row names the
callee next to its original (–: the rows name it otherwise); where a
row's word differs, §2.1 wins. The station functions are direct over `StationServices` (a supertrait, as L8's own `ChuffyServices`); the effect calls are `HealEffects`' (a supertrait, as 5a's `SpellServices`), three of them new (record M-5c4-3).

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| – | `func_800F18FC` | `bt_core::math::angle::pitch_and_yaw_between_points` | direct |
| `tail_point` | `func_800F1828` | `bt_core::math::angle::pitch_between_points` | direct |
| – | `func_800F1DF4` | `bt_core::math::angle::yaw_between_points` | direct |
| `is_point_in_circle_xz` | `func_800F0064` | `bt_core::math::geometry::is_point_in_circle_xz` | direct |
| – | `func_800D93A0` | `bt_core::math::quaternion::from_euler_degrees_yxz` | direct |
| – | `func_800EF1B8` | `bt_core::math::vec3::add_assign_xz_direction` | direct |
| – | `func_800EE780` | `bt_core::math::vec3::add` | direct |
| – | `func_800EFD24` | `bt_core::math::vec3::clear` | direct |
| – | `func_800EE7F8` | `bt_core::math::vec3::copy` | direct |
| – | `func_800EF4E4` | `bt_core::math::vec3::rotate_x_then_y` | direct |
| – | `func_800EF334` | `bt_core::math::vec3::scale_assign` | direct |
| – | `func_800EFA4C` | `bt_core::math::vec3::set` | direct |
| – | `_gspropctrl_entrypoint_11` | `bt_core::math::vec3::short_to_float` | direct |
| – | `func_800EF3DC` | `bt_core::math::vec3::subtract_assign` | direct |
| – | `func_80100094` | `actors::framework::array::Actor::local_data` | direct: `block`/`block_mut` of the kind's state (5-0 §3.6) |
| – | `func_80106790` | `actors::framework::array::ActorArray::of_marker` | direct (through `ActorWorld`) |
| – | `_subaddiefade_entrypoint_0` | `actors::framework::kit::fade::Actor::alpha` | direct (through `ActorWorld`) |
| – | `_subaddiefade_entrypoint_1` | `actors::framework::kit::fade::Actor::set_alpha_and_stop_fade` | direct (through `ActorWorld`) |
| – | `func_800FFAB0` | `actors::framework::manager::Framework::mark_for_deletion` | direct (through `ActorWorld`) |
| – | `func_8010A654` | `actors::framework::markers::replace_prop_flag` | direct |
| – | `func_8010A590` | `actors::framework::markers::set_collidable` | direct |
| – | `func_8010A570` | `actors::framework::markers::set_collidable` | direct |
| – | `func_8010A5B0` | `actors::framework::markers::set_collidable` | direct |
| – | `func_8010D254` | `actors::framework::player_sense::PlayerSense::position` | direct (through `ActorWorld`) |
| `rotation_angles` | `func_80102780` | `actors::framework::rotation::Actor::rotation_angles` (reads the actor's rotation into a local; not a pose setter) | direct (through `ActorWorld`) |
| – | `func_801084B0` | `actors::framework::spawn::spawn_at_actor` | direct |
| – | `func_8080000C_chchuffy` | `world::transit::chuffy::station_map` | direct: `world::transit::chuffy::station_map(world, station) -> i32` (bound `StationServices`, a supertrait of the unit's trait as in L8's `ChuffyServices: StationServices + ActorWorld`) |
| – | `_chmumbopad_entrypoint_0` | `MumboPadWorld::spell_target` | services: `spell_target` (the port item's name) |
| – | `func_800F7F00` | `PlayerWorld::offer_climb_at` | services: `PlayerWorld::offer_climb_at( &mut self, player: PlayerSlot, bottom: &Vec3, top: &Vec3, radius: f32, first: i32, second: i32, facing: f32,` |
| – | `func_800D674C` | `bt_assets::cache::aged::get` | services: `sprite_asset(&mut self, id: u16) -> Option<AssetRef>` (5a `tnt`'s name, `bt_assets::cache::aged::get`) |
| – | `func_800FE844` | `bt_audio::music::theme::Music::set_theme_hold` | services: `set_theme_hold` (the port item's name) |
| – | `func_800FE734` | `bt_audio::music::theme::Music::set_theme_suspended` | services: `set_theme_suspended` (the port item's name) |
| `finish_source` | `func_800C2FDC` | `bt_audio::sfx::SoundSources::finish` | services: `SoundWorld::finish_source(&mut self, source: SourceId)` |
| `set_source_volume` | `func_800C3058` | `bt_audio::sfx::SoundSources::set_volume` | services: `SoundWorld::set_source_volume(&mut self, source: SourceId, volume: u32)` |
| `run_sound_script` | `func_800C4350` | `bt_audio::sfx::script::SoundSources::run_script` | services: `SoundWorld::run_sound_script( &mut self, source: Option<SourceId>, position: Option<&Vec3>, script: Option<SoundScriptRef>, ) -> Option<SourceId>` |
| – | `func_800DC178` | `bt_core::math::rng::Rng::next_float_in` | services: `next_float_in(&mut self, low: f32, high: f32) -> f32` (as `BatteryServices`, `BreakServices`, `FireTorchServices`, x5) |
| – | `func_800DC128` | `bt_core::math::rng::Rng::next_int_in` | services: `next_int_in(&mut self, low: i32, high: i32) -> i32` (as `BatteryServices`, `BillDrillServices`, `HoneyServices`, x4) |
| – | `func_800DC0C0` | `bt_core::math::rng::Rng::next_unit` | services: `next_unit(&mut self) -> f32` (as `CannonServices`, `FireTorchServices`, `OnionPlatformServices`, x4) |
| – | `func_800D8FF8` | `bt_core::time::FrameTime::delta` | services `frame_delta(&mut self) -> f32` (content ×8; `DialogCameraWorld::frame_delta`) |
| `queue_glowbo_reward` | `_chglowbo_entrypoint_6` | `bt_game_content::collectibles::glowbo::queue_reward` | services: `queue_glowbo_reward(&mut self)` (as `SpellServices`) |
| `animation_id` | `func_801022E4` | `actors::framework::animation::playback::animation_id` | services: `animation_id(&mut self, actor: ActorIndex) -> i32` (as `BeehiveServices`) |
| `first_passed` | `func_80101E4C` | `actors::framework::animation::playback::first_passed` | services: `first_passed(&mut self, actor: ActorIndex, times: &[f32]) -> Option<usize>` (as `BeehiveServices`, `PickupKindsServices`, x2) |
| `has_passed` | `func_80101E14` | `actors::framework::animation::playback::has_passed` | services: `has_passed(&mut self, actor: ActorIndex, time: f32) -> bool` (as `BeehiveServices`, `SwitchServices`, `WarpSiloServices`, x3) |
| `is_stopped` | `func_80101DDC` | `actors::framework::animation::playback::is_stopped` | services: `is_stopped(&mut self, actor: ActorIndex) -> bool` (as `IceCubeServices`, `SwitchServices`, `TntServices`, x3) |
| – | `func_80102424` | `actors::framework::animation::playback::play_animation` | services: `play_animation(&mut self, actor: ActorIndex, index: AnimationIndex)` (as `BatteryServices`, `BeehiveServices`, `CannonServices`, x10) |
| `timer_within` | `func_80102320` | `actors::framework::animation::playback::timer_within` | services: `timer_within` (the port item's name) |
| `timer` | `func_80101F24` | `actors::framework::animation::playback::timer` | services: `animation_timer(&mut self, actor: ActorIndex) -> f32` (as `BatteryServices`, `BeehiveServices`, `CannonServices`, x5) |
| – | `func_80104248` | `actors::framework::animation::pool::ActorAnimations::of_actor` | services `animation_of(&mut self, actor: ActorIndex)` over `ActorAnimations::of_actor` (no precedent of this use; 5a `jiggy`'s `play_animation_once` wraps another use) |
| – | `_chbaddiesetup_entrypoint_1` | `actors::framework::deferred::DeferredCalls::push` | services `defer_call(&mut self, hook: DeferredHook<Self>, words: &[u32])` (5a `crates`' name; the hook a `fn` of the unit, no enum) |
| – | `_subaddieaudioquick_entrypoint_3` | `actors::framework::kit::audio::play_one_shot_at` | services: `play_one_shot_at( &mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc, time: f32, ) -> bool` (as `BatteryServices`, `FootwearServices`, x2) |
| – | `_subaddieaudioquick_entrypoint_2` | `actors::framework::kit::audio::play_one_shot` | services: `play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc)` (as `Area51GateServices`, `DumbwaiterServices`, `WallCrusherServices`, x4) |
| `update_source` | `_subaddieaudioloop_entrypoint_7` | `actors::framework::kit::audio::update_source` | services: `update_source` (the port item's name) |
| – | `_subaddiedialog_entrypoint_11` | `actors::framework::kit::talk::start_dialog` | services: `start_dialog( &mut self, owner: Option<MarkerId>, dialog: u32, options: u32, camera_target: &Vec3, argument: i16, ) -> u32` (as `BatteryDoorServices`, `BubbleElevatorServices`, `JiggyServices`, x9) |
| – | `func_8010347C` | `actors::framework::metrics::prepare_model_override` | services: `prepare_model_override` (the port item's name) |
| – | `func_80103140` | `actors::framework::model::set_model` | services: `set_model(&mut self, actor: ActorIndex, model: u16, animation: u16) -> u16` (as `BatteryDoorServices`, `DinoSwitchesServices`, `EntranceSwitchesServices`, x7) |
| – | `func_80101870` | `actors::framework::model_draw::set_standard_draw` | services: `standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList)` (as `CannonServices`, `DumbwaiterServices`, `MovePadsServices`, x8) |
| – | `func_80108B04` | `actors::framework::spawn::defer_message` | services: `defer_message(&mut self, actor: ActorIndex, argument: u32)` (as `BillDrillServices`, `FlightPadServices`, `JiggyServices`, x5) |
| `main_player_has_transformation_in` | `func_80090178` | `actors::player::api::main_player::main_player_has_transformation_in` | services: `PlayerWorld::main_player_has_transformation_in(&mut self, transformations: TransformationMask) -> bool` |
| – | `func_8008FA94` | `actors::player::api::main_player::main_player_push_out_of_box` | services: `PlayerWorld::main_player_push_out_of_box(&mut self, min: &Vec3, max: &Vec3) -> bool` |
| `main_player_set_control_lock_at` | `func_80090734` | `actors::player::api::main_player::main_player_set_control_lock_at` | services: `PlayerWorld::main_player_set_control_lock_at(&mut self, lock: ControlLock, target: Option<&Vec3>)` |
| – | `func_80090708` | `actors::player::api::main_player::set_main_player_control_lock` | services: `PlayerWorld::set_main_player_control_lock(&mut self, lock: ControlLock)` |
| – | `func_800F55D0` | `actors::player::collision::queries::PlayerCollision::standing_on` | services: `PlayerWorld::standing_on(&mut self, player: PlayerSlot) -> Option<MarkerId>` |
| `is_stable` | `func_800F6C5C` | `actors::player::input::conditions::Player::is_stable` | services: `PlayerWorld::is_stable(&mut self, player: PlayerSlot) -> bool` |
| – | `func_800F5A00` | `actors::player::lifecycle::queries::Player::position` | services: `PlayerWorld::player_position_of(&mut self, player: PlayerSlot) -> Vec3` |
| – | `func_800F54E4` | `actors::player::party::roster::Players::main` | services: `PartyWorld::main_player(&mut self) -> PlayerSlot` |
| `throw_from` | `func_800F77E8` | `actors::player::state_machine::requests::throw_from` | services: `throw_from( &mut self, player: PlayerSlot, point: &Vec3, speed: f32, fall: f32, hard: bool, ) -> bool` (as `BillDrillServices`) |
| – | `_capod_entrypoint_13` | `subsystems::camera::pod::main_enter_pod_with_node_camera` | services `main_enter_pod_with_node_camera` of the port item's signature (bound `PodWorld`; as 5c-11's Mr. Fit) |
| – | `_capod_entrypoint_14` | `subsystems::camera::pod::main_release_pod` | services `main_release_pod` of the port item's signature (bound `PodWorld`; as 5c-11's Mr. Fit) |
| – | `func_800E1610` | `subsystems::camera::shakes::start_shake_at` | services: `start_shake_at( &mut self, axis: ShakeAxis, amplitude: f32, decay: f32, position: &Vec3, ) -> ShakeRef` (as `TntServices`, `WallCrusherServices`, x2) |
| – | `_glcutDll_entrypoint_19` | `subsystems::cutscene::director::cutscene_runs` | services: `CutsceneWorld::cutscene_runs(&mut self, cutscene: i32) -> bool` |
| – | `_glcutDll_entrypoint_17` | `subsystems::cutscene::director::end_cutscene` | services: `CutsceneWorld::end_cutscene(&mut self)` |
| – | `_glcutDll_entrypoint_21` | `subsystems::cutscene::director::force_cutscene_warp` | services: `force_cutscene_warp` (the port item's name) |
| – | `_glcutDll_entrypoint_24` | `subsystems::cutscene::director::start_cutscene_keeping_music` | services: `CutsceneWorld::start_cutscene_keeping_music( &mut self, cutscene_map: crate::world::manager::MapId, return_map: Option<crate::world::manager::MapId>, cutscene: Option<i32>, )` |
| – | `_glcutDll_entrypoint_6` | `subsystems::cutscene::director::start_cutscene` | services: `CutsceneWorld::start_cutscene(&mut self, cutscene_map: crate::world::manager::MapId, cutscene: i32)` |
| – | `func_800DB9B0` | `subsystems::cutscene::in_cutscene` | services: `CutsceneWorld::in_cutscene(&mut self) -> bool` |
| – | `func_800D9290` | `subsystems::cutscene::park_all_players` | services: `CutsceneWorld::park_all_players(&mut self)` |
| – | `_sumumbofx_entrypoint_10` | `subsystems::effects::mumbo_magic::effect::MagicEffect::alpha` | services `magic_alpha(&mut self, effect: &mut MagicEffect) -> i32` (new; named after `HealEffects`' pattern; record §5 M-5c4-3) |
| – | `_sumumbofx_entrypoint_15` | `subsystems::effects::mumbo_magic::effect::MagicEffect::begin_fade_in` | services of `HealEffects` (`actors::transformations::mumbo::spells::heal`), a supertrait of the unit's trait as in 5a's `SpellServices: ActorWorld + MagicBlocks + HealEffects`: `begin_magic_fade_in(&mut self, effect: &mut MagicEffect, duration: f32)` |
| – | `_sumumbofx_entrypoint_16` | `subsystems::effects::mumbo_magic::effect::MagicEffect::begin_fade_out` | services of `HealEffects` (`actors::transformations::mumbo::spells::heal`), a supertrait of the unit's trait as in 5a's `SpellServices: ActorWorld + MagicBlocks + HealEffects`: `begin_magic_fade_out(&mut self, effect: &mut MagicEffect, duration: f32)` |
| – | `_sumumbofx_entrypoint_18` | `subsystems::effects::mumbo_magic::effect::MagicEffect::begin_held` | services of `HealEffects` (`actors::transformations::mumbo::spells::heal`), a supertrait of the unit's trait as in 5a's `SpellServices: ActorWorld + MagicBlocks + HealEffects`: `begin_magic_held(&mut self, effect: &mut MagicEffect, duration: f32)` |
| – | `_sumumbofx_entrypoint_22` | `subsystems::effects::mumbo_magic::effect::MagicEffect::intensity` | services `magic_intensity(&mut self, effect: &mut MagicEffect) -> f32` (as 5a's `SpellServices`) |
| – | `_sumumbofx_entrypoint_27` | `subsystems::effects::mumbo_magic::effect::MagicEffect::is_finished` | services `magic_is_finished(&mut self, effect: &mut MagicEffect) -> bool` (as 5a's `SpellServices`) |
| – | `_sumumbofx_entrypoint_24` | `subsystems::effects::mumbo_magic::effect::MagicEffect::set_scale` | services of `HealEffects` (`actors::transformations::mumbo::spells::heal`), a supertrait of the unit's trait as in 5a's `SpellServices: ActorWorld + MagicBlocks + HealEffects`: `set_magic_scale(&mut self, effect: &mut MagicEffect, scale: f32)` |
| `create_magic_effect` | `_sumumbofx_entrypoint_0` | `subsystems::effects::mumbo_magic::effect::create_magic_effect` | services of `HealEffects` (`actors::transformations::mumbo::spells::heal`), a supertrait of the unit's trait as in 5a's `SpellServices: ActorWorld + MagicBlocks + HealEffects`: `create_magic_effect(&mut self, actor: ActorIndex, block: u32, count: i32, sprite: i16)` |
| – | `_sumumbofx_entrypoint_12` | `subsystems::effects::mumbo_magic::effect::create_magic_light` | services `create_magic_light(&mut self, effect: &mut MagicEffect, position: &Vec3, radii: &[f32; 2], colour: &IntRgb)` (new, the port item's name; M-5c4-3) |
| – | `_sumumbofx_entrypoint_8` | `subsystems::effects::mumbo_magic::effect::draw_magic_effect` | services of `HealEffects` (`actors::transformations::mumbo::spells::heal`), a supertrait of the unit's trait as in 5a's `SpellServices: ActorWorld + MagicBlocks + HealEffects`: `draw_magic_effect(&mut self, effect: &mut MagicEffect, gfx: &mut DisplayList)` |
| – | `_sumumbofx_entrypoint_5` | `subsystems::effects::mumbo_magic::effect::fade_in_magic_effect` | services of `HealEffects` (`actors::transformations::mumbo::spells::heal`), a supertrait of the unit's trait as in 5a's `SpellServices: ActorWorld + MagicBlocks + HealEffects`: `fade_in_magic_effect(&mut self, effect: &mut MagicEffect, spawn_time: f32) -> bool` |
| `free_magic_effect` | `_sumumbofx_entrypoint_1` | `subsystems::effects::mumbo_magic::effect::free_magic_effect` | services of `HealEffects` (`actors::transformations::mumbo::spells::heal`), a supertrait of the unit's trait as in 5a's `SpellServices: ActorWorld + MagicBlocks + HealEffects`: `free_magic_effect(&mut self, actor: ActorIndex, block: u32)` |
| – | `_sumumbofx_entrypoint_2` | `subsystems::effects::mumbo_magic::effect::reset_magic_effect` | services of `HealEffects` (`actors::transformations::mumbo::spells::heal`), a supertrait of the unit's trait as in 5a's `SpellServices: ActorWorld + MagicBlocks + HealEffects`: `reset_magic_effect(&mut self, effect: &mut MagicEffect)` |
| – | `_sumumbofx_entrypoint_11` | `subsystems::effects::mumbo_magic::effect::set_magic_light_position` | services `set_magic_light_position(&mut self, effect: &mut MagicEffect, position: &Vec3)` (new, the port item's name; M-5c4-3) |
| – | `_sumumbofx_entrypoint_6` | `subsystems::effects::mumbo_magic::effect::update_magic_column` | services of `HealEffects` (`actors::transformations::mumbo::spells::heal`), a supertrait of the unit's trait as in 5a's `SpellServices: ActorWorld + MagicBlocks + HealEffects`: `update_magic_column(..)` (the port item's parameters) |
| – | `_sumumbofx_entrypoint_14` | `subsystems::effects::mumbo_magic::effect::update_magic_effect` | services of `HealEffects` (`actors::transformations::mumbo::spells::heal`), a supertrait of the unit's trait as in 5a's `SpellServices: ActorWorld + MagicBlocks + HealEffects`: `update_magic_effect(&mut self, effect: &mut MagicEffect)` |
| – | `func_800DA298` | `subsystems::progress::GameFlags::get` | services: `ProgressWorld::progress_flag(&mut self, flag: GameFlag) -> bool` |
| – | `func_800DA9E4` | `subsystems::progress::GameFlags::replace` | services: `ProgressWorld::replace_progress_flag(&mut self, flag: GameFlag, on: bool) -> bool` |
| – | `func_800DA544` | `subsystems::progress::GameFlags::set` | services: `ProgressWorld::set_progress_flag(&mut self, flag: GameFlag)` |
| – | `func_800DA3B8` | `subsystems::progress::GameFlags::store` | services: `ProgressWorld::store_progress_flag(&mut self, flag: GameFlag, value: i32)` |
| `show_map_intro_text` | `_chintrotext_entrypoint_2` | `subsystems::ui::intro_text::show_map_intro_text` | services `show_map_intro_text(&mut self, even_excluded: bool) -> bool` (D-W5-76) |
| – | `func_800EA05C` | `world::manager::WorldManager::current_map` | services: `ManagerWorld::current_map(&mut self) -> MapId` |
| – | `_gccubesearch_entrypoint_6` | `world::spatial::prop_search::nearest_prop_with_ids_nearby` | services: `nearest_prop_with_ids_nearby(&mut self, ids: &[i32], position: &Vec3) -> Option<NodePropRef>` (as `IceCubeServices`) |
| – | `func_808001DC_chchuffy` | `world::transit::chuffy::arrive_at_current_station` | direct: `arrive_at_current_station(world)` (bound `StationServices`, as above) |
| – | `func_80800264_chchuffy` | `world::transit::chuffy::sent_elsewhere` | direct: `sent_elsewhere(world) -> bool` (bound `StationServices`, as above) |
| – | `func_80800110_chchuffy` | `world::transit::chuffy::station_index` | direct: `station_index(world, search: StationSearch) -> Option<usize>` (bound `StationServices`, as above) |
| – | `_gcsectionskip_entrypoint_1` | `world::transit::map_exits::use_map_exit` | services `TransitWorld::use_map_exit(&mut self, prop: NodePropRef, map: MapId, exit: i32, condition: i32, marker: MarkerId) -> i32` (the world trait's form; the port item `map_exits::use_map_exit` takes options and `ExitCondition`) |
| – | `func_8008B4D4` | `bt_render::animation::controller::AnimationController::current_pose` | services: `current_pose` (the port item's name) |
| – | `func_8008B304` | `bt_render::animation::controller::AnimationController::evaluate` | services: `evaluate` (the port item's name) |
| – | `func_800E3980` | `bt_render::camera::view::View::position` | services: `view_position(&mut self) -> Vec3` (as `BubbleElevatorServices`, `SwappyServices`, `WallCrusherServices`, x3) |
| – | `func_800DFF2C` | `bt_render::model::bone_pose::BonePose::set_rotation` | services: `set_rotation` (the port item's name) |
| – | `func_800DFFA0` | `bt_render::model::bone_pose::BonePose::set_translation` | services: `set_translation` (the port item's name) |
| `draw_model` | `func_800DE448` | `bt_render::model::draw::ModelDraw::draw` | services: `draw` (the port item's name) |
| `model_points` | `func_800DBEFC` | `bt_render::model::points::ModelPoints::get` | with `func_80104130` (above) |
| – | `func_800DF41C` | `bt_render::model::settings::DrawSettings::set_bone_matrix_variant` | services: `set_bone_matrix_variant` (the port item's name) |
| – | `func_800DF410` | `bt_render::model::settings::DrawSettings::set_env_alpha` | services: `set_env_alpha` (the port item's name) |
| – | `func_800DF5D8` | `bt_render::model::settings::DrawSettings::set_env_color` | services: `set_env_colour(&mut self, red: u32, green: u32, blue: u32, alpha: i32)` (as `GlowboServices`) |
| – | `func_800DF830` | `bt_render::model::settings::DrawSettings::set_render_mode` | services: `set_render_mode(&mut self, mode: i32)` (as `OnionPlatformServices`) |
| – | `func_800BBCB8` | `bt_render::particles::script::create_from_script` | services: `create_from_script( &mut self, position: &Vec3, point: Option<&Vec3>, scale: f32, count: i32, script: ParticleScriptRef, )` (as `BreakServices`, `LinkGrillsServices`, `WashingMachineSwitchServices`, x4) |
| – | `func_800E2594` | `bt_render::sprite::renderer::SpriteRenderer::begin_batch` | services: `begin_batch` (the port item's name) |
| – | `func_800E2720` | `bt_render::sprite::renderer::SpriteRenderer::draw_batched_billboard` | services: `draw_batched_billboard` (the port item's name) |
| – | `func_800E2A14` | `bt_render::sprite::renderer::SpriteRenderer::end_batch` | services: `end_batch` (the port item's name) |
| – | `func_800E2588` | `bt_render::sprite::renderer::SpriteRenderer::set_combine_mode` | services: `set_sprite_combine_mode(&mut self, mode: u32)` (as `TntServices`) |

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
| F4 | `func_80800398_chchuffy` | `levitate` | ported | C3 | preferred |
| F5 | `func_80800410_chchuffy` | `respawn_puff(world, actor, puff: usize)` | ported | C4 | fixed |
| F6 | `func_80800524_chchuffy` | `init_smoke` | ported | C5 | fixed |
| F7 | `func_8080059C_chchuffy` | `update_smoke` | ported | C6 | fixed |
| F8 | `func_80800818_chchuffy` | `say_board_text(world, actor, text, options)` | ported | C7 | preferred |
| F9 | `func_80800864_chchuffy` | `on_message` | ported | C8 | fixed |
| F10 | `func_808009CC_chchuffy` | `update` | ported | C9 | fixed |
| F11 | `func_80800EF4_chchuffy`, `func_80800F54_chchuffy` | `arrival_camera`, `leaving_camera` | ported | C10 | fixed |
| F12 | `func_80800FBC_chchuffy`, `func_8080115C_chchuffy` | `pulling_out_effects`, `running_effects` | ported | C11, C12 | fixed |
| F13 | `func_8080130C_chchuffy` | `start_levitation` | ported | C13 | fixed |
| F14 | `func_808013E8_chchuffy` | `update_levitation(world, actor, point: &Vec3, angles: &Vec3)` | ported | C14 | fixed |
| F15 | `func_8080167C_chchuffy` | `stop_arrival_cutscene(world, map: i32) -> i32` | ported [O6] | C15 | fixed |
| F16 | `func_808016D0_chchuffy` | `start_story_cutscene(world) -> bool` | ported | C16 | fixed |
| F17 | `func_808017D4_chchuffy` | `set_state(world, actor, state: AnimationIndex)` | ported | C17 | fixed |
| F18 | `func_808018F8_chchuffy` | `place_at_station` | ported | C18 | fixed |
| F19 | `func_808019A4_chchuffy` | `draw` | ported | C19 | fixed |
| F20 | `func_80801B8C_chchuffy` | `first_update` | ported | C20 | fixed |
| F21 | `func_80801C78_chchuffy` | `on_remove` | ported | C21 | fixed |
| F22 | `func_80801CF8_chchuffy`, `func_80801D3C_chchuffy`, `func_80801D94_chchuffy` | `emit_steam`, `emit_sparks`, `emit_burst` (`count: i32`) | ported | C22–C24 | fixed |
| F23 | `func_80801EAC_chchuffy`, `func_80801F04_chchuffy`, `func_80801DDC_chchuffy` | `update_chug`, `update_engine_sound`, `update_whistle` | ported | C25–C27 | fixed |
| F24 | `func_80801F84_chchuffy` | `cab::first_update` | ported | C28 | fixed |
| F25 | `func_80801FA4_chchuffy` | `cab::on_message` | ported | C29 | fixed |
| F26 | `func_80802060_chchuffy` | `cab::put_player_off(world, actor, toucher: MarkerId)` | ported | C30 | fixed |
| F27 | `func_80802164_chchuffy` | `cab::update` | ported | C31 | fixed |
| F28 | `func_80800180_chchuffyglow` | `glow::update` | ported | C32 | fixed |
| F29 | `func_80800000_chchuffyglow` | `glow::draw` | ported | C33 | fixed |
| F30 | `func_80800484_chchuffyglow` | `glow::on_remove` (empty) | ported | C34 | fixed |
| F31 | `func_8080048C_chchuffyglow` | `glow::first_update` | ported | C35 | fixed |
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

- **PC-5c4-1** (plan check 5c-4, 2026-12-22; against 4d L8): main's
  `world::transit::chuffy` already declares a `ChuffyServices:
  StationServices + ActorWorld` (the controls' and boards' trait of
  `uffycont.c` and `timetable.c`). The unit's narrow trait (the 2026-12-20
  erratum) in `actors::npc::chuffy` would carry the same name in another
  module. Recommended: `ChuffyTrainServices: StationServices + HealEffects
  + MagicBlocks + ActorWorld` (the train and the cab; the glow's calls
  ride on it), so that a `use` of both never clashes and the docs tell
  them apart.
  **Answered (provisional, D-W5-95, 2026-12-22):** as recommended: the unit's trait is `ChuffyTrainServices:
  StationServices + HealEffects + MagicBlocks + ActorWorld` (§2.1 says so).
- **PC-5c4-4** (plan check 5c-4; against Q-5c4-4's answer): Q-5c4-4 was
  answered "`TransitWorld` for L8's station functions and rows"; on main
  L8 landed them as free functions bound `StationServices` (no
  `TransitWorld` method) and the rows in `Transit::chuffy_tables`. This
  check aligned §0.5, §0.6 D1 and §2.1 with main (brief task 2).
  Recommended: confirm main's form; the answer's line stays as written.
  **Answered (provisional, D-W5-95, 2026-12-22):** the plan follows main (§0.5, §0.6 D1, §2.1 as
  aligned); Q-5c4-4's answer line stays as written.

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
| Q-5c4-6 | dippy | 5d-4 | the two shared particle scripts in 5d-4's `DippyPoolData` (D-W5-103); the pool's particle-end callback by path |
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
