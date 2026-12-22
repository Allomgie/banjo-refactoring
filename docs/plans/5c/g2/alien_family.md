# Plan: `actors::npc::alien_family::{dad, ufo, glow, beam}` (from `ch/aliendad.c`, `ch/alienbeam.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-2 (2026-12-22):** checked against main (`PC_5c-2.md`, `claude-workspace/wave5/coord/plancheck/`). §2 and §5 name every original in full (rest_fns.py: 39 of 39). Every call's main item, bound and reach is in §2.1 (new); where a row's name differs, §2.1 wins. Renamed in the rows to main's names: `reset_activity_radius`, `keep_out_of_sphere`, `create_from_script`, `set_part_selector`, `parameter_passed`, `start_dialog` (was `say`), `timer_within` (was `animation_in`), `start_rumble` (services name of 4d's exploder), `set_draw_distance_of`, `ModelDraw::draw`, the flag views of §0.3 (main's `drawn_this_frame`, `talk_latched`, `kind_value` u32, `sounds_are_positional`, `shadow_mode`, `blink_state`/`blink_step`, `overlay_resident`), messages `DIALOG_AIM_YOURSELF`, `DIALOG_FRAME_SHOT`, `DONE_WITH_EGG`, `PASSENGER_ID`. Hooks and services follow rules 19/19a and D-W5-52 (the erratum above); game flags take gameflags.h's names where it has one (T8, 5-0 §4.3; list in `PC_5c-2.md` §4). `dialog_shot` is 5c-5's `actors::npc::jolly_roger::dialog_shot` (D-W5-80) with its §8 API (`PC_5c-5.md`): `DialogShotServices`, `ShotPhase`, F-S3 with `speaker`. The family's shared constants and data live in `dad` and the actor ids in `actor_ids` (§0.4, §6). §0.6: D2, D3, D7..D10, D12 are on main; D14, D15 are new (not on main). The mapping still has `_1` in `ufo` and `_2` in `glow`: this unit makes the swap (Q-5c2-2, P2-34/P4-05) in its own mapping fragment (D-W5-90, provisional).

