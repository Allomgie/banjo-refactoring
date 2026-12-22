# Plan: `actors::npc::oogle_boogles`, `actors::npc::oogle_boogles::fire_pit`, `actors::npc::oogle_boogles::guard` (from `ch/nicecavemen.c`, `ch/nicecavemenguard.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-3 (2026-12-22):** checked against main (`PC_5c-3.md`, `claude-workspace/wave5/coord/plancheck/`). §2 and §5 name every original in full (rest_fns.py: 38 of 38). Every call's main item, bound and reach is in §2.1 (new); where a row's name differs, §2.1 wins. §0.3, §0.4 and §0.6 now say what main has. Renamed in the rows to main's names: `start_dialog` (was `say`), `set_part_selector` (was `set_model_part`), `remap_cosine_eased` (was `remap`), `set_fade_color`, `ItemExchange::init`/`begin`/`update` (were `item_exchange_set`/`_start`/`_step`), `set_dialog_camera` (was `set_dialog_camera_shot`), `clear_dialog_choice` (C7: the call the plan read as `current_dialog()` clears the choice), `create_from_script` (was `emit_particles`), `count_progress_flags` (was `count_set_flags`), `play_in_channel` (`ChannelPool::play`, was `play_pooled_sound`), `next_int_in`/`next_float_in` (were `random_int_in`/`random_f32_in`), `fire::init_fire`, `fire_on_message`, `fire::update_fire`, `draw_fire` (were `chfirefx::set_up`, `on_message`, entry points 3, 4), `Marker::has_actor` (C22: the hitter marker's halfword +0x18 bit 0, main's name; flamer's `set_on_fire` makes the same test before it sends `IGNITED_BY`; replaces P1-17's neutral accessor and the "burning bit" reading, `PC_5c-3.md` §6), `main_release_pod` (was `release_pod_camera`), `keep_out_of_sphere`, `keep_out_of_turned_box`, `push_caught_players` (were `deflect_cylinder`, `push_out_of_box`, D-deflect), `main_enter_pod_with_node_camera` (was `start_node_camera(own, None, …)`), `run_sound_script`, `set_source_sound`, `set_source_pitch`, `set_source_volume`, `play_source` (were `new_source` and the setters), messages `DIALOG_AIM_YOURSELF`, `DIALOG_FRAME_SHOT`, `Message::IGNITED_BY` (was `fire::IGNITED_BY`). Hooks and services follow rules 19/19a and D-W5-52 (the erratum above); game flags take gameflags.h's names where it has one (T8, 5-0 §4.3; 0x16C..0x16E, 0x186, 0x324..0x326 have none). C17..C20 wrap 5c-5's `actors::npc::jolly_roger::dialog_shot` (D-W5-80) with its §8 API (`PC_5c-5.md`). Interrupts 0x7E, 0x93 are private `InterruptId` constants (main names none). `fire_pit` and `guard` are the files `oogle_boogles/fire_pit.rs` and `oogle_boogles/guard.rs` (main's form for a mapped child, as `beehive/walking.rs`). The mapping still has `chnicecavemen_entrypoint_3` in `oogle_boogles`: this unit makes P2-34's move to `fire_pit` in its own mapping fragment (as D-W5-90).

> **Progress note (group planner 5c-3, 2026-11-21).** Cut: seven units
> (§0.1). Read in full: all eleven TUs of the group (`bottles/dead.c`,
> `bottles/family.c`, `factory/workerdirty.c`, `factory/workerwear.c`,
> `lagoon/ufoint.c` whole, `mayafarmer.c`, `nastycavemen.c`,
> `nicecavemen.c`, `nicecavemenguard.c`, `poolkids.c` whole, `tiptup.c`).
> **Done: all seven units, §0 and the group report (last section).**
> Nothing of the scope is left.
> - **Answers applied (2026-12-12):** all 10 ids of the group (Q-5c3-1 to
>   Q-5c3-10; `QUESTIONS_W5.md` P1-01, P1-04, P1-17, P2-05, P2-22, P2-24,
>   P2-29, P2-34, P3-07), with P1-02, P1-03, P1-24 and P2-25 where they
>   touch the group's rows; each id has its `Answered` or `Settled` line in
>   the unit's §11, the body says the decision; the scratch crate follows.
>   Open: none of the group's; the wave-4 sides (4a's flag table and
>   blocks, 4c's interrupt table, the mapping's move) are the owners'
>   changes (`APPLY_C.md` §4).

## 0. The group (5c-3, families II and groups)

### 0.1 The cut

| Unit | Plan | Modules (mapping targets) | TUs | Functions | Lines of C |
|---|---|---|---|---|---|
| 1 | `oogle_boogles.md` | `actors::npc::oogle_boogles` (+ `fire_pit`, `guard`) | `nicecavemen.c`, `nicecavemenguard.c` | 38 | 1,299 |
| 2 | `unga_bungas.md` | `actors::npc::unga_bungas` (+ `door_guard`) | `nastycavemen.c` | 18 | 543 |
| 3 | `bottles_family.md` | `actors::npc::bottles::family`, `::dead` | `bottles/family.c`, `bottles/dead.c` | 28 | 600 |
| 4 | `skivvy.md` | `actors::npc::skivvy` (+ `clothing`) | `factory/workerdirty.c`, `factory/workerwear.c` | 39 | 696 |
| 5 | `tiptup.md` | `actors::npc::tiptup` (+ `baby`, `egg`) | `tiptup.c` | 25 | 638 |
| 6 | `bovina.md` | `actors::npc::bovina` (+ `flies`) | `mayafarmer.c` | 19 | 560 |
| 7 | `piglets_and_ufo_aliens.md` | `actors::npc::piglets`, `actors::npc::ufo_aliens` | `poolkids.c` (piglets), `lagoon/ufoint.c` (aliens) | 25 | about 560 |
| | | | | **192** | about 4,900 |

Declarations: `workers/p5/g5c3/src/npc/` (one file per unit, the inner
modules inline); `NpcContent` there lists the group's `Content::npc`
fields. `dialog_shot.rs`, `standin_5c2.rs` are 5c-5's and 5c-2's
declarations copied as stand-ins; `standin_5c3.rs` holds this group's
stand-ins for other owners (each marked with its owner).

### 0.2 Conventions of the group

- Stage F's kind pattern throughout: `kind!` for each descriptor getter,
  `hook!`/`message_hook!`/`draw_hook!` for the slots, local blocks and
  data blocks as `KindState` structs, ROM tables as `<Unit>Data` in
  `Content::npc` (K6: a table the code writes is `Content` state with
  the ROM's value at load), state numbers as `AnimationIndex` constants
  in a `states` module per kind.
- **[D]** marks what the C does by accident and the port keeps or
  drops on purpose: K&R floats passed as bits, calls missing or adding
  arguments (the registers still hold the caller's values), `int`
  functions without a `return` (§6.5: the port returns nothing).
- Float-to-int conversions that feed state are §6.1 stop points
  (`truncate_to_i32`); random draws are counted per row.
- O6: an out-word becomes a returned value (`unga_bungas` C4); O8: an
  actor is re-read after a spawn or a call that may move the table.
- Thin wrappers of the shared helpers keep the original's alias
  (`#[doc(alias)]`) and pass the kind's parameters (§0.5).
- Per-kind expression helpers stay per kind (N-12 is not widened across
  groups; see `oogle_boogles.md` §10).

### 0.3 Views the group reads

P1-17 (Q-5c3-8): one neutral accessor per field or bit range, named by
position, in 4a's flag table (wave-4 change: part A's work item); each
kind wraps a private view named by its use. The accessor names below
spell the position; 4a's table's spelling wins.

| View | Used by | Owner | Status |
|---|---|---|---|
| `kind_value` (ids bits 8..0) | Bottles' shot phase, Bovina's phase, the dancer's right light | 4a g2 | exists |
| `placement_value()` (behaviour bits 15..7) | caveman variants, Bovina's fly count | 4a g2 | exists |
| behaviour bit 30 / bit 29 | Bovina (30), the Unga Bungas (29, 30), the Skivvies (30) | 4a's flag table (P1-17) | on main: bit 30 `talk_latched`, bit 29 `kind_behaviour_bit_29` (plan check 5c-3; main's names, D-W5-87) |
| marker halfword +0x18 bit 0 | the fire pit's hitter | 4a's flag table (P1-17) | on main: `Marker::has_actor()` (the marker belongs to an actor; flamer's `set_on_fire` tests it before `IGNITED_BY`); no private view needed (plan check 5c-3, for the author: `PC_5c-3.md` §6) |
| +0x77 bits 3..0 | the piglet 0x3A3's draw mode | 4a's flag table (P1-17) | on main: `BehaviourFlags::draw_mode` / `set_draw_mode` (0 plain, 1 blinking, 2 eyes shut; D-W5-87) |
| +0x79 bits 7..4 | the dancer's left light | 4a g2 (Q-5a2-8's list) | on main: `PresentationFlags::kind_index` |
| `partner` (+0x3C) | the flies (Bovina), the aliens (the controller) | Q-5-5 | exists |
| `territory_group()`, `territory_volume()` | the flies | 4a g3 | exists |

Progress flags are named per unit in each plan's §8 (provisional where
marked; Q-5c3-2); the TU-shared ones are in `piglets_and_ufo_aliens.md`
N1.

### 0.4 Messages and interrupts the group names