> **Progress note (group planner 5c-2, updated 2026-11-21).**
> - Cut into 7 units (§0.1). **All seven written**: `alien_family`
>   (this), `alien_kids`, `boggy_and_mrs_boggy`, `boggy_kids`, `groggy`,
>   `styracosaurus_family`, `styracosaurus_children`. The scratch crate
>   (`workers/p5/g5c2`) passes `cargo check`. The group report is the
>   last section of this file. Nothing is next.
> - TUs read in full: all 17 of the group, plus `ch/jollyroger.c`'s
>   dialog-shot helpers (the comparison of §0.5).
> - §3 documents read: the three briefs, 5-0's interface plan (§3, §5, §6,
>   §8, §10), 5c-5's plans (`jolly_roger.md` §0 and its report), 5a-2's
>   `mumbo_pad.md` (life force, magic effect), 4a's INTERFACE (flag
>   table, groups 1 to 3's entry points), 4a g1 `presentation.md`,
>   `expression.md`, 4a g3 `talk_control.md`, 4c g6 `taxi_pack.md`, 4d L1
>   `pod.md`, L2 `director.md`, L3 `camera.md`, L5 `mumbo_magic.md`, L8
>   `loader.md` (rows used), 5b-1 `walker.md` (flag views).
> - **Answers applied (2026-12-12):** all 12 ids of the group (Q-5c2-1 to
>   Q-5c2-12; `QUESTIONS_W5.md` P1-01, P1-04, P1-10, P1-13, P1-17, P2-05,
>   P2-07, P2-08, P2-21, P2-28, P2-34), with P1-02, P1-03, P1-18, P1-24,
>   P2-01, P2-25 and P4-02 where they touch the group's rows; each id has
>   its `Answered` line in the unit's §11, the body says the decision; the
>   scratch crate follows. Open: none of the group's; the wave-4 sides
>   (4a's flag table and `kind_id`, 4c's `offers_item`, 4a g1's
>   `face_point_damped`, the mapping's swap) are the owners' changes
>   (`APPLY_C.md` §4).

## 0. The group (5c-2, families I)

203 functions in 17 TUs, about 6,996 lines: the alien family of HFP, the
Boggy family of GI and WW, the Styracosaurus family of TDL and the lost
baby dinosaur. Every TU is read in full. This section holds what all
units share; each unit's plan refers to it.

### 0.1 The cut

| Unit (plan) | Modules (mapping targets) | TUs | Functions | Lines (C) |
|---|---|---|---|---|
| `alien_family.md` (this) | `alien_family::dad` (23), `::ufo` (8), `::glow` (3), `::beam` (5) | `aliendad.c`, `alienbeam.c` | 39 | 1,355 |
| `alien_kids.md` | `alien_family::kids` (32) | `alienkids.c` | 32 | 996 |
| `boggy_and_mrs_boggy.md` | `boggy` (7), `boggy::prop` (2), `mrs_boggy` (16), `mrs_boggy::home` (6) | `boggy.c`, `mrsboggy.c`, `mrsboggyhome.c` | 31 | 777 |
| `boggy_kids.md` | `boggy_kids::boy` (12), `::girl` (12), `::common` (1), `::at_home` (10) | `boggy/boy.c`, `girl.c`, `kids.c`, `kidshome.c` | 35 | 1,176 |
| `groggy.md` | `boggy_kids::groggy` (20) | `boggy/fatboy.c` | 20 | 543 |
| `styracosaurus_family.md` | `styracosaurus_family::fx` (2), `::missing_kid` (6), `::mother` (10) | `dino/familyfx.c`, `familymissing.c`, `familymother.c` | 18 | 1,066 |
| `styracosaurus_children.md` | `styracosaurus_family::sick_child` (13), `::small_child` (6), `dino_family::baby` (9) | `dino/familysick.c`, `familysmall.c`, `babydino.c` | 28 | 1,083 |

Sum: 203 functions (the mapping's counts per TU). The cut follows the
families: the aliens (the dad, his UFO, the glow, the beam; the three
kids and their ice block are a unit of their own for size), the Boggys
(the parents, the three GI kids with their WW copies, Groggy alone for
the taxi pack), the Styracosaurs (the mother with the shared effects of
`familyfx.c` and the missing child; the sick and the small child with
the baby dinosaur, which calls the same effects).

All modules are `bt_game_content::actors::npc::<module>` (the mapping's
`bt_game::…` paths, D-14). 5-0 §6 names one family here, N-12 (Boggy's
kids: "copies that differ over `boggy_kids::common`", §0.5.2); the rest
are NPCs with a dialog and a reward (not a family, 5-0 §6).

### 0.2 Conventions

As 5c-5's `jolly_roger.md` §0.2 (kinds K2, hooks K3/K5, the state number
as `AnimationIndex` constants named by meaning, local blocks as
`KindState` structs, ROM tables as `<Module>Data` in `Content::npc`,
initialised data the code writes as `Content::npc` state with the ROM's
initial value, T26 for integers in floats, literals as named constants).
In addition for this group:

- **K&R float arguments**: several calls pass a float's bits through an
  integer register to an unprototyped entry point (`func_80105A9C`,
  `func_80105998`, `_gcdialogcamera_entrypoint_3` with
  the scale's bits read as an integer, `_suexpression_entrypoint_12` with float bit
  patterns). The o32 ABI delivers them as the float (the first argument
  is not a float): ported as the float, marked [D] in the rows.
- **Calls without their argument** (`_subaddiefade_entrypoint_3()`,
  `func_80105834` without the actor): the register still holds the
  actor (checked by the rows' context); ported with the actor, [D].
- **Re-read actors after a spawn** (`func_80108528(…, &actor)`,
  `_chlifeforcespell_entrypoint_1(&actor, …)`): the original re-reads
  its actor pointer after the array may have moved; with `ActorIndex`
  the index stays valid (4a INTERFACE `spawn_at_actor`): no alias (O8).

### 0.3 Flag views and fields the group touches (R-bit, L1)

| Where | Bits | View | Owner | Units |
|---|---|---|---|---|
| lifecycle +0x64 | 16 | `visible()` / `set_visible(bool)` | 4a g3 | dad, UFO, alien kids, boy, girl, groggy |
| | 19 | `kind_latch_2()` / `set_kind_latch_2(bool)` (P1-17; 5c-5 D1) | 4a's flag table | small child ("shrink sound played"), baby dino ("shot taken") |
| | 20 | `kind_latch()` / `set_kind_latch(bool)` (P3-19) | 5-0 | dad ("intro running"), small child ("grow sound played"), baby dino ("talked"), groggy ("delivered") |
| ids +0x6C | 8..0 | `kind_value()` / `set_kind_value(u32)` (main's `ActorIds` view) (5c-5 D2) | 5-0 | alien kid 2 (the throw count) |
| | 20..9 | `actor_id()` | F | alien kids, UFO (the argument of `ARRIVED`) |
| territory +0x70 | 15..10 | the state number | 5-0 | every kind |
| | 31..25 | `territory_group()` | 4a g3 | groggy's pick hook (Boggy's group) |
| | 0 | `sounds_are_positional()` (main's `TerritoryFlags` view) | 4a g1 | dad (the loop sounds' `positional`) |
| behaviour +0x74 | 30 | `talk_latched()` / `set_talk_latched(bool)` (main's `BehaviourFlags` view, D-W5-87) (5c-5 D3) | 5-0 | girl, groggy, sick, small |
| | 15..7 | `placement_value()` (the variant) | 4a g2 | Boggy's prop, boggy kids common, boy, girl |
| | 5 | `marker_fixed` | F | alien kids |
| | 3..0 | `BehaviourFlags::set_draw_mode` (`func_8010A85C`, main's view) | 4a g3 | alien kids, small child (cleared) |
| presentation +0x78 | 15..14 | the shadow's mode: main's `PresentationFlags::shadow_mode()` / `set_shadow_mode(u32)` (D3 landed) (P1-17, Q-5c2-4) | 4a's flag table | beam, the kids' ice block |
| | 13..12, 11..9 | main's `PresentationFlags::blink_state()` / `blink_step()` with setters (D2 landed); the dad's private view `eye_frame` over `blink_step` (D-W5-87) (P1-17, Q-5c2-4) | 4a's flag table | dad |
| | 5 | main's `PresentationFlags::overlay_resident()`; the kinds' private view over it (D-W5-56) (P1-18, Q-5c2-4) | 4a / stage F | groggy, sick |
| activity +0x7C | 12 | `drawn_this_frame()` | F | dad, alien kids |
| components +0x94 | 16 | `set_shadow_at_spawn(bool)` | 4a g2 | alien kids |
| actor +0x3C | – | `partner` (Q-5-5) | 5-0 | dad (beam), glow (dad), kids (beam), groggy (Mrs Boggy), sick (wagon) |
| actor +0x58 | – | `timer` (T25) | 5-0 | dad, UFO, glow, beam, kids, boy, girl |
| actor +0x54 | – | `target_yaw` as a word (T26) | 5-0 | sick (the light) |

### 0.4 Messages the group reads or sends (P2-18)

By P1-01's rule (Q-5c2-3): a number with one meaning from one sender
keeps stage F's global `Message` name; a number with more than one
meaning is a **module constant** of the module that defines the meaning
(the sending module if it is in wave 5, else the receiver's). The
group's own messages are sent between kinds of one family, so the
family declares them: `alien_family::dad::messages`,
`boggy_kids::common::messages`, `styracosaurus_family::fx::messages`
(**Plan check 5c-2 (placement rule 2026-12-19, D-W5-88; T7):** a family's `mod.rs` holds no code, so the shared constants live below the family's first mapped module: the dad, the kids' `common`, the Styracosaurs' `fx`; the actor ids another kind uses go to `bt_game_content::actor_ids`, one constant per kind, the first user adds it); 0x7D is the sender's constant (its row, D-W5-89).

| Id | Name | Owner | Notes |
|---|---|---|---|
| 0x0A | `alien_family::dad::messages::FREED` (module constant) | this group | the ice block to its kid when blown up (0x0A has no global name, P1-03) |
| 0x0B | `SHOT_END` | 5a-1 | dad, kids, mother, missing, sick, small |
| 0x0E | `POD_NODE_REACHED` (global, P1-03; the pod is the sender) | 5b-2 | dad (replies 3) |
| 0x18 | `DONE_WITH_EGG` (D-W5-26) | 5a-5 | alien kid 3 (Kazooie's egg hatch target) |
| 0x1F | `PRE_DRAW` | 4a g1 | Boggy, mother, missing, small, baby |
| 0x23 | `boggy_kids::common::messages::KID_HOME` (module constant) | this group | boy, girl to Mrs Boggy |
| 0x29, 0x2A | `RESOURCES_ACQUIRED`, `RESOURCES_RELEASED` | 4a | every kind with an expression |
| 0x2C | `alien_family::dad::messages::UFO_LEFT` (module constant; the global name of 0x2C is T3's `OWNER_GONE`, P1-03) | this group | the UFO to the dad |
| 0x2D | `ITEM_RECEIVED` | 4a g3 (`ItemExchange::complete` sends it) | boy, girl, groggy |
| 0x2E, 0x2F | `DIALOG_ENDED`, `DIALOG_STEP` | 4a g3 | the halves as 5c-5 §0.4 |
| 0x30 | `DIALOG_CHOICE` | 4a g3 | boy, girl, groggy, Mrs Boggy (a number answered) |
| 0x31 | `alien_family::dad::messages::ARRIVED`, `boggy_kids::common::messages::ARRIVED` (module constants; argument: the sender's actor id) | this group | UFO and kids to the dad; groggy to Mrs Boggy (0x31 has no dialog sender, P1-03) |
| 0x33 | `Message::CHILD_HELPED` (catalogue, added by the first Styracosaur family unit; Q-PC2-2 (D-W5-89, provisional); argument: which child) | this group and the heal spell | missing, sick, small to the mother; main's heal spell to the wagon (0x52D; its private `DINOSAUR_MESSAGE` switches to the catalogue entry) |
| 0x37 | `styracosaurus_family::fx::messages::MOTHER_CALLS` | this group | the mother to the sick child |
| 0x3D | `AFTER_LOOP` | 4a g2 | dad, kids, Boggy (`defer_message`) |
| 0x3E, 0x40 | `TOUCHED`, `SHOT` | 4a g3 | groggy; the ice block |
| 0x44 | `PASSENGER_ID` (main's catalogue; 5a `battery` reads it) | 4c g6 (`spawn_passenger` sends it) | groggy, sick |
| 0x49 | `MAP_LOADED` (4a g2 N47, P1-02) | 4a g2 | missing, baby |
| 0x4A | `alien_family::dad::messages::RESCUE_START` | this group | the dad to kid 1, the kids to the next kid |
| 0x4B, 0x4C | `MUMBO_SPELL`, `SPELL_DONE` | 5a-2 | dad, kids, small |
| 0x4E | `alien_family::dad::messages::BEAM_UP` | this group | the dad to each kid |
| 0x4F | `DISMISS` (4d L9) | 4d L9 | the dad and the kids to their beams (a fade starts); groggy to Mrs Boggy (her shot ends) (P1-03) |
| 0x52 | `DIALOG_AIM_YOURSELF` | 5a-5 | every talking kind |
| 0x57 | `DIALOG_FRAME_SHOT` (global, P1-03) | 5c-5 | dad, Mrs Boggy |
| 0x7D | `collectibles::pickups::LANDING_END` (the sender's constant, made public by Boggy's unit; Q-PC2-1 (D-W5-89, provisional)) | 5a-5 (`collectibles::pickups` sends it to Boggy) | Boggy (starts his eating state); `LANDING_END_ACTOR` becomes `actor_ids::BOGGY` |
| 0x90 | `EXPLODED` | 4d L5 | the ice block |
| 0x95 | `ACTIVATED` | 4a | most kinds |
| 0xB8 | `RESOLVE_DIALOG` (4a g3 C11, P1-03; argument: variant high, the negated dialog low) | 4a g3 (`kit::talk` sends it, `su/baddie/dialog.c`) | dad, girl, groggy, Mrs Boggy, baby |

**Plan check 5c-2 (2026-12-22):** every global name above checked one by one against main's catalogue (`actors::framework::messages`): 0x0B, 0x0E, 0x18, 0x1F, 0x29, 0x2A, 0x2D..0x30, 0x3D, 0x3E, 0x40, 0x44, 0x49, 0x4B, 0x4C, 0x4F, 0x52, 0x57, 0x90, 0x95, 0xB8 are there with these names (0x18 `DONE_WITH_EGG` by D-W5-26, 0x44 `PASSENGER_ID`, 0x52 `DIALOG_AIM_YOURSELF`, 0x57 `DIALOG_FRAME_SHOT`); 0x0A, 0x23, 0x31, 0x37, 0x4A and 0x4E have no catalogue entry and stay module constants; 0x33 becomes a catalogue entry and 0x7D is `pickups`' public constant (D-W5-89) (0x2C's global `OWNER_GONE` is in the catalogue; the UFO's meaning stays a module constant). Where the module constants live: the paragraph above (the placement rule).

### 0.5 Shared helpers

#### 0.5.1 5c-5's `dialog_shot` (Q-5c5-1) in this group

Two TUs of this group carry the same hand-copied helpers as 5c-5's
traders (compared statement by statement with `ch/jollyroger.c`):

| Helper | dad | Mrs Boggy |
|---|---|---|
| F-S1 end the shot | `80801C60` | `80800790` (the leave call without its unread second argument [D]) |
| F-S2 focus the dialog camera | `80801C9C` (owner 0xD; the scale passed as its bits [D]) | `808007CC` (owner 0x12) |
| F-S3 start a node shot | `80801D40` **with a speaker** | `80800878` **with a speaker** |
| F-S4 start a fixed shot | – | `80800910` |
| F-S5 answer `DIALOG_FRAME_SHOT` | `80801254` | `80800738` |

The dad keeps the phase in his local block's word 1 (+0x1C), Mrs Boggy
in word 4 (+0x28); phases 0..3 as `ShotPhase`; the high half of the
`DIALOG_FRAME_SHOT` argument is shifted unsigned in both (as jolly). Both
copies of F-S3 take a fourth argument, the **speaker** of the node shot
(a marker; none: the kind's own), where 5c-5's F-S3 passes the own
marker always. Decided (P1-04, **Q-5c2-1** (a)): 5c-5's F-S3 gains
`speaker: Option<MarkerId>` (5c-5's callers pass `None`), so both
copies merge (`5c-5/jolly_roger.md` §0.5). The mother's pod
helpers (`familymother.c`) are not this shape (other phase numbers,
`dialogcamera_6`): her own private helpers (`styracosaurus_family.md`).

#### 0.5.2 `boggy_kids::common` (N-12)

See `boggy_kids.md` §0: the functions boy, girl and groggy share exactly
(the expression's acquire and release, the inventory test) are one
function each in `boggy_kids::common` with all aliases on thin wrappers
(5c-5's form); the footsteps of groggy and the kids at home are one
function over the sound table (R-param, a ROM row each).

#### 0.5.3 `styracosaurus_family::fx`

`chdinofamilyfx_entrypoint_0` is called by the mother, the missing
child, the sick and the small child and the baby dinosaur: a public
function of its own module (`styracosaurus_family.md`), no wrapper.

### 0.6 Demand of the group (R-up)

| Item | Original | Owner | Planned as | Units |
|---|---|---|---|---|
| D1 | `dialog_shot` F-S3's speaker | 5c-5 | `start_node_shot(…, speaker: Option<MarkerId>)` (P1-04, decided); in 5c-5's API (`PC_5c-5.md` §8, F-S3), lands with 5c-5's jolly unit | dad, Mrs Boggy |
| D2 | presentation 13..12, 11..9 (dad's blink) | 4a's flag table (P1-17) | on main: `PresentationFlags::blink_state()` (13..12), `blink_step()` (11..9) with setters; the dad's private view `eye_frame()` over `blink_step` (D-W5-87) | dad |
| D3 | presentation 15..14 setter | 4a's flag table (P1-17) | on main: `PresentationFlags::shadow_mode()` / `set_shadow_mode(u32)` (one field with 5a-2's shadow mode; `render_mode` is a second view of it) | beam, ice block |
| D4 | `_subaddieskeleton_entrypoint_2` writes into the actor's position | 4a g1 F64 `drawn_point` | as planned (the result copied into the position; the C writes through the pointer even when it returns false: checked, §9) | glow |
| D5 | the sumumbofx entry points 21, 26, 27 as methods of the effect the small child holds | 4d L5 F9, F22 | `MagicEffect::{time_left, progress, is_finished}` | small |
| D6 | `CollectiblesWorld` (`D0A9C`, `D0B68`, `D0C78`, `D1000`, `D10D4`, `D1824`) | 5a-5 | as 5a-5 names them: `is_spawned` (`D0A9C`), `collected_state` (`D0B68`) (P1-24), `collect_jiggy`, `spawn_collectible`, `spawn_collectible_now`; `D1824` is `CollectiblesWorld::add_to_counter(counter, 0)` (D-W5-23) (P2-01) | dad, Boggy, Mrs Boggy, mother |
| D7 | `ProgressWorld::count_progress_flags` (`func_800DA980`), `progress_counter` (`DA564`), `set_progress_counter` (`DA7A8`) | 4b | on main: `ProgressWorld::count_progress_flags(first, count)`, `progress_counter(first, bits)`, `set_progress_counter(first, value, bits)` (over `GameFlags::count_set`, `counter`, `set_counter`) | Mrs Boggy, boy, girl, groggy |
| D8 | `_chbounce_entrypoint_9` (the bounce's velocity of a spawned collectible) | 4d (bounce) | on main: `physics::bounce::bounce_velocity_mut` | Boggy |
| D9 | `func_800F640C` (the count of an item the player holds) | 4c | on main: `abilities::item_count(world, PlayerSlot, item)`, services `PlayerWorld::item_count(player, item) -> i32` | Boggy, girl, groggy |
| D10 | `func_800C8FB0` (a lighting colour call) | `bt_render` lighting (4a g1 wraps it) | on main: `LightList::set_color(id, &[u32; 3])` (the second alias on it) | sick (wagon) |
| D11 | `PassengerHandlers` for two kinds (`entrypoint_0` tables) | 4c g6 | `groggy::passenger_handlers`, `sick_child::passenger_handlers` (5a `battery`'s form; `PassengerRef` is the actor id) | groggy, sick |
| D12 | the kind id of a marker (its word +0x24, bits 31..22) | 4a's flag table (P1-17) | the marker's `MarkerPacked::kind()` (on main) (Q-5c2-8; 5d-2 D9 asks for the same) | boggy kids common |
| D13 | Mrs Boggy's path for Groggy | this group | `pub fn mrs_boggy::home_path` (P2-21, Q-5c2-9) | groggy |
| D14 | `impl KindState for Motion` (the 0x20 local block `move_actor` and the taxi drop take) | first lander (D-W5-60, D-W5-78) | not on main: the first unit of this group or of 5c-5 that ports a `Motion` kind adds it (`PC_5c-2.md` §5) | alien kids, boy, girl, groggy, sick |
| D15 | `face_point_damped` returning the distance (Q-5c2-7, answered) | 4a g1 (part A's work item) | not on main (`rotation::Actor::face_point_damped` returns nothing): the first lander adds the return (`PC_5c-2.md` §5) | boy, girl, groggy |

### 0.7 The group's questions

Q-5c2-1 to Q-5c2-4 are in §11 of this plan; the units continue the
numbers in their plans (Q-5c2-5 `alien_kids`, 6 and 7 `boggy_and_mrs_boggy`,
8 `boggy_kids`, 9 `groggy`, 10 `styracosaurus_family`, 11 and 12
`styracosaurus_children`). The group report (end of this file) lists all.

## 1. Summary

Hailfire Peaks' alien family, the part of `aliendad.c` and
`alienbeam.c`: the **dad** (actor id 0x45A), who arrives in his UFO,
falls into the snow, is thawed by Mumbo's life-force spell, sends his
three kids up and leaves with them, giving the jiggy; the **UFO**
(0x45B), which lands on a path, spins and takes off; the **glow**
(0x467), a pulsing light on the dad's bone 4; the **beam** (0x466), a
light column that rises and fades. 39 functions. The kids are
`alien_kids.md`.

## 2. Contract (ids C)

The dad's local block: word 0 a sound timer, word 1 the shot phase
(`ShotPhase`), word 3 the fall or climb speed, words 4..6 a copy of the
position (written, read by none). His data block 0 is `AlienDadState`
(T2), block 1 the expression. The UFO's data block 0 is `UfoSpin` (T4),
its local block two points and a speed; the beam's local block two
points. No row has a stop point, a wrap or a random draw unless it says
so.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chaliendad_entrypoint_0`, `chaliendad_entrypoint_1`, `chaliendad_entrypoint_2`, `chalienbeam_entrypoint_0` | – | – | the descriptors: `_0` the dad, **`_1` the glow (0x467)**, **`_2` the UFO (0x45B)** (Q-5c2-2), the beam | – | the registry's rows | – |
| C2 | `func_80800024_chaliendad` (dad's first update) | block point, yaw, local 4..6 | block point := `float_to_short(position)`; local 4..6 := position; block yaw := rotation y **as `i16`**; C11(0); C14 = 3 → `mark_for_deletion` | the yaw's conversion to `i16` | – | – | – |
| C3 | `func_808000AC_chaliendad` (dad's update, 270 lines) | state, block, local, `visible` of the UFO | expression present: animation ≠ 0x367 → `set_look_pause(1)`; `update_expression(None)`. By state: **2** local 4..6 := position; `play_one_shot_at` five ROM sounds at five times (two with `start_rumble(0, …)`); `timer_within(0.25, 0.9)` → loop B's enable; block loop B := `update_source`; stopped → position := block point (`short_to_float`) + 6500 up, yaw := block yaw, state 3, `start_dialog` 0x1288, C13(7, 0x31, own), speed 800, the UFO (`first_of_id(0x45B)`) `play_animation(4)`, `set_visible(true)`. **3, 4** one-shot at 0.4; speed += 600 or 400 × delta; y −= delta × speed. **5** one-shot at 0.155 → second one-shot, `rumble`, dust 100 ahead along yaw (`create_from_script`, ROM script), `start_dialog` 0x1289; `has_passed(0.9)` → C11(1); stopped → state 6, `reset_activity_radius(actor, false)`. **7** timer → 8. **8** `has_passed(0.1)` → C11(3); stopped → flag 0x376, C12(3, 1), `start_dialog` 0x1287, state 10. **11** `has_passed(0.2)` → `defer_message(3)`; stopped and timer → C17, `send_to_marker(kid 0, RESCUE_START)`, state 9. **9** C18. **12** per kid i: `step_timer(block timer i)` → `send_to_marker(kid i, BEAM_UP)`, beamed i, any beamed; count beamed; 3 → C13(0x41, 0x30, own), state 13, `defer_message(2)`, timer 2. **13** stopped and timer → one-shot, state 14, timer 4, speed 50, sound timer 0.5. **14** timer; speed += 100 × delta; y += speed × delta; sound timer → one-shot; timer done → the UFO, `send_to_marker(partner, DISMISS)`, partner := none, `spawn_collectible(jiggy 0x45, position)`, C13(0x47, 0x31, the UFO's marker), C27(UFO), `set_visible(false)`, state 15. Then: block loop A := `update_source(any beamed, ROM)`; bones 0x2C and 1: `bone_position` → `keep_out_of_sphere(bone, 0, 125, 2)`; C9; `drawn_this_frame` → `place_shadow_at_bone(3, scale × 2)` | `update_source`'s `positional` is territory bit 0; the block yaw (`i16`) to `f32`; the beamed bytes are `u8` flags | states 2..14 and the others (nothing); the UFO exists in states 2 and 14 (the original reads through its result: panic "alien dad: no UFO") | the one-shots' times are ROM rows | – |
| C4 | `func_808008C8_chaliendad` (dad's on remove) | block loop sources | `stop_source(A)`, `stop_source(B)` stored back; C20 | **[D]** `s32` without `return`: void | – | – | – |
| C5 | `func_80800918_chaliendad` (dad's draw) | position, rotation (state 2) | state 2: camera pose → position := camera + `add_assign_direction(pitch, yaw, −1000)`, yaw := camera yaw, pitch := camera pitch + 15, `set_part_selector(3, 1)`; else `set_part_selector(3, 0)`; parts 1 and 2 := eye frame + 1 (presentation 11..9); a spell: `tint_as` saved, `life_force::tint(spell)` set, `set_standard_draw`, tint restored; else `set_standard_draw` | the draw writes position and rotation in state 2 (the original's order) | spell or none; state 2 or not | – | – |
| C6 | `func_80800A54_chaliendad` (dad's message hook) | block spell, state, timer, partner, local speed | `ACTIVATED` → C7 → 1. `DIALOG_ENDED` → C8 → 1. `DIALOG_STEP` → C9b → 1. `AFTER_LOOP` 0: `life_force::spawn(own, position + 60 up, 150, 3.2, 0x12)` → block spell; 1: `spawn_at_point(UFO, position + 2000 up, 0)` → 1; 2: partner := `spawn_at_point(BEAM, position, 0)`'s marker; 3: `drawn_point(own, 4)` → `spawn_at_point(GLOW, point, 0)`, its partner := own marker; → 1. `MUMBO_SPELL` → `defer_message(0)`, C13(0x15, 0x30, own), state 7, timer 6. `SPELL_DONE` → spell := none. `SHOT_END` 7: position from block + 6500 up, state 4, C13(0x2D, 0x31, own), speed 800 → 4; 0x2D: block position, C13(0x27, 0x30, own), state 5 → 4; 0x27: C17, `cutscene_runs(0x4A)` → `end_cutscene`, flag 0x375 → 4; others → 3. `POD_NODE_REACHED` → state 2: C5's camera placement; → 3. `DIALOG_AIM_YOURSELF` → `set_shot_scaled(framing, scale)` → 1. `DIALOG_FRAME_SHOT` → C16 (halves). `ARRIVED` from 0x45B → C13(0x1A, 0x30, own), `start_dialog` 0x12AA, state 10 → 1; else C14 = 3 → `defer_message(1)`, C13(0x45, 0x2030, own) → 1. `RESOURCES_*` → C19, C20. `UFO_LEFT` → C17, delete. `RESOLVE_DIALOG` → 0x12A9 − C14. Others 0 | `DIALOG_FRAME_SHOT`'s high half unsigned; the framing's scale passed as its bits [D]; `AFTER_LOOP` 2 and 3 do not check the spawn (panic "alien dad: spawn failed") | each case; `AFTER_LOOP` 0..3 and others | – | – |
| C7 | `func_80800F28_chaliendad` (activation) | latch, `visible`, kid markers | the UFO; latch := false; not flag 0x375: intro := `cutscene_runs(0x4A)` or (not `in_cutscene` and flag 0xB6 and `map_entrance` not 10 and not 6); the shot's flags 0x30 or (in a cutscene or the cutscene) 0x2830; intro → latch, state 1, UFO `start_animation(2)`, `set_visible(false)`, `start_dialog` 0x12A0, C13(0x2A, flags, UFO's marker). Kid markers := `first_of_id(0x456 + i)`'s marker or none (i 0..2). Not latched: delete the UFO; not 0x375 → delete self, return; not 0x376 → C11(2), state 6 | the entrance compare as `i16` | intro, met, thawed | – | – |
| C8 | `func_80801110_chaliendad` (dialog ended) | state, timer, block timers | 0x1287 → state 11, `start_dialog` 0x12B4 (options 0x144), C13(0x37, 0x30, own), timer 1.5; 0x12AA → C13(0x49, 0x30, own), state 12, block timers := ROM row; else `role_of_dialog(texts)` ≠ none → state 9 | – | – | – | – |
| C9b | `func_80801220_chaliendad` (dialog step) | – | 0x12A0 → `play_one_shot(position, ROM)` | K&R `s32 actor` | – | – | – |
| C9 | `func_808012AC_chaliendad` (blink by mode) | block mode | mode 0 → C10a; 1 → C10b; 3 → C10c; others nothing | – | modes 0..3 | – | – |
| C10a | `func_8080142C_chaliendad` (blink) | presentation 13..12, 11..9 | 0: `next_unit() < 0.03` → 1 (**one draw**); 1: frame 3 → state 3, else frame + 1; 3: frame − 1, 0 → state 0 | the 3-bit frame wraps as the field | – | – | – |
| C10b, C10c | `func_8080152C_chaliendad`, `func_80801868_chaliendad` (eyes opening, closing) | block timers, presentation bits | `step_timer_or_expire` on both timers; progress and phase by `remap_clamped`; by blink state as the C; state 3: frame := **`(s32)` of `remap_clamped`**, field := **`(u32)` of `remap_clamped`** (O9: both conversions); expired → field, state 0, duration; progress 1 → C11(2) / C11(0) | the two conversions (stop points); the 3-bit field keeps the low bits | the blink states 0..3 | – | – |
| C11 | `func_80801324_chaliendad` (set the expression mode) | block mode, durations, presentation bits | mode := the argument; 0: bits 0; 1: bits 0, durations 0.8, progress 6; 2: frame 3, durations 0.4; 3: state 2, frame 3, durations 0.3, progress 5 | – | 0..3, others (mode stored only) | – | – |
| C12 | `func_80801C9C_chaliendad` | phase (word 1) | F-S2 (owner 0xD, the dad's framing, position, rotation) | the scale as its bits [D] | phases 0..3 | – | – |
| C13 | `func_80801D40_chaliendad` | phase | F-S3 with the speaker (none: own) | – | phases 0..3 | – | – |
| C14 | `func_80801DD0_chaliendad` | – | count of flags 0x372..0x374 set | – | – | – | the C's dead `| 0` |
| C15 | `func_80801BD4_chaliendad` (the UFO landed) | `visible`, state | `set_visible(true)`, `reset_activity_radius(actor, true)`, state 2, `start_dialog` 0x12B3, C13(0x22, 0x30, own); the UFO `set_visible(false)` | the repeated masks are no-ops | – | – | – |
| C16 | `func_80801254_chaliendad` | phase | F-S5 (frame: C12 with shot 2, 1) | – | – | – | – |
| C17 | `func_80801C60_chaliendad` | phase | F-S1 | – | – | – | – |
| C18 | `func_80801B9C_chaliendad` | – | `approach_by_form(position, ROM rules, ROM texts)` | K&R; **[D]** `int` without `return` | – | – | the result |
| C19 | `func_80801E28_chaliendad` | block 1 | none yet: `acquire_expression(1, 0x62)`, `set_look_limits(60, 15)`, `set_range(1000)` | the limits as float bits [D]; `s32` without `return` [D] | – | – | – |
| C20 | `func_80801E80_chaliendad` | block 1 | present → `release_expression(1)` | – | – | – | – |
| C21 | `func_80801EB4_chaliendad` (UFO's first update) | spin block, local, timer | spin yaw := yaw; on a path (`path_focus`): target 100, speed 100, `set_path_speed(1200)`, C14 = 3 → delete; else speed 100, target 10, local end := position, local start := position, start y := 1000, `start_animation(5)`, timer 6 | – | path or not | – | – |
| C22 | `func_80801F98_chaliendad` (UFO's alternative update) | state | C25; 3: nothing; 2: `follow_path`, `parameter_passed(0.8)` → state 3, C15 on the dad (`first_of_id(0x45A)`); 4: `follow_path`, `at_path_end` → delete; C26 | 0.8 as its bits [D]; the dad exists (panic) | states 2..4, others | – | – |
| C23 | `func_80802058_chaliendad` (UFO's update) | state, timer, position, speed | C25; 5: timer, `lerp(position, end, start, remap_cosine_eased(timer, 0, 6, 1, 0))`, done → `send_to_actor_id(DAD, ARRIVED, actor id)`, state 6; 7: speed += 300 × delta, y += speed × delta, done → `send_to_actor_id(DAD, UFO_LEFT, 0)`, delete; C26 | – | – | – | – |
| C24 | `func_80802188_chaliendad` (UFO's draw) | spin block | `set_draw_distance_of` (`func_80101970`); rotation (x, spin yaw, z); `set_pre_draw_hook(standard_pre_draw, actor)`; `ModelDraw::draw(position, rotation, scale, func_801018D8, model_of(marker))` | – | – | – | – |
| C25 | `func_80802218_chaliendad` (spin) | spin block | speed := `approach(speed, target, delta × 15)`; yaw += speed × delta | – | – | – | – |
| C26 | `func_80802284_chaliendad` (hum) | – | `model_centre`; `update_loop_sound(centre, state ≠ 1, ROM)` | – | – | – | the result |
| C27 | `func_808022CC_chaliendad` (take off) | state, speed, timer, spin | state 7, speed 100, timer 5, target 100, speed 10 | – | – | – | – |
| C28 | `func_80802330_chaliendad` (glow's first update) | timer | timer := 0.85 | – | – | – | – |
| C29 | `func_80802340_chaliendad` (glow's update) | position, scale, timer, local word 3 | `drawn_point(partner, 4)` into the position; 1: timer, `set_scale(remap_cosine_eased(timer, 0, 0.85, 0.2, 0.08))`, done → state 2, timer 2.5; 2: word 3 += 800 × delta, `set_scale(cos_degrees(word 3) × 0.08 + 0.2)`, timer → state 3, `start_fade_out_and_delete` (falls into 3: nothing) | the point is written only when found (D4) | states 1..3 | – | – |
| C30 | `func_8080000C_chalienbeam` (first update) | local start, end, position, timer, shadow mode | start := position; y += 600; end := position; timer 3; shadow mode 2; `set_alpha_and_stop_fade(0xC0)` | the copy's extra argument [D] | – | – | – |
| C31 | `func_80800088_chalienbeam` (update) | position, timer | 1: done := timer; `lerp(position, end, start, remap_cosine_eased(timer, 0, 3, 1, 0))`; done → state 2 | – | – | – | – |
| C32 | `func_80800110_chalienbeam` (message) | state | `DISMISS` → `start_fade_out_and_delete` [D: called without the actor, the register holds it], state 3 → 1; others 0 | – | – | – | – |
| C33 | `func_8080015C_chalienbeam` (draw) | yaw | yaw := the camera rotation's y; `set_standard_draw` | – | – | – | – |

Exceptions: none to O6/O7. **O9**: C2 (the yaw to `i16`), C10b/C10c (the
two conversions to integers per frame). Random: C10a (`next_unit`).


### 2.1 Main items of the calls (plan check 5c-2, 2026-12-22)

Every callee of the unit's originals outside the group, with main's item (found by its `#[doc(alias)]`), its bound and how a hook reaches it (rule 19/19a: direct where the bound fits in `ActorWorld`, else a services method with the port item's name, or the existing world-trait method's name). Generated from main and the decomp's call lists; a row of §2 that names a call differently means this item.

| Original | Main item | Bound | Reach |
|---|---|---|---|
| `func_800EFE50` | `bt_core::math::geometry::lerp` | no world | direct |
| `func_800F15F8` | `bt_core::math::scalar::approach` | no world | direct |
| `func_800F10B4` | `bt_core::math::scalar::remap_clamped` | no world | direct |
| `func_800F12D4` | `bt_core::math::scalar::remap_cosine_eased` | no world | direct |
| `func_800138D0` | `bt_core::math::trig::cos_degrees` | no world | direct |
| `func_800EF214` | `bt_core::math::vec3::add_assign_direction` | no world | direct |
| `func_800EF1B8` | `bt_core::math::vec3::add_assign_xz_direction` | no world | direct |
| `func_800EE7F8` | `bt_core::math::vec3::copy` | no world | direct |
| `func_800EE940` | `bt_core::math::vec3::float_to_short` | no world | direct |
| `func_800EFA4C` | `bt_core::math::vec3::set` | no world | direct |
| `func_800EE88C` | `bt_core::math::vec3::short_to_float` | no world | direct |
| `func_80100094` | `bt_game_core::actors::framework::array::Actor::local_data` | method of `Actor` | direct: `block`/`block_mut` of the kind's state (5-0 §3.6) |
| `func_80102FDC` | `bt_game_core::actors::framework::body::Actor::set_scale` | method of `Actor` | direct (through `ActorWorld`) |
| `_subaddiefade_entrypoint_1` | `bt_game_core::actors::framework::kit::fade::Actor::set_alpha_and_stop_fade` | method of `Actor` | direct (through `ActorWorld`) |
| `_subaddiefade_entrypoint_3` | `bt_game_core::actors::framework::kit::fade::Actor::start_fade_out_and_delete` | method of `Actor` | direct (through `ActorWorld`) |
| `_subaddiefade_entrypoint_9` | `bt_game_core::actors::framework::kit::fade::Actor::tint_as` | method of `Actor` | direct (through `ActorWorld`) |
| `_subaddiefade_entrypoint_11` | `bt_game_core::actors::framework::kit::fade::set_tint` | `ActorWorld` | direct |
| `_subaddiefind_entrypoint_2` | `bt_game_core::actors::framework::kit::find::first_of_id` | no world | direct (through `ActorWorld`) |
| `_subaddieDll_entrypoint_4` | `bt_game_core::actors::framework::kit::util::reset_activity_radius` | `ActorWorld` | direct; a services method `reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool)` where the case cannot hold the kind's descriptor (D-W5-52, 5a `jinjo`, `bubble_elevator`) |
| `func_800FFAB0` | `bt_game_core::actors::framework::manager::Framework::mark_for_deletion` | method of `Framework` | direct (through `ActorWorld`) |
| `func_80101180` | `bt_game_core::actors::framework::messages::send_to_actor_id` | `ActorWorld` | direct |
| `func_8010114C` | `bt_game_core::actors::framework::messages::send_to_marker` | `ActorWorld` | direct |
| `func_801018D8` | `bt_game_core::actors::framework::model_draw::draw_offset_of` | `&mut Framework` | direct (through `ActorWorld`) |
| `func_80108528` | `bt_game_core::actors::framework::spawn::spawn_at_point` | `ActorWorld` | direct |
| `func_800DC0C0` | `bt_core::math::rng::Rng::next_unit` | method of `Rng` | services: `next_unit` (the port item's name) |
| `func_800D8FF8` | `bt_core::time::FrameTime::delta` | method of `FrameTime` | services: `DialogCameraWorld::frame_delta(&mut self) -> f32`; `EngineWorld::frame_time(&self) -> &FrameTime` |
| `func_800D90A4` | `bt_core::time::FrameTime::step_timer_or_expire` | method of `FrameTime` | services: `step_timer_or_expire` (the port item's name) |
| `func_800D9078` | `bt_core::time::FrameTime::step_timer` | method of `FrameTime` | services: `step_timer` (the port item's name) |
| `_chlifeforcespell_entrypoint_1` | `bt_game_content::interactables::mumbo_pad::spells::life_force::spawn` | `SpellWorld` | services: `spawn` (the port item's name) |
| `_chlifeforcespell_entrypoint_2` | `bt_game_content::interactables::mumbo_pad::spells::life_force::tint` | `SpellWorld` | services: `tint` (the port item's name) |
| `func_801022E4` | `bt_game_core::actors::framework::animation::playback::animation_id` | `AnimationWorld` | services: `animation_id` (the port item's name) |
| `func_80101E14` | `bt_game_core::actors::framework::animation::playback::has_passed` | `AnimationWorld` | services: `has_passed` (the port item's name) |
| `func_80101DDC` | `bt_game_core::actors::framework::animation::playback::is_stopped` | `AnimationWorld` | services: `is_stopped` (the port item's name) |
| `func_80102424` | `bt_game_core::actors::framework::animation::playback::play_animation` | `AnimationWorld + EngineWorld` | services: `play_animation` (the port item's name) |
| `func_80101FDC` | `bt_game_core::actors::framework::animation::playback::start_animation` | `AnimationWorld + EngineWorld` | services: `start_animation` (the port item's name) |
| `func_80102320` | `bt_game_core::actors::framework::animation::playback::timer_within` | `AnimationWorld` | services: `timer_within` (the port item's name) |
| `_suexpression_entrypoint_7` | `bt_game_core::actors::framework::expression::Actor::acquire_expression` | method of `Actor` | services: `acquire_expression(&mut self, actor: ActorIndex, slot: usize, model: i16, yaw_limit: f32, pitch_limit: f32)` with `_12` (5a `jinjo`'s method, D-W5-52: the block is the handle table's); `set_range` (`_17`) on the block the services hand back, or one more method |
| `_suexpression_entrypoint_8` | `bt_game_core::actors::framework::expression::Actor::release_expression` | method of `Actor` | services: `release_expression(&mut self, actor: ActorIndex, slot: usize)` (5a `jinjo`, D-W5-52) |
| `_suexpression_entrypoint_12` | `bt_game_core::actors::framework::expression::ExpressionBlock::set_look_limits` | method of `ExpressionBlock` | with `_7` (above); alone: services `set_expression_limits(&mut self, actor: ActorIndex, yaw_limit: f32, pitch_limit: f32)` (5a `jinjo`) |
| `_suexpression_entrypoint_18` | `bt_game_core::actors::framework::expression::ExpressionBlock::set_look_pause` | method of `ExpressionBlock` | services `set_expression_look_pause(&mut self, actor: ActorIndex, pause: u32)` (D-W5-52, as `set_expression_limits`) |
| `_suexpression_entrypoint_17` | `bt_game_core::actors::framework::expression::ExpressionBlock::set_range` | method of `ExpressionBlock` | services `set_expression_range(&mut self, actor: ActorIndex, range: u32)` (D-W5-52, as `set_expression_limits`) |
| `_suexpression_entrypoint_10` | `bt_game_core::actors::framework::expression::update_expression` | `ActorWorld + ExpressionWorld + ModelWorld + EngineWorld + DialogWorld + PlayerWorld` | services: `update_expression` (the port item's name) |
| `_subaddieaudioquick_entrypoint_3` | `bt_game_core::actors::framework::kit::audio::play_one_shot_at` | `AnimationWorld + SoundWorld` | services: `play_one_shot_at` (the port item's name) |
| `_subaddieaudioquick_entrypoint_2` | `bt_game_core::actors::framework::kit::audio::play_one_shot` | `ActorWorld + SoundWorld` | services: `play_one_shot` (the port item's name) |
| `_subaddieaudioloop_entrypoint_3` | `bt_game_core::actors::framework::kit::audio::stop_source` | `SoundWorld` | services: `stop_source` (the port item's name) |
| `_subaddieaudioloop_entrypoint_4` | `bt_game_core::actors::framework::kit::audio::update_loop_sound` | `ActorWorld + SoundWorld` | services: `update_loop_sound` (the port item's name) |
| `_subaddieaudioloop_entrypoint_7` | `bt_game_core::actors::framework::kit::audio::update_source` | `SoundWorld` | services: `update_source` (the port item's name) |
| `_subaddieskeleton_entrypoint_0` | `bt_game_core::actors::framework::kit::skeleton::bone_position` | `ResourceWorld` | services: `bone_position` (the port item's name) |
| `_subaddieskeleton_entrypoint_2` | `bt_game_core::actors::framework::kit::skeleton::drawn_point` | `ActorWorld + EngineWorld` | services: `drawn_point` (the port item's name) |
| `_subaddiedialog_entrypoint_8` | `bt_game_core::actors::framework::kit::talk::approach_by_form` | `ApproachWorld` | services: `approach_by_form` (the port item's name) |
| `_subaddiedialog_entrypoint_9` | `bt_game_core::actors::framework::kit::talk::role_of_dialog` | `ActorWorld + PlayerWorld + PartyWorld` | services: `role_of_dialog` (the port item's name) |
| `_subaddiedialog_entrypoint_11` | `bt_game_core::actors::framework::kit::talk::start_dialog` | `DialogWorld` | services: `start_dialog` (the port item's name) |
| `func_80103DFC` | `bt_game_core::actors::framework::metrics::model_centre` | `ActorWorld + ModelWorld` | services: `model_centre` (the port item's name) |
| `func_8010347C` | `bt_game_core::actors::framework::metrics::prepare_model_override` | `ActorWorld + ModelWorld + ModelRenderWorld` | services: `prepare_model_override` (the port item's name) |
| `func_80101970` | `bt_game_core::actors::framework::model_draw::set_draw_distance_of` | `DrawWorld + ManagerWorld` | services: `set_draw_distance_of` (the port item's name) |
| `func_80101870` | `bt_game_core::actors::framework::model_draw::set_standard_draw` | `DrawWorld + ManagerWorld` | services: `set_standard_draw` (the port item's name) |
| `_chbadshad_entrypoint_2` | `bt_game_core::actors::framework::shadow::place_shadow_at_bone` | `ShadowWorld + ResourceWorld` | services: `place_shadow_at_bone` (the port item's name) |
| `func_80108B04` | `bt_game_core::actors::framework::spawn::defer_message` | `DeferredWorld` | services: `defer_message` (the port item's name) |
| `func_800D1000` | `bt_game_core::collectibles::registry::spawn_collectible` | `CollectibleServices` | services: `CollectiblesWorld::spawn_collectible( &mut self, item: CollectibleRef, position: Option<&Vec3>, mode: u32, parent: Option<MarkerId>, )` |
| `_capod_entrypoint_2` | `bt_game_core::subsystems::camera::pod::main_enter_pod` | `PodWorld` | services: `main_enter_pod` (the port item's name) |
| `_capod_entrypoint_3` | `bt_game_core::subsystems::camera::pod::main_leave_pod` | `PodWorld` | services: `main_leave_pod` (the port item's name) |
| `_capod_entrypoint_7` | `bt_game_core::subsystems::camera::pod::main_set_dialog_shot` | `PodWorld` | services: `main_set_dialog_shot` (the port item's name) |
| `_capod_entrypoint_8` | `bt_game_core::subsystems::camera::pod::main_set_pod_camera_kind` | `PodWorld` | services: `main_set_pod_camera_kind` (the port item's name) |
| `_capod_entrypoint_6` | `bt_game_core::subsystems::camera::pod::main_start_node_camera` | `PodWorld` | services: `main_start_node_camera` (the port item's name) |
| `_glcutDll_entrypoint_19` | `bt_game_core::subsystems::cutscene::director::cutscene_runs` | `DirectorBounds` | services: `CutsceneWorld::cutscene_runs(&mut self, cutscene: i32) -> bool` |
| `_glcutDll_entrypoint_17` | `bt_game_core::subsystems::cutscene::director::end_cutscene` | `DirectorBounds` | services: `CutsceneWorld::end_cutscene(&mut self)` |
| `func_800DB9B0` | `bt_game_core::subsystems::cutscene::in_cutscene` | `ProgressWorld` | services: `CutsceneWorld::in_cutscene(&mut self) -> bool` |
| `_gcdialogcamera_entrypoint_0` | `bt_game_core::subsystems::dialog::camera::ShotCode::dialog_camera_takes` | method of `ShotCode` | services: `dialog_camera_takes` (the port item's name) |
| `_gcdialogcamera_entrypoint_8` | `bt_game_core::subsystems::dialog::camera::place_at_player` | `DialogCameraBounds` | services: `DialogWorld::place_dialog_camera_at_player(&mut self)` |
| `_gcdialogcamera_entrypoint_5` | `bt_game_core::subsystems::dialog::camera::set_shot_direction` | `DialogCameraBounds` | services: `set_shot_direction` (the port item's name) |
| `_gcdialogcamera_entrypoint_4` | `bt_game_core::subsystems::dialog::camera::set_shot_position` | `DialogCameraBounds` | services: `set_shot_position` (the port item's name) |
| `_gcdialogcamera_entrypoint_3` | `bt_game_core::subsystems::dialog::camera::set_shot_scaled` | `DialogCameraBounds` | services: `set_shot_scaled` (the port item's name) |
| `func_80105A5C` | `bt_game_core::subsystems::paths::follower::at_path_end` | `ActorWorld + PathState` | services: `at_path_end` (the port item's name) |
| `func_80105834` | `bt_game_core::subsystems::paths::follower::follow_path` | `PathsEnv` | services: `follow_path` (the port item's name) |
| `func_80105494` | `bt_game_core::subsystems::paths::follower::follower` | `ActorWorld + PathState` | services: `follower` (the port item's name) |
| `func_80105998` | `bt_game_core::subsystems::paths::follower::parameter_passed` | `ActorWorld + PathState` | services: `parameter_passed` (the port item's name) |
| `func_80105A9C` | `bt_game_core::subsystems::paths::follower::set_path_speed` | `ActorWorld + PathState` | services: `set_path_speed` (the port item's name) |
| `_sudeflect_entrypoint_0` | `bt_game_core::subsystems::physics::deflect::keep_out_of_sphere` | `DeflectWorld` | services: `keep_out_of_sphere` (the port item's name; D-W5-18's `DeflectWorld`) |
| `func_800DA298` | `bt_game_core::subsystems::progress::GameFlags::get` | method of `GameFlags` | services: `ProgressWorld::progress_flag(&mut self, flag: GameFlag) -> bool` |
| `func_800DA544` | `bt_game_core::subsystems::progress::GameFlags::set` | method of `GameFlags` | services: `ProgressWorld::set_progress_flag(&mut self, flag: GameFlag)` |
| `func_800EA090` | `bt_game_core::world::manager::WorldManager::map_entrance` | method of `WorldManager` | services: `ManagerWorld::map_entrance(&mut self) -> i16` |
| `func_80018820` | `bt_input::controller::Rumble::request_constant` | method of `Rumble` | services: `start_rumble(&mut self, channel: usize, intensity: f32, duration: f32)` (4d exploder's name for `Rumble::request_constant`) |
| `func_800E39A8` | `bt_render::camera::view::View::position_and_rotation` | method of `View` | services: `position_and_rotation` (the port item's name) |
| `func_800E3A58` | `bt_render::camera::view::View::rotation` | method of `View` | services: `rotation` (the port item's name) |
| `func_800DE448` | `bt_render::model::draw::ModelDraw::draw` | method of `ModelDraw` | services: `draw` (the port item's name) |
| `func_800DF744` | `bt_render::model::settings::DrawSettings::set_part_selector` | method of `DrawSettings` | services: `set_part_selector` (the port item's name) |
| `func_800DF47C` | `bt_render::model::settings::DrawSettings::set_pre_draw_hook` | method of `DrawSettings` | services: `set_pre_draw_hook` (the port item's name) |
| `func_800BBCB8` | `bt_render::particles::script::create_from_script` | no world | services: `create_from_script` (the port item's name) |

## 3. State (ids T)

- No `Content` state: the dad's texts, rules, framing, sound rows, the
  kids' timer row and the UFO's hum are read-only (`AlienFamilyData`).

## 4. Types (ids T)

```rust
// alien_family/dad.rs
/// T1. The dad's local block (R-local).
pub struct AlienDadLocal {
    pub sound_timer: f32,       // +0x18
    pub shot: ShotPhase,        // +0x1C
    pub unread_20: u32,
    pub speed: f32,             // +0x24
    pub copied_position: Vec3,  // +0x28 (written in state 2, read by none)
    pub unread_34: u32,
}
/// T2. Data block 0 (R-block).
pub struct AlienDadState {
    pub home: ShortVec3,                 // +0x00
    pub home_yaw: i16,                   // +0x06
    pub beamed: [bool; 3],               // +0x08 (bytes)
    pub any_beamed: bool,                // +0x0B
    pub beam_timers: [f32; 3],           // +0x0C
    pub expression_mode: i16,            // +0x18 (C11)
    pub blink_progress: f32,             // +0x1C
    pub blink_phase: f32,                // +0x20
    pub blink_duration: f32,             // +0x24
    pub kids: [Option<MarkerId>; 3],     // +0x28
    pub spell: Option<MarkerId>,         // +0x34 (5a-2's life force)
    pub loop_a: Option<SourceId>,        // +0x38
    pub loop_b: Option<SourceId>,        // +0x39
}
// alien_family/ufo.rs
/// T3. The UFO's local block: the landing's end (+0x18), the speed (+0x24), the start (+0x28).
pub struct UfoLocal { pub end: Vec3, pub speed: f32, pub start: Vec3, pub unread_34: u32 }
/// T4. The UFO's data block 0.
pub struct UfoSpin { pub target_speed: f32, pub speed: f32, pub yaw: f32 }
// alien_family/glow.rs
/// T5. Word 3 (+0x24) only.
pub struct AlienGlowLocal { pub unread_18: [u32; 3], pub phase: f32, pub unread_28: [u32; 4] }
// alien_family/beam.rs
/// T6.
pub struct AlienBeamLocal { pub start: Vec3, pub unread_24: u32, pub end: Vec3, pub unread_34: u32 }
/// T7. ROM (`Content::npc.alien_family_data`).
pub struct AlienFamilyData {
    pub dad_framing: [f32; 4], pub dad_rules: ApproachRules, pub dad_texts: [FormDialog; 3],
    pub beam_times: [f32; 3], pub sounds: AlienSounds /* the TU's sound rows, by use */,
    pub dust: ParticleScriptRef,
}
pub mod dad_states { /* IN_UFO 1, STEPPING_OUT 2, FALLING_FAST 3, FALLING 4, LANDING 5,
    FROZEN 6, SPELL_CAST 7, THAWING 8, TALKING 9, WAITING 10, SENDING_KIDS 11,
    COUNTING_KIDS 12, LEAVING 13, RISING 14, GONE 15 */ }
pub mod ufo_states { /* LANDING 2, LANDED 3, FLYING_OFF 4, ARRIVING 5, PARKED 6, TAKING_OFF 7 */ }
```

`ShotPhase` and the F-S functions are 5c-5's (`actors::npc::jolly_roger::dialog_shot` (D-W5-80)).

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chaliendad_entrypoint_0` | `dad::dad_info` (with `dad_entry`) | ported | C1 | fixed |
| F2 | `chaliendad_entrypoint_2` | `ufo::ufo_info` (the UFO's descriptor; Q-5c2-2) | ported | C1 | fixed |
| F3 | `chaliendad_entrypoint_1` | `glow::glow_info` (the glow's descriptor; Q-5c2-2) | ported | C1 | fixed |
| F4 | `func_80800024_chaliendad` | `dad::first_update` | ported | C2 | fixed |
| F5 | `func_808000AC_chaliendad` | `dad::update` (split by state into private `step_*` helpers, §7) | ported | C3 | fixed |
| F6 | `func_808008C8_chaliendad` | `dad::on_remove` | ported | C4 | fixed |
| F7 | `func_80800918_chaliendad` | `dad::draw` | ported | C5 | fixed |
| F8 | `func_80800A54_chaliendad` | `dad::on_message` | ported | C6 | fixed |
| F9 | `func_80800F28_chaliendad` | `dad::activate` | ported | C7 | preferred |
| F10 | `func_80801110_chaliendad` | `dad::dialog_ended(world, actor, dialog: i32, answer: i32)` | ported | C8 | fixed |
| F11 | `func_80801220_chaliendad` | `dad::dialog_step(world, actor, dialog: i32, answer: i32)` | ported | C9b | preferred |
| F12 | `func_808012AC_chaliendad` | `dad::update_blink` | ported | C9 | preferred |
| F13 | `func_80801324_chaliendad` | `dad::set_expression_mode(world, actor, mode: i16)` | ported | C11 | preferred |
| F14 | `func_8080142C_chaliendad` | `dad::blink` | ported | C10a | preferred |
| F15 | `func_8080152C_chaliendad` | `dad::open_eyes` | ported | C10b | preferred |
| F16 | `func_80801868_chaliendad` | `dad::close_eyes` | ported | C10c | preferred |
| F17 | `func_80801B9C_chaliendad` | `dad::approach` | ported | C18 | preferred |
| F18 | `func_80801BD4_chaliendad` | `dad::step_out_of_ufo` (pub: the UFO calls it) | ported | C15 | preferred |
| F19 | `func_80801C60_chaliendad` | `dad::end_shot` → F-S1 | merged | C17 | fixed |
| F20 | `func_80801C9C_chaliendad` | `dad::frame_for_dialog` → F-S2 | merged | C12 | fixed |
| F21 | `func_80801D40_chaliendad` | `dad::start_node_shot(world, actor, node, flags, speaker)` → F-S3 | merged (Q-5c2-1) | C13 | fixed |
| F22 | `func_80801254_chaliendad` | `dad::answer_dialog_shot` → F-S5 | merged | C16 | fixed |
| F23 | `func_80801DD0_chaliendad` | `dad::kids_saved(world) -> i32` | ported | C14 | preferred |
| F24 | `func_80801E28_chaliendad` | `dad::acquire_expression` | ported | C19 | preferred |
| F25 | `func_80801E80_chaliendad` | `dad::release_expression` | ported | C20 | preferred |
| F26 | `func_80801EB4_chaliendad` | `ufo::first_update` | ported | C21 | fixed |
| F27 | `func_80801F98_chaliendad` | `ufo::alternative_update` | ported | C22 | fixed |
| F28 | `func_80802058_chaliendad` | `ufo::update` | ported | C23 | fixed |
| F29 | `func_80802188_chaliendad` | `ufo::draw` | ported | C24 | fixed |
| F30 | `func_80802218_chaliendad` | `ufo::spin` | ported | C25 | preferred |
| F31 | `func_80802284_chaliendad` | `ufo::hum` | ported | C26 | preferred |
| F32 | `func_808022CC_chaliendad` | `ufo::take_off` (pub: the dad calls it) | ported | C27 | preferred |
| F33 | `func_80802330_chaliendad` | `glow::first_update` | ported | C28 | fixed |
| F34 | `func_80802340_chaliendad` | `glow::update` | ported | C29 | fixed |
| F35 | `chalienbeam_entrypoint_0` | `beam::beam_info` | ported | C1 | fixed |
| F36 | `func_8080000C_chalienbeam` | `beam::first_update` | ported | C30 | fixed |
| F37 | `func_80800088_chalienbeam` | `beam::update` | ported | C31 | fixed |
| F38 | `func_80800110_chalienbeam` | `beam::on_message` | ported | C32 | fixed |
| F39 | `func_8080015C_chalienbeam` | `beam::draw` | ported | C33 | fixed |

39 originals, 39 entry points; F19 to F22 are thin wrappers over 5c-5's
`dialog_shot` (read the phase from word 1, call, write back).

Bundles: `AlienDadWorld`, `UfoWorld`, `GlowWorld`, `BeamWorld` over
`ActorWorld`, `ContentWorld`, `ProgressWorld`, `CutsceneWorld`,
`PlayerWorld` (entrance), `ManagerWorld`, `CollectiblesWorld` (5a-5),
`DialogWorld`, `ApproachWorld`, `ExpressionWorld`, `ShadowWorld`,
`DeflectWorld`, `PathWorld`, `DialogShotServices`, `SoundWorld`,
`RenderWorld`, `EngineWorld`, 5a-2's `SpellWorld` (life force),
`FrameworkWorld` (spawns, `defer_message`).

## 6. The cut

`alien_family/dad.rs` (F1, F4 to F25), `ufo.rs` (F2, F26 to F32),
`glow.rs` (F3, F33, F34), `beam.rs` (F35 to F39); `alien_family/mod.rs`
only declares the modules; `dad.rs` holds `AlienFamilyData` and `messages` (shared with `kids.rs`), the actor ids are `bt_game_content::actor_ids` constants (**Plan check 5c-2 (placement rule 2026-12-19, D-W5-88; T7):** was: `mod.rs` holds them).

## 7. Idioms

- C3 (270 lines): `update` reads the state and calls one private helper
  per state group (`step_arrival` 2..5, `step_thaw` 7, 8, 11,
  `step_leave` 12..14) and the common tail; the order of calls is kept.
- The block's `kids` are `Option<MarkerId>`: the C stores the marker
  pointer or NULL; `send_to_marker` with none is the original's NULL
  send (stage F answers 0 for none: checked against `func_8010114C`).
- The blink's fields: read into locals through main's `blink_state`/`blink_step` (D2),
  stored back once (K5).

## 8. Names (ids N)

N1 actor ids: `ALIEN_KIDS` (0x456..0x458), `ICE_BLOCK` (0x459), `ALIEN_DAD`
(0x45A), `UFO` (0x45B), `BEAM` (0x466), `GLOW` (0x467) in
`bt_game_content::actor_ids` (T7; one constant per kind, `ALIEN_KID_1`..`_3` for 0x456..0x458; the first unit that ports a user adds it). N2 flags: `KID_SAVED` (0x372..0x374), `DAD_MET`
(0x375), `DAD_THAWED` (0x376), main's `world::transit::map_exits::JRL_UFO_LEFT` (0xB6). N3 the cutscene
`DAD_ARRIVAL` (0x4A); the jiggy 0x45 (`CollectibleRef`); pod owner
`ALIEN_DAD_SHOT` (0xD). N4 messages as §0.4.

## 9. For the specification and the adapter

- C1: the getter `_1` returns the glow's descriptor, `_2` the UFO's;
  the adapter maps by the address returned, not by the mapping's module.
- C3: the UFO lookups return the actor or panic; the oracle never
  reaches a state 2 or 14 without the UFO (checked in the C: the UFO is
  deleted only in C7 when no intro runs, and then state 2 is not
  entered).
- C10b/C10c: entries with progress and phase at the rounding bounds.
- F19 to F22: one specification entry per original (PORTING_GUIDE §6.7).
- C29: `drawn_point` returns `None` when the dad's model has no point 4;
  the original leaves the position as it was then (checked: the entry
  point writes only on success).

## 10. Considered and rejected

- Following the mapping's assignment of `chaliendad_entrypoint_1` to
  `ufo` and `_2` to `glow`: the descriptors they return are the other
  way round (Q-5c2-2).
- One struct for the dad's whole block with the blink timers as an
  `EyeBlink` (4a g1): the dad's blink is his own code over raw bits, not
  the kit's blink.
- Message constants per receiver module (Q-5c2-3's recommendation): P1-01
  rule 2 puts them in the module that defines the meaning, the sender's.

## 11. Open questions

- **Q-5c2-1** (against 5c-5's `jolly_roger.md` §0.5, F-S3): the dad's and
  Mrs Boggy's node-shot helpers take the speaker of the shot (a marker;
  NULL: the own marker). (a) F-S3 gains `speaker: Option<MarkerId>`, the
  traders pass `None` (recommended); (b) the two kinds keep a private
  copy of F-S3. Assumed (a).
  **Answered (2026-12-12, P1-04):** (a): 5c-5's F-S3 gains
  `speaker: Option<MarkerId>`, the traders pass `None`; the dad's and Mrs
  Boggy's copies merge (§0.5.1).
- **Q-5c2-2** (mapping): `chaliendad_entrypoint_1` returns the glow's
  descriptor (actor id 0x467), `_2` the UFO's (0x45B); the mapping puts
  `_1` in `alien_family::ufo` and `_2` in `::glow` (the TU's comments
  have the same swap). Recommended: swap the two getters in the mapping;
  planned so (F2, F3).
  **Answered (2026-12-12, P2-34):** the swap is accepted: `_1` to
  `alien_family::glow`, `_2` to `alien_family::ufo` (mapping row move,
  P4-05: part A's work item).
- **Q-5c2-3** (P2-18, against Q-5c5-4): message ids whose meaning in this
  group differs from a name given elsewhere: 0x31 (here "the sender
  arrived", argument its actor id; 5c-5's `DIALOG_CLOSED`), 0x2C (here
  "the UFO left"; 4d S1's `LEFT_BUBBLE`), 0x0A (the ice block's "freed";
  5a-2's `MUMBO_CAST`). Recommended: constants per receiver module for
  ids with more than one meaning (5c-5's recommendation for 0x0A); the
  provisional names of §0.4 for the ids this group alone uses.
  **Answered (2026-12-12, P1-01):** module constants per meaning, declared
  by the defining module (the sending one, here each family's module:
  `alien_family::messages::{FREED, ARRIVED, UFO_LEFT, RESCUE_START,
  BEAM_UP}`, `boggy_kids::messages::{KID_HOME, ARRIVED}`,
  `styracosaurus_family::messages::{CHILD_HELPED, MOTHER_CALLS}`); 0x2C's
  global name stays T3's `OWNER_GONE` (§0.4).
- **Q-5c2-4** (against 4a §4.2, L1): presentation bits without a view the
  group writes or reads: 13..12 and 11..9 (the dad's blink state and eye
  frame, D2), 15..14 (the shadow's mode: no setter, D3, as 5a-2's L1
  demand), 5 (groggy and the sick child test it at activation: supports
  Q-5b1-5, two meanings of one bit). Assumed: neutral placeholder views
  named by this group's use.
  **Answered (2026-12-12, P1-17):** neutral accessors named by position in
  4a's flag table (13..12, 11..9, 15..14 with its setter, one field with
  5a-2's and 5d-3's), each kind's view private (§0.3, D2, D3); bit 5 by
  P1-18: stage F keeps its value and names a neutral view in 4a's plan
  check with Q-5b1-5, the kinds wrap it.

## 12. Checks

- [x] every function of the unit has a row and an F id (39)
- [x] stop points named (C2, C10b, C10c)
- [x] raw values and wraps named (the yaw, the frame field, the bits of floats)
- [x] no `Content` state (no initialised data written)
- [x] no values of initialised data, no quoted C
- [x] declarations in the scratch crate (`src/npc/alien_family.rs`; 5c-5's `dialog_shot` copy with the F-S3 speaker); `cargo check` passes

## Group report

### Per unit

| Unit | Planned | Merged | Split | Deferred | Dropped | O6/O7 exceptions | O9 stop points | Compiled |
|---|---|---|---|---|---|---|---|---|
| `alien_family` | 39 | 4 (into `dialog_shot`) | 0 | 0 | 0 | none | C2, C10b, C10c | yes |
| `alien_kids` | 32 | 0 | 0 | 0 | 0 | none | none | yes |
| `boggy_and_mrs_boggy` | 31 | 5 (into `dialog_shot`) | 0 | 0 | 0 | none | C7 | yes |
| `boggy_kids` | 35 | 11 (into `boggy_kids::common`) | 1 (boy's alternative update) | 0 | 0 | none | none | yes |
| `groggy` | 20 | 4 (into `common`) | 0 | 0 | 0 | none | none | yes |
| `styracosaurus_family` | 18 | 0 | 0 | 0 | 0 | none | C1, C2, C14 | yes |
| `styracosaurus_children` | 28 | 0 | 0 | 0 | 0 | none | none | yes |
| **Sum** | **203** | 24 | 1 | 0 | 0 | – | – | – |

Every merged original keeps a thin wrapper with its alias in its own
module (5c-5's form); the specification keeps one entry per original.

### Open questions per unit

| Unit | Questions |
|---|---|
| `alien_family` | Q-5c2-1 (F-S3 speaker, against 5c-5), Q-5c2-2 (mapping swap `_1`/`_2`), Q-5c2-3 (message ids with two meanings: 0x31, 0x2C, 0x0A), Q-5c2-4 (presentation bits without a view: 13..9, 15..14, 5) |
| `alien_kids` | Q-5c2-5 (a ROM float table read through a text address) |
| `boggy_and_mrs_boggy` | Q-5c2-6 (Boggy's unwritten sound point), Q-5c2-7 (`offers_item`'s receiver; with `boggy_kids`: `face_point_damped`'s result) |
| `boggy_kids` | Q-5c2-8 (the marker's kind id, R-bit) |
| `groggy` | Q-5c2-9 (reading another kind's local block) |
| `styracosaurus_family` | Q-5c2-10 (an uninitialised dialog id) |
| `styracosaurus_children` | Q-5c2-11 (a light id in `target_yaw`, T26), Q-5c2-12 (BSS written by the code as `Content` state) |

### What could not be checked

- The oracle's behaviour for Q-5c2-6 (whether anything else writes
  Boggy's local +0x28) and Q-5c2-10 (the forms possible in the cave).
- Whether the lighting kit frees the sick child's light at a map change
  (`styracosaurus_children.md` §9).
- The meaning of 0x7D's sender (`pickups.c`, only by literal) and of
  0xB8's argument halves beyond the talk kit's call.
- `func_80101970` (the UFO's draw) and the 4a g2 descriptor word at
  +0x3C were taken from the plans' names without re-reading their C.

### Group

- **Family N-12** (5-0 §6): Boggy's kids are planned as copies over
  `boggy_kids::common` — 11 originals of the boy, the girl and the kids
  at home and 4 of Groggy are merged into seven shared functions (three
  exact-copy sets, four R-param shapes; the walking states are private
  helpers with no original of their own); `boggy_kids.md` §0 has the comparison table.
- **Consistency with 5c-5**: the dad and Mrs Boggy use 5c-5's
  `dialog_shot` (9 merged originals); the one difference (the speaker of
  F-S3) is Q-5c2-1. The mother's helpers are a different shape and stay
  hers (`styracosaurus_family.md` §10). Message names follow 5c-5 §0.4
  where the meaning is the same; 0x31 differs (Q-5c2-3).
- **Messages**: 10 provisional names owned by this group or by 4a g3
  (§0.4); per-receiver constants for 0x0A as 5c-5 recommends.
- **`Content` state**: the mother's two talk records (initialised data
  written), the small child's ghost trail (BSS, Q-5c2-12).
- Demand D1 to D13 (§0.6).

### For the coordinator

1. (D-W5-90: the alien_family unit makes this swap itself.) Answer Q-5c2-2 by swapping the mapping's targets of
   `chaliendad_entrypoint_1` (to `alien_family::glow`) and `_2` (to
   `alien_family::ufo`); the plan assumes the swap.
2. Put Q-5c2-1 to 5c-5's plan owner: F-S3 of `dialog_shot` gains
   `speaker: Option<MarkerId>` (5c-5's traders pass `None`).
3. Put Q-5c2-3 with Q-5c5-4 (one decision for message ids with more
   than one meaning).
4. Q-5c2-4 and Q-5c2-8 go to 4a's owners (views for presentation bits
   and the marker's kind id); Q-5c2-7 to 4c (`offers_item`) and 4a g1
   (`face_point_damped`).
5. Demand D8 to D10 need names from 4d (bounce), 4c (item count) and
   the lighting wrapper; the plans use provisional ones.