P1-01 (Q-5c3-7): a number with more than one meaning is a module
constant of the module that defines the meaning (the sending module if
it is in wave 5, else the receiver's); P1-03 lists 0x0C, 0x11 and 0x21 as
"mod each".

| Id | Name | Sender → receiver | Status |
|---|---|---|---|
| 0x0C | `piglets::messages::LINE_REQUEST` | → piglets (sender outside the group) | module constant of the receiver (P1-01, P1-03; 5a-2's `DEFER_QUERY` is its own) |
| 0x11 | `bovina::messages::FLY_NEAR` | fly (`bovina::flies`) → Bovina | module constant of the sending module (P1-01, P1-03) |
| 0x21 | `skivvy::messages::CLOTHING_COMMAND` | Skivvy → clothing | module constant of the sending module (P1-01, P1-03; 5c-1's `jamjars::messages::MOVE_TABLE` is its own) |
| 0x2C | `Message::OWNER_GONE` | → clothing | on main (the catalogue, P1-03) |
| 0x18 | `Message::DONE_WITH_EGG` | Kazooie's hatch → Tiptup's egg | on main (the catalogue, D-W5-26; the plans' `HATCH`) |
| 0x92 | `Message::IGNITED_BY` (the message that tells the source of a fire that it set another actor alight; round-2 decision D3; `DROP_LIGHT` is 4c g6's flag bit `EggFlags::DROP_LIGHT`, not the message) | fire pit → the hitter | on main (the catalogue; flamer sends it too) |
| 0x1B, 0x1D, 0x1E | `Message::LARGE_ROAR`, `SMALL_ROAR_SHORT`, `SMALL_ROAR_LONG` | T-rex → cave guard | on main (with the attack kinds `AttackKind::TREX_LARGE_ROAR` 0x17, `TREX_SMALL_ROAR` 0x18) |
| interrupt 0x53 | `INTERRUPT_LIFT` | egg → player | one name by the player's reaction, provisional (P2-29, Q-5c3-5); **not on main** (kazooie `hatch.rs` uses the number, 5a-5's eggs a private constant): the first lander of Tiptup and 5c-2 `alien_kids` adds it (`PC_5c-3.md` §5) |
| interrupt 0x65 | `InterruptId::WASH_WORKER` | Skivvy → player | on main (`washing_machine::states`) |
| interrupt 0x7E | `CAVE_GUARD_PRESENT` | guard → player | a private `InterruptId` constant (main names none; precedent `warp_silo::HOLD_INTERRUPT`) |
| interrupt 0x93 | `WARM_UP_SHOT` | caveman → player | a private `InterruptId` constant (as 0x7E) |
| interrupt 0x97 | `THROWN_OUT` | Unga Bunga → player | a private `InterruptId` constant (as 0x7E) |

The framework's messages (`DIALOG_ENDED`, `DIALOG_STEP`, `DIALOG_CHOICE`,
`DIALOG_AIM_YOURSELF` (the plans' earlier `DIALOG_CAMERA`),
`DIALOG_FRAME_SHOT` (earlier `DIALOG_SHOT`), `RESOLVE_DIALOG`, `SHOT_END`, `SHOT`,
`PRE_DRAW`, `ACTIVATED`, `MAP_LOADED`, `AFTER_LOOP`,
`RESOURCES_ACQUIRED`/`_RELEASED`) are main's catalogue names (checked
one by one, plan check 5c-3).

### 0.5 The dialog-shot copies (5c-5's `dialog_shot`, 5c-2's speaker)

P1-04: one R-param helper; F-S3 gains `speaker: Option<MarkerId>`, F-S4
gains `after: ShotPhase` (Q-5c3-1 (a)); Bottles' family's focus stays a
copy (Q-5c3-9 (a)). The helper is 5c-5's
`actors::npc::jolly_roger::dialog_shot` (D-W5-80) with the API of
`PC_5c-5.md` §8: `ShotPhase`, `ShotParams { owner }`,
`DialogShotServices` (the pod and dialog-camera calls), F-S1..F-S5.

| Unit | Phase kept in | Pod owner | Merged into F-S… | Differences |
|---|---|---|---|---|
| Oogle Boogles | local +0x18 | 0x13 | S1, S2, S3, S5 | no phase-3 arm; F-S3 with `speaker: None`; extra unread arguments [D] |
| Bottles' family | `kind_value` | 0x18 | S1, S3, S5 | own F-S2 (scale ×3 for 0x43B, direction to the player for 0x43C; P1-04, Q-5c3-9 (a)) |
| Tiptup | local +0x2C | 0x16 | S1..S5 | Jolly-like, phase-3 arms; F-S4 with `after: HELD` (P1-04, Q-5c3-1 (a)) |
| Bovina | `kind_value` | 8 | S1, S2, S3 | no phase-3 arm; F-S3 with an explicit speaker (5c-2's extension); no F-S5 |

Skivvy, the Unga Bungas, the piglets and the aliens have no copy.

### 0.6 Demand and provisional names (D-items)

Callees without a name in their owner's plan; the name is provisional
until the owner takes it (owner in brackets). **Plan check 5c-3
(2026-12-22): every item below is on main**, under the names of the
units' §2.1: `stands_still`, `on_floor_or_flag_26`,
`main_player_use_held_item`, `throw_from`, `push_main_player_out_of_sphere`;
`body::in_territory`, `Actor::pitch_within`, `Actor::turn_pitch_by`,
`MessageReplies::set_value`/`value`, `ExpressionBlock::set_look_pause`,
`kit::talk::approach`; `dialog_side_bit`, `territory_volume`,
`territory_volume_at`, `random_territory_point`,
`play_positional_sound_muffled_underwater`; `set_xz_direction_keep_y`,
`FrameCounter::masked`, `add_emitter` (`EmitterManager::add`),
`spawn_particles` (`Emitter::spawn`), `MorphSection::apply_weights`,
`Model::section_offset`/`unchecked_section_offset`.

- 4c: `func_800F651C`, `func_800F72DC` (player queries of the Unga
  Bungas), `func_800900D0` (`take_item`), `func_800F77E8` (Tiptup's
  walk-to), `func_8008FB58` (`push_out_of_sphere`).
- 4a g1/g3: `func_80102EC8`, `func_80102D4C`, `func_80102B6C` (the
  flies), `func_8010105C` / `func_80101068` (`set_float`, `float` of the
  message replies) and `_suexpression_entrypoint_18` (`hold_look`): these
  names go into 4a's blocks as (P) (P2-24, Q-5c3-10; wave-4 change: part
  A's work item), `_subaddiedialog_entrypoint_7` (as 5a-4's Q-5a4-13,
  likewise P2-24).
- 4b: `func_800C07F4` (`dialog_closing`), `func_800CC63C`
  (`territory_node`), `func_800CC338` (`territory_point_at`),
  `func_800CD08C`, `func_800C4104` (`play_sound_at`).
- bt_core / bt_render: `func_800EFCD8` (`set_velocity_from_yaw`),
  `func_8001210C` (a frame test), `func_800B53A4` (`particle_emitter`),
  `func_800BA22C` (`release_emitter`), `_dbmorph_entrypoint_3`
  (`apply_morph`), `func_800B2768`, `func_800B2840` (the morph's
  model queries).

### 0.7 Open questions (index)

| Id | Against | One line | Plan |
|---|---|---|---|
| Q-5c3-1 | 5c-5 F-S4 | F-S4 gains `after: ShotPhase` (Tiptup stores `HELD`) | `tiptup.md` |
| Q-5c3-2 | author | kind and flag names (cavemen, Bottles' family, piglets, aliens, pool flags) | all |
| Q-5c3-3 | mapping | the fire pit's getter moves to `fire_pit` | `oogle_boogles.md` |
| Q-5c3-4 | 4d L8 / L2 | owner of the `i16` at the block +0x436 (`Content` state recommended) | `unga_bungas.md` |
| Q-5c3-5 | 5c-2 | one name for interrupt 0x53 | `tiptup.md` |
| Q-5c3-6 | 5a-4, 5d-3, mapping | `controller_marker` stays in `ufo_aliens`; 5d-3 gives a power view | `piglets_and_ufo_aliens.md` |
| Q-5c3-7 | 5-0, 5c-1, 5a-2 | message ids with per-receiver meanings (0x0C, 0x11, 0x21) | `skivvy.md`, `bovina.md`, unit 7 |
| Q-5c3-8 | 4a g1/g2 | views for behaviour bit 29, marker +0x18 bit 0, +0x77 bits 3..0 | units 1, 2, 7 |
| Q-5c3-9 | 5c-5 F-S2 | Bottles' family keeps its own F-S2 | `bottles_family.md` |
| Q-5c3-10 | 4a g1 | names of the message replies' float pair and `_suexpression_18` | `skivvy.md` |
| Q-PC3-1 | P1-17 (plan check 5c-3) | marker +0x18 bit 0 is `Marker::has_actor` | `oogle_boogles.md` |
| Q-PC3-2 | 5d-3 U1 (plan check 5c-3) | who adds `ufo_interior::controller_power` | `piglets_and_ufo_aliens.md` |
| Q-PC3-3 | 5-0 §4.3 (plan check 5c-3) | 0x1D9's constant moves to `actor_ids` | `unga_bungas.md` |
| Q-PC3-4 | placement (plan check 5c-3) | Tiptup's and Skivvy's child kinds as files | `tiptup.md`, `skivvy.md` |

All ten are answered (2026-12-12): P1-04 (1, 9), P2-22 (2), P2-34 (3),
P2-05 (4), P2-29 (5, against the planner), P3-07 (6), P1-01 (7), P1-17
(8), P2-24 (10); each unit's §11 has the line. Q-PC3-1..4 (plan check
5c-3) are answered provisionally by D-W5-96 (2026-12-22).

## 1. Summary

The Oogle Boogles of Terrydactyland: three cold and hungry cavemen
(kinds `chnicecavemen_entrypoint_0..2`, one per placement variant
0x32..0x34) who want their fire pit lit (by a fire egg: the pit's own
kind, `entrypoint_3`) and a food item (0x3CA or 0x3CB) handed over in
the form 0x201; when all three are warm and fed one offers jiggy 0x2D.
The cave guard (`chnicecavemenguard.c`) blocks a cave until a T-rex roar
scares him off along a path. 38 functions: `oogle_boogles` 23,
`fire_pit` 2, `guard` 13.

## 2. Contract (ids C)

The caveman's local block is `CavemanLocal` (T1): the shot phase (+0x18),
the fire pit's flag (+0x28), the fed flag (+0x2C), the wanted item
(+0x30). Data block 0 is `CavemanBlock` (T2): the item exchange, the
palette (4a g1 T10), the "food handed" word (+0x824). Block 1 is the
expression (4a g1).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chnicecavemen_entrypoint_0`, `chnicecavemen_entrypoint_1`, `chnicecavemen_entrypoint_2`, `chnicecavemen_entrypoint_3` | – | – | the descriptors (the pit's update and draw are `chfirefx` entry points 3 and 4: main's `fire::update_fire`, `fire::draw_fire`) | – | registry rows | – |
| C2 | `func_80800030_chnicecavemen` (first update) | local | wanted := none; variant 0x32/0x33/0x34 → fire flag 0x324/0x325/0x326, fed flag 0x16C/0x16D/0x16E (other variants: flags unset, read as 0); state: `ending_cutscene_runs` → 13; else fire set → (fed ? 12 : 10); else (fed ? 9 : 1); `play_animation(state)`; C12 | the variant as `placement_value()` | 0x32..0x34 | – | – |
| C3 | `func_80800128_chnicecavemen` (update) | block 0, state | `push_out_of_sphere(main, position, 60, 50)`; `update_expression(block 1, own, None)`; **1** fire set → `send_interrupt(main, 0x93)`, C8(8); else C15(texts_cold, 2). **5, 6** C13; exchange time (+0x10) > 0.75 → C8(7). **7** C13; `is_stopped` and food handed → `set_control_lock(main, 0)`, food handed := false; `start_dialog(0x17D7, 0xE, position, 0xA2)`; C8(fire ? 4 : 2). **9** fire → C8(8); else C15(texts_fed, 2). **10** C15(texts_warm, 3). **11** stopped → C8(12). **12** C15(texts_done, 4). Then C11, `update_palette(block palette)` | the food-handed word tested twice (as the C) | states of T3 | – | – |
| C4 | `func_808003B8_chnicecavemen` (on remove) | – | `release_expression(1)` | – | – | – | – |
| C5 | `func_808003D8_chnicecavemen` (message) | – | `DIALOG_ENDED` → C7(halves). `RESOURCES_ACQUIRED` → `ActorPalette::request_upload`. `SHOT_END` arg 9/12/16 → `set_input_frozen_of(main, false)`; C10 false → C20(3, 1), `start_dialog(fire ? 0x17D9 : 0x17D4, 0xE, position, 0xA2)`; → 4. arg 1 → C20(3, 1), `start_dialog(form 0x400 ? 0x1811 : 0x17FD, …)`; → 4; other args → 3. `PRE_DRAW` → C6(argument as the model). `DIALOG_AIM_YOURSELF` → `set_shot_scaled(framing, scale)`. `DIALOG_FRAME_SHOT` → C17(low half, high half unsigned). `ACTIVATED` → `acquire_expression(1, 0xA2)`, `set_look_limits(60, 15)`, `set_range(800)`. Others 0; handled 1 | – | – | – | – |
| C6 | `func_80800624_chnicecavemen` (pre-draw) | block palette | `standard_pre_draw`; b := `actor_id()` = 0x42C; dance := animation id 0x2D5 or 0x2D6; `set_part_selector(3, b)` (a third, unread argument: dance [D]); `(4, b)`; `(5, dance)`; `(7, variant − 0x31)`; `(8, variant − 0x31)`; fading → alpha := `truncate_to_i32(remap_cosine_eased(timer, 0, duration, 0, 255))` (§6.1 stop point); else alpha := (to = 0x7E7 ? 0 : 255); `set_fade_color(alpha, 255)`; `upload_palette(block palette, model)` | K&R | – | – | – |
| C7 | `func_8080077C_chnicecavemen` (dialog ended) | block exchange, state | **0x17D5, 0x1803**: answer > 0 → `start_track(0xE)`, C8(fire ? 6 : 5), `ItemExchange::init(exchange, wanted, −1, 1)`, `ItemExchange::begin`; else `start_dialog(0x17D6, 0xF, …)`. **0x17D7**: C9 false → C18; C8(fire ? 12 : 9). **0x17D8**: C19(1, 0x30); `spawn_collectible(jiggy 0x2D, None, 1, None)`. **0x17FD, 0x1811**: C18; C8(12). **Else**: roles over the four text tables (`role_of_dialog`, counts 7, 7, 7, 4): cold or warm table's role `is_for_own_form` → C21 → `start_dialog(C14(), 0x4E, …)`; else `set_dialog_camera(100, 0)`, `clear_dialog_choice()`, C18, C8(fire ? 10 : 1). Fed table → C18, C8(9). Done table → C9 false → C18; C8(12). None → C18, C8(the C2 choice without the ending) | K&R; the wanted item passed as a word (none: 0) | – | – | – |
| C8 | `func_80800AB8_chnicecavemen` (set state) | state | **7**: –. **11**: `has_animation_entry(0xB)` false → state 12, then as 12. **12**: C10. **8**: node by variant (0x10 / 0xC / 9; other variants 0); C19(node, 0x28) (a fourth, unread argument: the state [D]); `set_input_frozen_of(main, true)`; `start_palette_fade(block palette, 0x7E7, 3.0)` [D: the float passed as its bits] true → `create_from_script(position, None, 1.0, 1, sparkle)`. Then `play_animation(state)` | K&R `int` without `return` (§6.5: nothing) | – | – | – |
| C9 | `func_80800BF8_chnicecavemen` | – | `is_spawned(jiggy 0x2D)` → false; else `count_progress_flags(0x16C, 3)` = 3 and `count_progress_flags(0x324, 3)` = 3 (both evaluated) | – | – | – | – |
| C10 | `func_80800C6C_chnicecavemen` | state | C9 (called without its argument [D]) → `play_animation(4)`, `start_dialog(0x17D8, 0xE, position, 0xA2)`, true; else false | – | – | – | – |
| C11 | `func_80800CC8_chnicecavemen` (animation effects) | – | by animation id: **0x2CD** `has_passed(0.7)` → `drawn_point(bone 4)` some → particle script at a point 50 behind (yaw) and 30 up; `play_one_shot`; loop on. **0x2CF** `first_passed(marks)` and `chance(0.4)` (**one draw**, only when a mark passed) and `drawn_point(bone 5)` → `create_from_script(…, 3)`; loop := timer > 0.4. **0x2CE** `play_one_shot_at_any` (the row copied to the stack); loop := timer < 0.6. **0x2D0..0x2D2** three `play_in_channel(4, sounds-3D bit, position, row)` (`ChannelPool::play`) at a mark list, at 0.83, at 0.08. **0x2D6** two `play_one_shot` at 0.05 and 0.16 (audioquick 3). **0x2D4**, **0x2D3** one `play_one_shot_at_any`. **0x2E2** one at any; at 0.3 (bone 4) or 0.84 (bone 6) → `drawn_point` → `create_from_script` with `next_int_in(4, 8)` (**one draw**) at a point 20 behind (yaw − 30), 30 down. **0x2E1** one at any; one at 0.3. Then `update_loop_sound(position, loop, row)` | the ROM rows by symbol (T4) | animation ids listed | – | – |
| C12 | `func_80801200_chnicecavemen` | block palette | fire set or ending → 0x7E7, else 0x7E6; `load_palette` | K&R | – | – | – |
| C13 | `func_80801178_chnicecavemen` (take the food) | block | bone 4's point (`_subaddieskeleton_entrypoint_3`, 4a g1); `ItemExchange::update(exchange, own, the hand)` → food handed := true, `set_control_lock_at(main, 2, position)`, `set_progress_flag(fed flag)`, true | – | – | – | – |
| C14 | `func_8080126C_chnicecavemen` (ask for food) | local wanted | none → `chance(0.5)` (**one draw**): item 0x3CA if held else 0x3CB; else 0x3CB if held else 0x3CA. Some and not held → the other item. → wanted = 0x3CA ? 0x17D5 : 0x1803 | K&R; held = `item_count(main, item)` > 0 (the second test: ≠ 0) | – | – | – |
| C15 | `func_8080134C_chnicecavemen` (talk on approach) | Content rules | rules.camera (+0xE) := shot; `approach_by_form(position, rules, texts)` none → false; role ≠ `OTHER_FORM` → C20(2, 0); true | the rules record written (K6: `Content` state) | – | – | – |
| C16 | `func_80801580_chnicecavemen` (can hand food) | – | `has_transformation_in(main, 0x201)`, `player_within_circle(position, 300)`, then item 0x3CA or 0x3CB held | – | – | – | – |
| C17..C20 | `func_808013D0_chnicecavemen`, `func_80801428_chnicecavemen`, `func_80801464_chnicecavemen`, `func_80801508_chnicecavemen` | local shot | 5c-5's F-S5, F-S1, F-S2, F-S3 (§0.5): owner 0x13, no phase-3 arm in F-S2, no speaker in F-S3 (`main_enter_pod` with a fourth, unread argument; `main_start_node_camera` likewise [D]); F-S1's leave call with an unread second argument [D] | K&R `int` without `return` (C18..C20: nothing) | – | – | – |
| C21 | `func_80801604_chnicecavemen` (pit first update) | local lit flag | variant 0x32, 0x33 → `fire::init_fire(1.2, 50, 15, 13)`, lit flag := variant + 0x2F2; 0x34 → `(1.5, 100, 20, 5)`, lit flag 0x326, `set_scale(1.0)` [D: floats as bits]; lit or ending → `set_collidable(false)`, `start_animation(2)` | other variants: flag 0 | – | – | – |
| C22 | `func_808016E8_chnicecavemen` (pit message) | flag | `SHOT`: the hitter's marker `has_actor()` (its halfword +0x18 bit 0, as flamer's `set_on_fire`) → `send_to_marker(hitter, Message::IGNITED_BY, 0)` (D3); `set_collidable(false)`, `start_animation(2)`, `set_progress_flag(lit)`, `start_track_if_free(0xE)`; 1. Others → `fire_on_message(event, argument)` | the argument as a marker | – | – | – |
| C23 | `chnicecavemenguard_entrypoint_0` | – | – | descriptor | – | registry row | – |
| C24 | `func_8080000C_chnicecavemenguard` (guard first update) | local | ending → `play_animation(6)`; else flag 0x186 → `mark_for_deletion`, return; `set_scale(scale × 1.25)`; block point := position moved 150 along yaw + 180; `set_path_speed(400)`; `set_snap_to_floor` | K&R | – | – | – |
| C25 | `func_808000D4_chnicecavemenguard` (guard update) | state | `send_interrupt(main, CAVE_GUARD_PRESENT)`; expression present → update. **1** blocking; C30; not in forms 0x60000 → `approach_by_form(texts, 5)`. **2** blocking; C30. **3** blocking; C31; stopped → `stop_loop_sound`, `start_dialog(0x17E7, 7, position, 0x96)`, `play_animation(2)`. **4** C32; stopped → `start_dialog(0x17E8, 4, …)`, `play_animation(5)`. **5** C33; `follow_path_to_end`; `push_out_of_sphere(main, position, 80, 100)`; `at_path_end` → set flag 0x186, `main_release_pod`, `set_input_frozen_of(main, false)`. **6** C31. Then state (re-read) ≠ 5 → `keep_out_of_sphere(position, 100, 180, 0xA)` & 2 → `push_caught_players(9, position)`; blocking and `keep_out_of_turned_box(block point, rotation, low, high, 2)` & 2 → `push_caught_players(9, position)` | – | – | – | – |
| C26 | `func_80800388_chnicecavemenguard` (on remove) | – | C35 | – | – | – | – |
| C27 | `func_808003A8_chnicecavemenguard` (message) | state | `DIALOG_ENDED` → C29. `SMALL_ROAR_SHORT`/`_LONG` → `attack_on(main, own)` = `TREX_SMALL_ROAR` and state 1 → `play_animation(3)`. `LARGE_ROAR` → = `TREX_LARGE_ROAR` and state 1 → `main_enter_pod_with_node_camera(own, None, 6, 0x20)`, `set_input_frozen_of(main, true)`, `play_animation(4)`. `RESOURCES_ACQUIRED` → C34; `RESOURCES_RELEASED` → C35; `PRE_DRAW` → C28. Others 0; handled 1 | K&R | – | – | – |
| C28 | `func_808004FC_chnicecavemenguard` (pre-draw) | – | `standard_pre_draw`; parts 5 := 1, 6 := 1, 8 := 3; state 5 → 4 := 0, 7 := 0; state 4 and timer > 0.26 → 4 := 0, 7 := 1; else 4 := 1, 7 := 0 | K&R | – | – | – |
| C29 | `func_808005D4_chnicecavemenguard` (dialog ended) | – | dialog ≠ 0x17E8 → `play_animation(1)` | `s32` without `return` (§6.5) | – | – | – |
| C30 | `func_80800600_chnicecavemenguard` | – | – (empty) | – | – | – | – |
| C31 | `func_80800608_chnicecavemenguard` (startled sounds) | `loop_sound` (+0x5F) | none → `run_sound_script(None, position, row)`; the first of four marks passed → `set_source_sound`, `set_source_pitch` (row + `next_float_in(−0.02, 0.02)`, **one draw**), `set_source_volume`, `play_source`; then `play_one_shot_at_any` | the marks: floats read through an integer view and passed as the float [D] (checked in the assembly) | – | – | – |
| C32 | `func_80800730_chnicecavemenguard` | – | `play_one_shot` at 0.0 (audioquick 3) | – | – | – | – |
| C33 | `func_8080075C_chnicecavemenguard` | – | `play_one_shot_at_any` (the mark row copied to the stack) | – | – | – | – |
| C34 | `func_808007A8_chnicecavemenguard` | block 1 | none → `acquire_expression(1, 0x96)`, `set_look_limits(60, 15)`, `set_range(800)` [D: bits] | `s32` without `return` | – | – | – |
| C35 | `func_8080080C_chnicecavemenguard` | block 1 | present → `release_expression(1)` | – | – | – | – |

Exceptions: none to O6/O7. **O9**: none. Random: C11 (one `chance`,
one `next_int_in`), C14 (one `chance`), C31 (one `next_float_in`).

### 2.1 Main items of the calls (plan check 5c-3, 2026-12-22)

Every callee of the unit's originals outside the group, with main's item (found by its `#[doc(alias)]`), its bound and how a hook reaches it (rule 19/19a: direct where the bound fits in `ActorWorld`, else a services method with the existing world-trait method's name, or a name main's services traits already use with the same parameters, or the port item's name). Generated from main and the decomp's call lists; a row of §2 that names a call differently means this item. The three TUs' rows are one table (the cavemen, the fire pit, the guard). The cavemen's pod and dialog-camera calls are made only in the merged shot wrappers (C17..C20) and C5's `DIALOG_AIM_YOURSELF` arm: they are 5c-5's `DialogShotServices` methods (`PC_5c-5.md` §8), which `OogleBoogleServices` extends; the guard's (C25, C27) are main's `main_enter_pod_with_node_camera` and `main_release_pod`. The fire pit's update and draw slots are main's `fire::update_fire` and `fire::draw_fire` (`chfirefx` entry points 3 and 4, bound `FireBounds`): the family's services trait has `FireBounds` as a supertrait, as `init_fire` and `fire_on_message` need.

| Original | Main item | Bound | Reach |
|---|---|---|---|
| `func_800F12D4` | `bt_core::math::scalar::remap_cosine_eased` | no world | direct |
| `func_800EF1B8` | `bt_core::math::vec3::add_assign_xz_direction` | no world | direct |
| `func_800EE7F8` | `bt_core::math::vec3::copy` | no world | direct |
| `func_80100094` | `bt_game_core::actors::framework::array::Actor::local_data` | method of `Actor` | direct: `block`/`block_mut` of the kind's state (5-0 §3.6) |
| `func_80102FDC` | `bt_game_core::actors::framework::body::Actor::set_scale` | method of `Actor` | direct (through `ActorWorld`) |
| `_subaddieitem_entrypoint_0` | `bt_game_core::actors::framework::kit::item_exchange::ItemExchange::init` | method of `ItemExchange` | direct (a method of the `ItemExchange` the kind's block holds; no world) |
| `_subaddiepalette_entrypoint_4` | `bt_game_core::actors::framework::kit::palette::ActorPalette::request_upload` | method of `ActorPalette` | direct (a method of the kind's `ActorPalette` over the `Actor`) |
| `_subaddiepalette_entrypoint_2` | `bt_game_core::actors::framework::kit::palette::start_palette_fade` | no world | direct (takes `&mut Framework`) |
| `_subaddiedialog_entrypoint_10` | `bt_game_core::actors::framework::kit::talk::DialogRole::is_for_own_form` | method of `DialogRole` | direct (a pure associated function of `DialogRole`) |
| `func_800FFAB0` | `bt_game_core::actors::framework::manager::Framework::mark_for_deletion` | method of `Framework` | direct (through `ActorWorld`) |
| `func_8010A570` | `bt_game_core::actors::framework::markers::set_collidable` | `ActorWorld` | direct |
| `func_8010114C` | `bt_game_core::actors::framework::messages::send_to_marker` | `ActorWorld` | direct |
| `func_8010CB84` | `bt_game_core::actors::framework::player_sense::PlayerSense::player_within_circle` | method of `PlayerSense` | direct (through `ActorWorld`) |
| `func_800FC660` | `bt_audio::music::tracks::Music::start_track_at` | method of `Music` | services: `MusicWorld::start_track(&mut self, track: i32)` |
| `func_800FC6B0` | `bt_audio::music::tracks::Music::start_track_if_free` | method of `Music` | services: `MusicWorld::start_track_if_free(&mut self, track: i32)` |
| `func_800C3BDC` | `bt_audio::sfx::SoundSources::play` | method of `SoundSources` | services: `SoundWorld::play_source(&mut self, source: Option<SourceId>)` |
| `func_800C31DC` | `bt_audio::sfx::SoundSources::set_pitch` | method of `SoundSources` | services: `SoundWorld::set_source_pitch(&mut self, source: SourceId, pitch: f32)` |
| `func_800C301C` | `bt_audio::sfx::SoundSources::set_sound` | method of `SoundSources` | services: `SoundWorld::set_source_sound(&mut self, source: SourceId, sound: i32)` |
| `func_800C3058` | `bt_audio::sfx::SoundSources::set_volume` | method of `SoundSources` | services: `SoundWorld::set_source_volume(&mut self, source: SourceId, volume: u32)` |
| `func_8010D930` | `bt_audio::sfx::channel_pool::ChannelPool::play` | method of `ChannelPool` | services: `HitWorld::play_in_channel(&mut self, category: usize, pan_mode: i32, position: &Vec3, script: SoundScriptRef)` (main's world-trait method, `subsystems::combat`) |
| `func_800C4350` | `bt_audio::sfx::script::SoundSources::run_script` | method of `SoundSources` | services: `SoundWorld::run_sound_script( &mut self, source: Option<SourceId>, position: Option<&Vec3>, script: Option<SoundScriptRef>, ) -> Option<SourceId>` |
| `func_800DC298` | `bt_core::math::rng::Rng::chance` | method of `Rng` | services: `chance(&mut self, probability: f32) -> bool` (as main's `Area51GateServices`, `BeehiveServices`, `BillDrillServices`) |
| `func_800DC178` | `bt_core::math::rng::Rng::next_float_in` | method of `Rng` | services: `next_float_in(&mut self, low: f32, high: f32) -> f32` (as main's `BatteryServices`, `BreakServices`, `FireTorchServices`) |
| `func_800DC128` | `bt_core::math::rng::Rng::next_int_in` | method of `Rng` | services: `next_int_in(&mut self, low: i32, high: i32) -> i32` (as main's `BatteryServices`, `BillDrillServices`, `HoneyServices`) |
| `func_801022E4` | `bt_game_core::actors::framework::animation::playback::animation_id` | `AnimationWorld` | services: `animation_id(&mut self, actor: ActorIndex) -> i32` (as main's `AnimSlotServices`, `BeehiveServices`, `CharacterServices`) |
| `func_80101E4C` | `bt_game_core::actors::framework::animation::playback::first_passed` | `AnimationWorld` | services: `first_passed(&mut self, actor: ActorIndex, times: &[f32]) -> Option<usize>` (as main's `BeehiveServices`, `PickupKindsServices`) |
| `func_801021BC` | `bt_game_core::actors::framework::animation::playback::has_animation_entry` | `AnimationWorld` | services: `has_animation_entry` (the port item's name) |
| `func_80101E14` | `bt_game_core::actors::framework::animation::playback::has_passed` | `AnimationWorld` | services: `has_passed(&mut self, actor: ActorIndex, time: f32) -> bool` (as main's `BeehiveServices`, `StatueServices`, `SwitchServices`) |
| `func_80101DDC` | `bt_game_core::actors::framework::animation::playback::is_stopped` | `AnimationWorld` | services: `is_stopped(&mut self, actor: ActorIndex) -> bool` (as main's `StatueServices`, `SwitchServices`, `TntServices`) |
| `func_80102424` | `bt_game_core::actors::framework::animation::playback::play_animation` | `AnimationWorld + EngineWorld` | services: `play_animation(&mut self, actor: ActorIndex, index: AnimationIndex)` (as main's `BatteryServices`, `BeehiveServices`, `CannonServices`) |
| `func_80101FDC` | `bt_game_core::actors::framework::animation::playback::start_animation` | `AnimationWorld + EngineWorld` | services: `start_animation(&mut self, actor: ActorIndex, index: AnimationIndex)` (as main's `BillDrillServices`, `BubbleElevatorServices`, `CratesServices`) |
| `func_80101F24` | `bt_game_core::actors::framework::animation::playback::timer` | `AnimationWorld` | services: `animation_timer(&mut self, actor: ActorIndex) -> f32` (as main's `BatteryServices`, `BeehiveServices`, `CannonServices`) |
| `_suexpression_entrypoint_7` | `bt_game_core::actors::framework::expression::Actor::acquire_expression` | method of `Actor` | services: `acquire_expression(&mut self, actor: ActorIndex, slot: usize, model: i16, yaw_limit: f32, pitch_limit: f32)` with `_12` (5a `jinjo`'s method, D-W5-52: the block is the handle table's); `set_range` (`_17`) on the block the services hand back, or one more method |
| `_suexpression_entrypoint_8` | `bt_game_core::actors::framework::expression::Actor::release_expression` | method of `Actor` | services: `release_expression(&mut self, actor: ActorIndex, slot: usize)` (5a `jinjo`, D-W5-52) |
| `_suexpression_entrypoint_12` | `bt_game_core::actors::framework::expression::ExpressionBlock::set_look_limits` | method of `ExpressionBlock` | with `_7` (above); alone: services `set_expression_limits(&mut self, actor: ActorIndex, yaw_limit: f32, pitch_limit: f32)` (5a `jinjo`) |
| `_suexpression_entrypoint_17` | `bt_game_core::actors::framework::expression::ExpressionBlock::set_range` | method of `ExpressionBlock` | services `set_expression_range(&mut self, actor: ActorIndex, range: u32)` (D-W5-52, as `set_expression_limits`) |
| `_suexpression_entrypoint_10` | `bt_game_core::actors::framework::expression::update_expression` | `ActorWorld + ExpressionWorld + ModelWorld + EngineWorld + DialogWorld + PlayerWorld` | services: `update_expression(&mut self, actor: ActorIndex, target: Option<&Vec3>)` (as main's `JinjoServices`) |
| `_subaddieaudioquick_entrypoint_4` | `bt_game_core::actors::framework::kit::audio::play_one_shot_at_any` | `AnimationWorld + SoundWorld` | services: `play_one_shot_at_any( &mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc, times: &[f32], ) -> bool` (as main's `FootwearServices`) |
| `_subaddieaudioquick_entrypoint_3` | `bt_game_core::actors::framework::kit::audio::play_one_shot_at` | `AnimationWorld + SoundWorld` | services: `play_one_shot_at( &mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc, time: f32, ) -> bool` (as main's `BatteryServices`, `FootwearServices`) |
| `_subaddieaudioquick_entrypoint_2` | `bt_game_core::actors::framework::kit::audio::play_one_shot` | `ActorWorld + SoundWorld` | services: `play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc)` (as main's `Area51GateServices`, `DumbwaiterServices`, `WallCrusherServices`) |
| `_subaddieaudioloop_entrypoint_2` | `bt_game_core::actors::framework::kit::audio::stop_loop_sound` | `ActorWorld + SoundWorld` | services: `stop_loop_sound(&mut self, actor: ActorIndex)` (as main's `BubbleElevatorServices`, `FireServices`, `FireTorchServices`) |
| `_subaddieaudioloop_entrypoint_4` | `bt_game_core::actors::framework::kit::audio::update_loop_sound` | `ActorWorld + SoundWorld` | services: `update_loop_sound( &mut self, actor: ActorIndex, position: &Vec3, enable: bool, sound: SoundDesc, ) -> bool` (as main's `BatteryServices`, `DumbwaiterServices`, `SpellServices`) |
| `_subaddieitem_entrypoint_2` | `bt_game_core::actors::framework::kit::item_exchange::ItemExchange::begin` | method of `ItemExchange` | services: `item_exchange_begin(&mut self, exchange: &mut ItemExchange)` (bound `PlayerWorld`) |
| `_subaddieitem_entrypoint_3` | `bt_game_core::actors::framework::kit::item_exchange::ItemExchange::update` | method of `ItemExchange` | services: `item_exchange_update(&mut self, exchange: &mut ItemExchange, receiver: ActorIndex, hand_over_point: Option<&Vec3>) -> bool` (bound `ExchangeWorld`) |
| `_subaddiepalette_entrypoint_0` | `bt_game_core::actors::framework::kit::palette::ActorPalette::load_palette` | method of `ActorPalette` | services: `load_palette` (the port item's name) |
| `_subaddiepalette_entrypoint_1` | `bt_game_core::actors::framework::kit::palette::update_palette` | `ActorWorld + ModelWorld + EngineWorld` | services: `update_palette` (the port item's name) |
| `_subaddiepalette_entrypoint_3` | `bt_game_core::actors::framework::kit::palette::upload_palette` | `ActorWorld + ModelWorld + ModelRenderWorld` | services: `upload_palette` (the port item's name) |
| `_subaddieskeleton_entrypoint_3` | `bt_game_core::actors::framework::kit::skeleton::drawn_point_or_position` | `ActorWorld + EngineWorld` | services: `drawn_point_or_position` (the port item's name) |
| `_subaddieskeleton_entrypoint_2` | `bt_game_core::actors::framework::kit::skeleton::drawn_point` | `ActorWorld + EngineWorld` | services: `drawn_point(&mut self, actor: ActorIndex, point: i32) -> Option<Vec3>` (as main's `BatteryServices`) |
| `_subaddiedialog_entrypoint_8` | `bt_game_core::actors::framework::kit::talk::approach_by_form` | `ApproachWorld` | services: `approach_by_form( &mut self, actor: ActorIndex, point: &Vec3, rules: &ApproachRules, texts: &[FormDialog], ) -> Option<u32>` (as main's `SuperstashServices`) |
| `_subaddiedialog_entrypoint_9` | `bt_game_core::actors::framework::kit::talk::role_of_dialog` | `ActorWorld + PlayerWorld + PartyWorld` | services: `role_of_dialog` (the port item's name) |
| `_subaddiedialog_entrypoint_11` | `bt_game_core::actors::framework::kit::talk::start_dialog` | `DialogWorld` | services: `start_dialog( &mut self, owner: Option<MarkerId>, dialog: u32, options: u32, camera_target: &Vec3, argument: i16, ) -> u32` (as main's `BatteryDoorServices`, `BubbleElevatorServices`, `JiggyServices`) |
| `func_801015D0` | `bt_game_core::actors::framework::model_draw::standard_pre_draw` | `DrawWorld` | services: `standard_pre_draw` (the port item's name) |
| `func_800F52B8` | `bt_game_core::actors::player::abilities::attack_on` | `PlayersState + AbilityActionsWorld` | services: `PlayerWorld::attack_on(&mut self, player: PlayerSlot, target: Option<MarkerId>) -> AttackKind` |
| `func_800F640C` | `bt_game_core::actors::player::abilities::item_count` | `AbilityActionsWorld` | services: `PlayerWorld::item_count(&mut self, player: PlayerSlot, item: i32) -> i32` (D9) |
| `func_800F4F34` | `bt_game_core::actors::player::api::actions::push_out_of_sphere` | `PlayersState + BySlotServices` | services: `PlayerWorld::push_out_of_sphere( &mut self, player: PlayerSlot, centre: &Vec3, height: f32, radius: f32, ) -> bool` |
| `func_800F7F98` | `bt_game_core::actors::player::api::actions::set_input_frozen_of` | `PlayersState` | services: `PlayerWorld::set_input_frozen_of(&mut self, player: PlayerSlot, frozen: bool)` |
| `func_800F64A4` | `bt_game_core::actors::player::api::queries::has_transformation_in` | `PlayersState` | services: `PlayerWorld::has_transformation_in( &mut self, player: PlayerSlot, transformations: TransformationMask, ) -> bool` |
| `func_800F8300` | `bt_game_core::actors::player::lifecycle::Player::set_control_lock_at` | method of `Player` | services: `PlayerWorld::set_control_lock_at(&mut self, player: PlayerSlot, lock: ControlLock, target: Option<&Vec3>)` |
| `func_800F82D4` | `bt_game_core::actors::player::lifecycle::Player::set_control_lock` | method of `Player` | services: `PlayerWorld::set_control_lock(&mut self, player: PlayerSlot, lock: ControlLock)` |
| `func_800F54E4` | `bt_game_core::actors::player::party::roster::Players::main` | method of `Players` | services: `PartyWorld::main_player(&mut self) -> PlayerSlot` |
| `func_800F7B9C` | `bt_game_core::actors::player::state_machine::send_interrupt` | `PlayersState + StateTableWorld` | services: `StateMachineWorld::send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId) -> InterruptReply` |
| `func_800D0A9C` | `bt_game_core::collectibles::registry::is_spawned` | `CollectibleServices` | services: `CollectiblesWorld::is_spawned(&mut self, item: CollectibleRef) -> bool` |
| `func_800D1000` | `bt_game_core::collectibles::registry::spawn_collectible` | `CollectibleServices` | services: `CollectiblesWorld::spawn_collectible( &mut self, item: CollectibleRef, position: Option<&Vec3>, mode: u32, parent: Option<MarkerId>, )` |
| `_capod_entrypoint_13` | `bt_game_core::subsystems::camera::pod::main_enter_pod_with_node_camera` | `PodWorld` | services: `main_enter_pod_with_node_camera( &mut self, track: Option<MarkerId>, target: Option<MarkerId>, node: i32, flags: PodFlags, ) -> bool` (as main's `JinjoServices`, `SpellServices`, `WaspStatueServices`) |
| `_capod_entrypoint_2` | `bt_game_core::subsystems::camera::pod::main_enter_pod` | `PodWorld` | `DialogShotServices::main_enter_pod` (PC_5c-5 §8; the unit's services trait extends it) |
| `_capod_entrypoint_3` | `bt_game_core::subsystems::camera::pod::main_leave_pod` | `PodWorld` | `DialogShotServices::main_leave_pod` (PC_5c-5 §8; the unit's services trait extends it) |
| `_capod_entrypoint_14` | `bt_game_core::subsystems::camera::pod::main_release_pod` | `PodWorld` | services: `main_release_pod(&mut self, keep_view: bool) -> i32` (as main's `WashingMachineSwitchServices`) |
| `_capod_entrypoint_7` | `bt_game_core::subsystems::camera::pod::main_set_dialog_shot` | `PodWorld` | `DialogShotServices::main_set_dialog_shot` (PC_5c-5 §8; the unit's services trait extends it) |
| `_capod_entrypoint_8` | `bt_game_core::subsystems::camera::pod::main_set_pod_camera_kind` | `PodWorld` | `DialogShotServices::main_set_pod_camera_kind` (PC_5c-5 §8; the unit's services trait extends it) |
| `_capod_entrypoint_6` | `bt_game_core::subsystems::camera::pod::main_start_node_camera` | `PodWorld` | `DialogShotServices::main_start_node_camera` (PC_5c-5 §8; the unit's services trait extends it) |
| `_glcutDll_entrypoint_20` | `bt_game_core::subsystems::cutscene::director::ending_cutscene_runs` | `DirectorBounds` | services: `CutsceneWorld::ending_cutscene_runs(&mut self) -> bool` |
| `_gcdialogcamera_entrypoint_0` | `bt_game_core::subsystems::dialog::camera::ShotCode::dialog_camera_takes` | method of `ShotCode` | `DialogShotServices::dialog_camera_takes` (PC_5c-5 §8; the unit's services trait extends it) |
| `_gcdialogcamera_entrypoint_8` | `bt_game_core::subsystems::dialog::camera::place_at_player` | `DialogCameraBounds` | `DialogShotServices::place_at_player` (PC_5c-5 §8; the unit's services trait extends it) |
| `_gcdialogcamera_entrypoint_5` | `bt_game_core::subsystems::dialog::camera::set_shot_direction` | `DialogCameraBounds` | `DialogShotServices::set_shot_direction` (PC_5c-5 §8; the unit's services trait extends it) |
| `_gcdialogcamera_entrypoint_4` | `bt_game_core::subsystems::dialog::camera::set_shot_position` | `DialogCameraBounds` | `DialogShotServices::set_shot_position` (PC_5c-5 §8; the unit's services trait extends it) |
| `_gcdialogcamera_entrypoint_3` | `bt_game_core::subsystems::dialog::camera::set_shot_scaled` | `DialogCameraBounds` | `DialogShotServices::set_shot_scaled` (PC_5c-5 §8; the unit's services trait extends it) |
| `func_800C0850` | `bt_game_core::subsystems::dialog::clear_dialog_choice` | `DialogState + DialogWorld` | services: `DialogWorld::clear_dialog_choice(&mut self)` |
| `func_800C01A8` | `bt_game_core::subsystems::dialog::set_dialog_camera` | `DialogWorld` | services: `DialogWorld::set_dialog_camera(&mut self, shot: i16, argument: i32)` |
| `_chfirefx_entrypoint_5` | `bt_game_core::subsystems::effects::fire::fire::fire_on_message` | `FireBounds` | services: `fire_on_message` (the port item's name) |
| `_chfirefx_entrypoint_2` | `bt_game_core::subsystems::effects::fire::fire::init_fire` | `FireBounds` | services: `init_fire` (the port item's name) |
| `func_80105A5C` | `bt_game_core::subsystems::paths::follower::at_path_end` | `ActorWorld + PathState` | services: `at_path_end` (the port item's name) |
| `func_80105854` | `bt_game_core::subsystems::paths::follower::follow_path_to_end` | `PathsEnv` | services: `follow_path_to_end` (the port item's name) |
| `func_80105A9C` | `bt_game_core::subsystems::paths::follower::set_path_speed` | `ActorWorld + PathState` | services: `set_path_speed(&mut self, actor: ActorIndex, speed: f32)` (as main's `LightDemonServices`) |
| `func_80105BAC` | `bt_game_core::subsystems::paths::follower::set_snap_to_floor` | `ActorWorld + PathState` | services: `set_snap_to_floor` (the port item's name) |
| `_sudeflect_entrypoint_0` | `bt_game_core::subsystems::physics::deflect::keep_out_of_sphere` | `DeflectWorld` | services: `keep_out_of_sphere` (the port item's name; D-W5-18's `DeflectWorld`) |
| `_sudeflect_entrypoint_3` | `bt_game_core::subsystems::physics::deflect::keep_out_of_turned_box` | `DeflectWorld` | services: `keep_out_of_turned_box` (the port item's name) |
| `_sudeflect_entrypoint_4` | `bt_game_core::subsystems::physics::deflect::push_caught_players` | `DeflectWorld` | services: `push_caught_players` (the port item's name) |
| `func_800DA980` | `bt_game_core::subsystems::progress::GameFlags::count_set` | method of `GameFlags` | services: `ProgressWorld::count_progress_flags(&mut self, first: GameFlag, count: i32) -> i32` |
| `func_800DA298` | `bt_game_core::subsystems::progress::GameFlags::get` | method of `GameFlags` | services: `ProgressWorld::progress_flag(&mut self, flag: GameFlag) -> bool` |
| `func_800DA544` | `bt_game_core::subsystems::progress::GameFlags::set` | method of `GameFlags` | services: `ProgressWorld::set_progress_flag(&mut self, flag: GameFlag)` |
| `func_800DF6BC` | `bt_render::model::settings::DrawSettings::set_fade_color` | method of `DrawSettings` | services: `ModelRenderWorld::set_fade_color(&mut self, value: i32, env_alpha: i32)` |
| `func_800DF744` | `bt_render::model::settings::DrawSettings::set_part_selector` | method of `DrawSettings` | services: `ModelRenderWorld::set_part_selector(&mut self, part: i32, value: i32)` |
| `func_800BBCB8` | `bt_render::particles::script::create_from_script` | no world | services: `create_from_script( &mut self, position: &Vec3, point: Option<&Vec3>, scale: f32, count: i32, script: ParticleScriptRef, )` (as main's `BreakServices`, `LinkGrillsServices`, `WashingMachineSwitchServices`) |
| `func_800BABB8` | `bt_render::particles::script::run_script` | no world | services: `run_particle_script( &mut self, emitter: EmitterId, position: Option<&Vec3>, point: Option<&Vec3>, scale: f32, script: ParticleScriptRef, ) -> EmitterId` (as main's `BreakServices`, `JiggyServices`, `PerspexBoxServices`) |


## 3. State (ids T)

T4: `OogleBoogleState { rules: ApproachRules }` in `Content::npc` (K6):
the approach rules record whose camera byte C15 writes before each
approach; initial value the ROM's.

## 4. Types (ids T)

Declared in `workers/p5/g5c3/src/npc/oogle_boogles.rs`: T1
`CavemanLocal`, T2 `CavemanBlock` (exchange, `ActorPalette`, food
handed), T3 `states` (COLD_AND_HUNGRY 1, THANKS_COLD 2, THANKS_WARM 4,
TAKES_FOOD_COLD 5, TAKES_FOOD_WARM 6, EATS 7, WARMS_UP 8, FED_COLD 9,
WARM_HUNGRY 10, DANCE_START 11, WARM_AND_FED 12, CREDITS 13), T4 (§3),
T5 `OogleBoogleData` (four text tables, framing, sparkle, the effects'
rows as `CavemanEffects` by symbol), `fire_pit::FirePitLocal` (lit flag
at +0x28), `guard::states` (BLOCKING 1, TALKING 2, STARTLED 3, SCARED 4,
LEAVING 5, CREDITS 6), `guard::GuardLocal { block_point }`,
`guard::GuardData` (rules, texts, box, `StartleSounds`), constants
`CAVEMAN_SHOT` (owner 0x13), `CAVE_GUARD_PRESENT` (0x92 is the
catalogue's `Message::IGNITED_BY`, on main, D3).

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1..F3 | `chnicecavemen_entrypoint_0`, `chnicecavemen_entrypoint_1`, `chnicecavemen_entrypoint_2` | `caveman_3a6_info`, `caveman_42b_info`, `caveman_42c_info` (Q-5c3-2) | ported | C1 | fixed |
| F4 | `chnicecavemen_entrypoint_3` | `fire_pit::fire_pit_info` (Q-5c3-3) | ported | C1 | fixed |
| F5 | `func_80800030_chnicecavemen` | `first_update` | ported | C2 | fixed |
| F6 | `func_80800128_chnicecavemen` | `update` | ported | C3 | fixed |
| F7 | `func_808003B8_chnicecavemen` | `on_remove` | ported | C4 | fixed |
| F8 | `func_808003D8_chnicecavemen` | `on_message` | ported | C5 | fixed |
| F9 | `func_80800624_chnicecavemen` | `pre_draw(model)` | ported | C6 | fixed |
| F10 | `func_8080077C_chnicecavemen` | `dialog_ended(dialog, answer)` | ported | C7 | fixed |
| F11 | `func_80800AB8_chnicecavemen` | `set_state` | ported | C8 | fixed |
| F12 | `func_80800BF8_chnicecavemen` | `all_warm_and_fed -> bool` | ported | C9 | fixed |
| F13 | `func_80800C6C_chnicecavemen` | `offer_jiggy -> bool` | ported | C10 | fixed |
| F14 | `func_80800CC8_chnicecavemen` | `animation_effects` | ported | C11 | fixed |
| F15 | `func_80801178_chnicecavemen` | `take_food -> bool` | ported | C13 | fixed |
| F16 | `func_80801200_chnicecavemen` | `load_palette` | ported | C12 | fixed |
| F17 | `func_8080126C_chnicecavemen` | `ask_for_food -> DialogId` | ported | C14 | preferred |
| F18 | `func_8080134C_chnicecavemen` | `talk_on_approach(texts, shot) -> bool` | ported | C15 | fixed |
| F19 | `func_808013D0_chnicecavemen` | `answer_dialog_shot` → `dialog_shot::answer_dialog_shot` | merged | C17 | fixed |
| F20 | `func_80801428_chnicecavemen` | `end_shot` → `dialog_shot::end_shot` | merged | C18 | fixed |
| F21 | `func_80801464_chnicecavemen` | `frame_for_dialog` → `dialog_shot::frame_for_dialog` | merged | C19 | fixed |
| F22 | `func_80801508_chnicecavemen` | `start_node_shot` → `dialog_shot::start_node_shot(…, None)` | merged | C20 | fixed |
| F23 | `func_80801580_chnicecavemen` | `can_hand_food -> bool` | ported | C16 | fixed |
| F24 | `func_80801604_chnicecavemen` | `fire_pit::first_update` | ported | C21 | fixed |
| F25 | `func_808016E8_chnicecavemen` | `fire_pit::on_message` | ported | C22 | fixed |
| F26 | `chnicecavemenguard_entrypoint_0` | `guard::guard_info` | ported | C23 | fixed |
| F27 | `func_8080000C_chnicecavemenguard` | `guard::first_update` | ported | C24 | fixed |
| F28 | `func_808000D4_chnicecavemenguard` | `guard::alternative_update` (the descriptor's slot) | ported | C25 | fixed |
| F29 | `func_80800388_chnicecavemenguard` | `guard::on_remove` | ported | C26 | fixed |
| F30 | `func_808003A8_chnicecavemenguard` | `guard::on_message` | ported | C27 | fixed |
| F31 | `func_808004FC_chnicecavemenguard` | `guard::pre_draw` | ported | C28 | fixed |
| F32 | `func_808005D4_chnicecavemenguard` | `guard::dialog_ended` | ported | C29 | fixed |
| F33 | `func_80800600_chnicecavemenguard` | `guard::idle_effects` (empty) | ported | C30 | fixed |
| F34 | `func_80800608_chnicecavemenguard` | `guard::startled_sounds` | ported | C31 | fixed |
| F35 | `func_80800730_chnicecavemenguard` | `guard::scared_sound` | ported | C32 | fixed |
| F36 | `func_8080075C_chnicecavemenguard` | `guard::leaving_sounds` | ported | C33 | fixed |
| F37 | `func_808007A8_chnicecavemenguard` | `guard::acquire_expression` | ported | C34 | fixed |
| F38 | `func_8080080C_chnicecavemenguard` | `guard::release_expression` | ported | C35 | fixed |

38 originals, 38 entries. F19..F22 are thin wrappers that keep the
aliases and hold the phase in `CavemanLocal::shot`.

## 6. The cut

`oogle_boogles.rs` (the cavemen; declares `fire_pit` and `guard`),
`oogle_boogles/fire_pit.rs` and `oogle_boogles/guard.rs` (the mapping's
three targets, main's form as `beehive/walking.rs`); `OogleBoogleData`, `GuardData` and the state
in `Content::npc`. 1,299 lines of C.

## 7. Idioms

- The wanted item as `Option<ItemId>` (O4: 0 is "none asked yet"); the
  exchange gets the word back (none: 0) through the adapter.
- The three caveman kinds share every hook; the info functions differ
  only by the descriptor (one `kind!` each).
- C5's `SHOT_END` replies 3/4 as named constants of 5c-5's reply set.

## 8. Names (ids N)

N1 flags: fire pits lit 0x324..0x326 (`TDL_FIRE_PIT_LIT`), cavemen fed
0x16C..0x16E (`TDL_OOGLE_FED`), guard gone 0x186 (`TDL_CAVE_GUARD_GONE`).
N2 items: 0x3CA, 0x3CB (`TDL_FOOD_A`, `_B`; kept, the author may rename:
P2-22), jiggy 0x2D.
N3 palettes 0x7E6 (cold), 0x7E7 (warm). N4 messages: `Message::IGNITED_BY`
(0x92; D3), `Message::LARGE_ROAR`, `SMALL_ROAR_SHORT`, `SMALL_ROAR_LONG` (the catalogue, on main).
N5 interrupts: 0x93 (`WARM_UP_SHOT`, the caveman to the player),
`CAVE_GUARD_PRESENT` 0x7E: private `InterruptId` constants (main names
none). Forms 0x201, 0x400, 0x60000 as
4c's `TransformationMask` constants.

## 9. For the specification and the adapter

- C6: the stop point is the float-to-int of the fade's blend
  (`truncate_to_i32`); the adapter records the alpha.
- C11 draws one random number only when its condition reaches the call
  (C order of `&&`); C14 one per first ask.
- C2, C21: placement variants outside 0x32..0x34 leave the flags 0
  (flag 0 is read; the specification keeps it).

## 10. Considered and rejected

- Merging the guard's `acquire_expression` / `release_expression` with
  5c-2's `boggy_kids::common` (N-12 across groups): the release is an
  exact copy, the acquire differs by literals (model 0x96, limits 60/15,
  range 800 against 60/20, 1000). Kept per kind: a family helper of
  another group is no shared owner; recorded for the group report.
- One update for guard and cavemen: no shared shape.
- 0x92 as 4c g6's `DROP_LIGHT` (P1-03's row): that is the eggs' flag
  bit; the message is the catalogue's `Message::IGNITED_BY` (round-2 decision D3).

## 11. Open questions

- **Q-5c3-2** (names, N2): the three caveman kinds are named by their
  actor ids (`caveman_3a6`, `_42b`, `_42c`) until the author picks
  names; the mapping does not say which Oogle Boogle each is.
  **Answered (2026-12-12, P2-22):** the provisional kind, flag and item
  names of the group are kept; the author renames any of them at will.
- **Q-5c3-3** (mapping): `chnicecavemen_entrypoint_3` (the fire pit's
  getter) is mapped to `oogle_boogles`; planned in `fire_pit` (K2: the
  getter goes with its kind). (a) move it (recommended); (b) keep it.
  **Answered (2026-12-12, P2-34):** (a): the getter moves to `fire_pit`
  (mapping row move, P4-05: part A's work item).
- **Q-5c3-8** (L1): the hitter marker's halfword +0x18 bit 0 (C22) has
  no view; placeholder `Marker::asks_drop_light()` (owner 4a g2).
  **Answered (2026-12-12, P1-17):** neutral accessors named by position
  in 4a's flag table for the marker's +0x18 bit 0, behaviour bit 29 and
  +0x77 bits 3..0; `asks_drop_light()` and the other kinds' names are
  private views over them (§0.3).
- **Q-PC3-1** (plan check 5c-3, against P1-17): C22 tests the hitter
  marker's halfword +0x18 bit 0, which P1-17 made a neutral accessor
  with the private view `asks_drop_light()` (read as "the burning bit").
  Main names the bit `Marker::has_actor()`, and flamer's `set_on_fire`
  makes the same test before `IGNITED_BY`. Recommended: main's name, no
  private view.
  **Answered (provisional, D-W5-96, 2026-12-22):** `Marker::has_actor`
  as applied (C22, §0.3); it replaces P1-17's accessor for this bit (for
  the author, with D-W5-87's P1-17 note).

## 12. Checks

- [x] 38 functions, 38 entries
- [x] random draws named (C11, C14, C31)
- [x] no values of initialised data quoted
- [x] declarations in the scratch crate (`src/npc/oogle_boogles.rs`); `cargo check` passes

## Group report (5c-3, 2026-11-21)

**Status: done.** 192 functions in 11 TUs planned in seven units; no
function deferred, split or dropped.

### Per unit

| Unit | Plan | Planned | Merged | Split / deferred / dropped | O6 / O7 exceptions | Compiled |
|---|---|---|---|---|---|---|
| 1 Oogle Boogles | `wave5/plans/5c-3/oogle_boogles.md` | 38 (34 ported) | 4 (F-S1, S2, S3, S5) | 0 / 0 / 0 | none | yes |
| 2 Unga Bungas | `wave5/plans/5c-3/unga_bungas.md` | 18 | 0 | 0 / 0 / 0 | O6 C4 (two out-words → a pair) | yes |
| 3 Bottles' family | `wave5/plans/5c-3/bottles_family.md` | 28 (25 ported) | 3 (F-S1, S3, S5) | 0 / 0 / 0 | none | yes |
| 4 Skivvies | `wave5/plans/5c-3/skivvy.md` | 39 | 0 | 0 / 0 / 0 | none | yes |
| 5 Tiptup | `wave5/plans/5c-3/tiptup.md` | 25 (20 ported) | 5 (F-S1..S5) | 0 / 0 / 0 | none | yes |
| 6 Bovina | `wave5/plans/5c-3/bovina.md` | 19 (16 ported) | 3 (F-S1, S2, S3) | 0 / 0 / 0 | none | yes |
| 7 piglets, UFO aliens | `wave5/plans/5c-3/piglets_and_ufo_aliens.md` | 25 | 0 | 0 / 0 / 0 | none | yes |

"Compiled": the unit's declarations are in `workers/p5/g5c3/src/npc/`
with `todo!()` bodies and `cargo check` passes for the whole crate.

Open questions per unit (one line each; §0.7 has the index):

- Unit 1: Q-5c3-2 the three caveman kinds' names; Q-5c3-3 the fire
  pit's getter belongs to `fire_pit`; Q-5c3-8 the hitter marker's
  +0x18 bit 0 view. (All answered 2026-12-12: §0.7.)
- Unit 2: Q-5c3-4 the owner of the `i16` at the 4d block +0x436;
  Q-5c3-8 behaviour bit 29.
- Unit 3: Q-5c3-9 Bottles' family keeps its own F-S2; Q-5c3-2 kind and
  flag names.
- Unit 4: Q-5c3-7 0x21 / 0x2C per receiver; Q-5c3-10 the float pair
  and `_suexpression_entrypoint_18` names.
- Unit 5: Q-5c3-1 F-S4's `after` phase; Q-5c3-5 one name for
  interrupt 0x53.
- Unit 6: Q-5c3-7 0x11 per receiver.
- Unit 7: Q-5c3-6 `controller_marker` ownership and the power view;
  Q-5c3-7 0x0C; Q-5c3-8 the +0x77 bits 3..0 view; Q-5c3-2 names.

What could not be checked (per unit):

- All units: no build beyond `cargo check`, no test, no runner (the
  brief's bounds); the [D] notes are from the C, the assembly was read
  only where a row says so (unit 1 C31).
- Unit 2: the 4d block field (Q-5c3-4) has no owner to check against.
- Unit 3: the family's F-S2 against 5c-5's final signature (Q-5c3-9).
- Unit 5: 5c-5's F-S4 signature with the `after` parameter (Q-5c3-1).
- Unit 7: the order of the two random draws in `piglets` C6 (two calls
  in one argument list; to be read in the oracle build's assembly);
  5d-3's controller and pool plans are not written, so N1 is this
  plan's proposal and the power view a stand-in (`UfoPowerView`).

### For the group

- **Shared types and names:** 5c-5's `dialog_shot` (F-S1..F-S5,
  `ShotPhase`, `ShotParams`, `PodOwner`) with 5c-2's speaker extension,
  used by four units (§0.5); `standin_5c3.rs`'s `ActorPalette` (4a g1
  T10 shape), `TrackedActor`, `SectionId`, `RouteState`; the shared
  variables of `poolkids.c` and `ufoint.c` (unit 7 N1: pool flags
  0x166..0x168, 0x1CE, cutscenes 0x2A, 0x29; controller kind 0x1C5, flag
  0x9F0, `controller_marker`, the controller's power view).
- **Questions against the interface plan (5-0) and round-1/other
  plans:** Q-5c3-1 and Q-5c3-9 (5c-5's helpers), Q-5c3-5 (5c-2's
  interrupt name), Q-5c3-6 (5a-4's Q-5a4-15 and 5d-3), Q-5c3-7 (message
  ids per receiver, 5-0 / 5c-1 / 5a-2), Q-5c3-8 (4a views), Q-5c3-4
  (4d). None changes a 5-0 type.
- **N-12 across groups** not widened: the guard's expression helpers
  stay per kind although 5c-2's `boggy_kids::common` has a near copy
  (`oogle_boogles.md` §10).
- **The cut:** §0.1 (seven units, 192 functions, about 4,900 lines of
  C; modules as the mapping's targets, inner kinds as inline modules).
- **Plan paths:** `B/claude-workspace/wave5/plans/5c-3/` —
  `oogle_boogles.md` (with §0 and this report), `unga_bungas.md`,
  `bottles_family.md`, `skivvy.md`, `tiptup.md`, `bovina.md`,
  `piglets_and_ufo_aliens.md`; declarations in `B/workers/p5/g5c3/src/`.
- **§3 documents read in full:** stage F's decision record
  (`STAGE_F_RECORD.md`); 5-0's `INTERFACE.md` (with its answers); the C
  of all eleven TUs; the named sections of `ARCHITECTURE.md` (the
  family pattern, the decision log), `PORTING_GUIDE.md` §3, §6..§8,
  `VERIFICATION.md` §3, §4, `REVIEW_CRITERIA.md` §4, §5, and the cited
  `RULES.md` sections (§0, §1, §4, §5); the mapping entries of every TU
  part (via the brief's tools); 5c-5's `jolly_roger.md`, 5c-2's
  `alien_family.md` and `boggy_kids.md`; `QUESTIONS_W4_W5.md` (no item
  touches this group). The wave-4 interface and group plans and
  `mapping/types.toml` were searched for every callee and concept
  (their rows read), not read whole, as §3 item 8 asks.
- **Scope not done:** none.
