# Plan: `actors::npc::alien_family::{dad, ufo, glow, beam}` (from `ch/aliendad.c`, `ch/alienbeam.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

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
| `styracosaurus_children.md` | `styracosaurus_family::sick` (13), `::small` (6), `dino_family::baby` (9) | `dino/familysick.c`, `familysmall.c`, `babydino.c` | 28 | 1,083 |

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
| ids +0x6C | 8..0 | `kind_value()` / `set_kind_value(u16)` (5c-5 D2) | 5-0 | alien kid 2 (the throw count) |
| | 20..9 | `actor_id()` | F | alien kids, UFO (the argument of `ARRIVED`) |
| territory +0x70 | 15..10 | the state number | 5-0 | every kind |
| | 31..25 | `territory_group()` | 4a g3 | groggy's pick hook (Boggy's group) |
| | 0 | the actor's sounds are 3D (4a g1) | 4a g1 | dad (the loop sounds' `positional`) |
| behaviour +0x74 | 30 | `kind_behaviour_bit()` / `set_…` (5c-5 D3) | 5-0 | girl, groggy, sick, small |
| | 15..7 | `placement_value()` (the variant) | 4a g2 | Boggy's prop, boggy kids common, boy, girl |
| | 5 | `marker_fixed` | F | alien kids |
| | 3..0 | `set_draw_mode(i32)` (`func_8010A85C`) | 4a g3 | alien kids, small child (cleared) |
| presentation +0x78 | 15..14 | the shadow's mode: one neutral accessor `presentation_bits_15_14` with its setter, one field with 5a-2's and 5d-3's `set_draw_pass` (P1-17, Q-5c2-4) | 4a's flag table | beam, the kids' ice block |
| | 13..12, 11..9 | the dad's private views `blink_state`, `eye_frame` over the neutral accessors `presentation_bits_13_12`, `presentation_bits_11_9` (P1-17, Q-5c2-4) | 4a's flag table | dad |
| | 5 | stage F keeps the bit's value and names a neutral view, decided in 4a's plan check with Q-5b1-5; the kinds wrap it (P1-18, Q-5c2-4) | 4a / stage F | groggy, sick |
| activity +0x7C | 12 | `frame_flag()` | F | dad, alien kids |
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
family's module declares them: `alien_family::messages`,
`boggy_kids::messages`, `styracosaurus_family::messages` (each family's
`mod.rs`, which already holds its shared ids; every sending kind is
inside it); 0x7D's sender is outside wave 5, so its receiver's module
declares it.

| Id | Name | Owner | Notes |
|---|---|---|---|
| 0x0A | `alien_family::messages::FREED` (module constant) | this group | the ice block to its kid when blown up (0x0A has no global name, P1-03) |
| 0x0B | `SHOT_END` | 5a-1 | dad, kids, mother, missing, sick, small |
| 0x0E | `POD_NODE_REACHED` (global, P1-03; the pod is the sender) | 5b-2 | dad (replies 3) |
| 0x18 | `HATCH` | 5a-5 | alien kid 3 (Kazooie's egg hatch target) |
| 0x1F | `PRE_DRAW` | 4a g1 | Boggy, mother, missing, small, baby |
| 0x23 | `boggy_kids::messages::KID_HOME` (module constant) | this group | boy, girl to Mrs Boggy |
| 0x29, 0x2A | `RESOURCES_ACQUIRED`, `RESOURCES_RELEASED` | 4a | every kind with an expression |
| 0x2C | `alien_family::messages::UFO_LEFT` (module constant; the global name of 0x2C is T3's `OWNER_GONE`, P1-03) | this group | the UFO to the dad |
| 0x2D | `ITEM_RECEIVED` | 4a g3 (`ItemExchange::complete` sends it) | boy, girl, groggy |
| 0x2E, 0x2F | `DIALOG_ENDED`, `DIALOG_STEP` | 4a g3 | the halves as 5c-5 §0.4 |
| 0x30 | `DIALOG_CHOICE` | 4a g3 | boy, girl, groggy, Mrs Boggy (a number answered) |
| 0x31 | `alien_family::messages::ARRIVED`, `boggy_kids::messages::ARRIVED` (module constants; argument: the sender's actor id) | this group | UFO and kids to the dad; groggy to Mrs Boggy (0x31 has no dialog sender, P1-03) |
| 0x33 | `styracosaurus_family::messages::CHILD_HELPED` (argument: which child) | this group | missing, sick, small to the mother |
| 0x37 | `styracosaurus_family::messages::MOTHER_CALLS` | this group | the mother to the sick child |
| 0x3D | `AFTER_LOOP` | 4a g2 | dad, kids, Boggy (`defer_message`) |
| 0x3E, 0x40 | `TOUCHED`, `SHOT` | 4a g3 | groggy; the ice block |
| 0x44 | `TAXI_EVENT` (5a-4's name) | 4c g6 (`spawn_passenger` sends it) | groggy, sick |
| 0x49 | `MAP_LOADED` (4a g2 N47, P1-02) | 4a g2 | missing, baby |
| 0x4A | `alien_family::messages::RESCUE_START` | this group | the dad to kid 1, the kids to the next kid |
| 0x4B, 0x4C | `MUMBO_SPELL`, `SPELL_DONE` | 5a-2 | dad, kids, small |
| 0x4E | `alien_family::messages::BEAM_UP` | this group | the dad to each kid |
| 0x4F | `DISMISS` (4d L9) | 4d L9 | the dad and the kids to their beams (a fade starts); groggy to Mrs Boggy (her shot ends) (P1-03) |
| 0x52 | `DIALOG_CAMERA` | 5a-5 | every talking kind |
| 0x57 | `DIALOG_SHOT` (global, P1-03) | 5c-5 | dad, Mrs Boggy |
| 0x7D | `boggy::messages::FISH_GIVEN` (module constant of the receiver) | this group (the sender found by literal: `pickups.c` to 0x4A5) | Boggy (starts his eating state) |
| 0x90 | `EXPLODED` | 4d L5 | the ice block |
| 0x95 | `ACTIVATED` | 4a | most kinds |
| 0xB8 | `RESOLVE_DIALOG` (4a g3 C11, P1-03; argument: variant high, the negated dialog low) | 4a g3 (`kit::talk` sends it, `su/baddie/dialog.c`) | dad, girl, groggy, Mrs Boggy, baby |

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
| F-S5 answer `DIALOG_SHOT` | `80801254` | `80800738` |

The dad keeps the phase in his local block's word 1 (+0x1C), Mrs Boggy
in word 4 (+0x28); phases 0..3 as `ShotPhase`; the high half of the
`DIALOG_SHOT` argument is shifted unsigned in both (as jolly). Both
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
| D1 | `dialog_shot` F-S3's speaker | 5c-5 | `start_node_shot(…, speaker: Option<MarkerId>)` (P1-04, decided) | dad, Mrs Boggy |
| D2 | presentation 13..12, 11..9 (dad's blink) | 4a's flag table (P1-17) | the neutral accessors `presentation_bits_13_12`, `presentation_bits_11_9` (named by position); the dad's private views `blink_state()`, `eye_frame()` | dad |
| D3 | presentation 15..14 setter | 4a's flag table (P1-17) | the neutral accessor `presentation_bits_15_14` with its setter: one field with 5a-2's shadow mode and 5d-3's `set_draw_pass`; the kinds' view `set_shadow_mode(u8)` | beam, ice block |
| D4 | `_subaddieskeleton_entrypoint_2` writes into the actor's position | 4a g1 F64 `drawn_point` | as planned (the result copied into the position; the C writes through the pointer even when it returns false: checked, §9) | glow |
| D5 | the sumumbofx entry points 21, 26, 27 as methods of the effect the small child holds | 4d L5 F9, F22 | `MagicEffect::{time_left, progress, is_finished}` | small |
| D6 | `CollectiblesWorld` (`D0A9C`, `D0B68`, `D0C78`, `D1000`, `D10D4`, `D1824`) | 5a-5 | as 5a-5 names them: `is_spawned` (`D0A9C`), `collected_state` (`D0B68`) (P1-24), `collect_jiggy`, `spawn_collectible`, `spawn_collectible_now`; `D1824` is `add_items(item, 0)` (P2-01) | dad, Boggy, Mrs Boggy, mother |
| D7 | `ProgressWorld::count_set_flags` (`func_800DA980`), `progress_counter` (`DA564`), `set_progress_counter` (`DA7A8`) | 4b | 5b-4's and 5c-5's stand-in names | Mrs Boggy, boy, girl, groggy |
| D8 | `_chbounce_entrypoint_9` (the bounce's velocity of a spawned collectible) | 4d (bounce) | `bounce_velocity(actor) -> &mut Vec3`, provisional | Boggy |
| D9 | `func_800F640C` (the count of an item the player holds) | 4c | `item_count(slot, item) -> i32`, provisional | Boggy, girl, groggy |
| D10 | `func_800C8FB0` (a lighting colour call) | `bt_render` lighting (4a g1 wraps it) | `set_color_components(light, r, g, b)`, provisional | sick (wagon) |
| D11 | `PassengerHandlers` for two kinds (`entrypoint_0` tables) | 4c g6 | `groggy_passenger_handlers`, `sick_passenger_handlers` | groggy, sick |
| D12 | `kind_id()` of a marker (its word +0x24, bits 31..22) | 4a's flag table (P1-17) | the marker's neutral accessor `kind_id()` (Q-5c2-8; 5d-2 D9 asks for the same) | boggy kids common |
| D13 | Mrs Boggy's path for Groggy | this group | `pub fn mrs_boggy::home_path` (P2-21, Q-5c2-9) | groggy |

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
| C1 | `chaliendad_entrypoint_0`, `_1`, `_2`, `chalienbeam_entrypoint_0` | – | – | the descriptors: `_0` the dad, **`_1` the glow (0x467)**, **`_2` the UFO (0x45B)** (Q-5c2-2), the beam | – | the registry's rows | – |
| C2 | `80800024` (dad's first update) | block point, yaw, local 4..6 | block point := `float_to_short(position)`; local 4..6 := position; block yaw := rotation y **as `i16`**; C11(0); C14 = 3 → `mark_for_deletion` | the yaw's conversion to `i16` | – | – | – |
| C3 | `808000AC` (dad's update, 270 lines) | state, block, local, `visible` of the UFO | expression present: animation ≠ 0x367 → `set_look_pause(1)`; `update_expression(None)`. By state: **2** local 4..6 := position; `play_one_shot_at` five ROM sounds at five times (two with `rumble(0, …)`); `animation_in(0.25, 0.9)` → loop B's enable; block loop B := `update_source`; stopped → position := block point (`short_to_float`) + 6500 up, yaw := block yaw, state 3, `say` 0x1288, C13(7, 0x31, own), speed 800, the UFO (`first_of_id(0x45B)`) `play_animation(4)`, `set_visible(true)`. **3, 4** one-shot at 0.4; speed += 600 or 400 × delta; y −= delta × speed. **5** one-shot at 0.155 → second one-shot, `rumble`, dust 100 ahead along yaw (`emit_particles`, ROM script), `say` 0x1289; `has_passed(0.9)` → C11(1); stopped → state 6, `clear_activity_radius(actor, false)`. **7** timer → 8. **8** `has_passed(0.1)` → C11(3); stopped → flag 0x376, C12(3, 1), `say` 0x1287, state 10. **11** `has_passed(0.2)` → `defer_message(3)`; stopped and timer → C17, `send_to_marker(kid 0, RESCUE_START)`, state 9. **9** C18. **12** per kid i: `step_timer(block timer i)` → `send_to_marker(kid i, BEAM_UP)`, beamed i, any beamed; count beamed; 3 → C13(0x41, 0x30, own), state 13, `defer_message(2)`, timer 2. **13** stopped and timer → one-shot, state 14, timer 4, speed 50, sound timer 0.5. **14** timer; speed += 100 × delta; y += speed × delta; sound timer → one-shot; timer done → the UFO, `send_to_marker(partner, DISMISS)`, partner := none, `spawn_collectible(jiggy 0x45, position)`, C13(0x47, 0x31, the UFO's marker), C27(UFO), `set_visible(false)`, state 15. Then: block loop A := `update_source(any beamed, ROM)`; bones 0x2C and 1: `bone_position` → `deflect_cylinder(bone, 0, 125, 2)`; C9; `frame_flag` → `place_shadow_at_bone(3, scale × 2)` | `update_source`'s `positional` is territory bit 0; the block yaw (`i16`) to `f32`; the beamed bytes are `u8` flags | states 2..14 and the others (nothing); the UFO exists in states 2 and 14 (the original reads through its result: panic "alien dad: no UFO") | the one-shots' times are ROM rows | – |
| C4 | `808008C8` (dad's on remove) | block loop sources | `stop_source(A)`, `stop_source(B)` stored back; C20 | **[D]** `s32` without `return`: void | – | – | – |
| C5 | `80800918` (dad's draw) | position, rotation (state 2) | state 2: camera pose → position := camera + `add_assign_direction(pitch, yaw, −1000)`, yaw := camera yaw, pitch := camera pitch + 15, `set_model_part(3, 1)`; else `set_model_part(3, 0)`; parts 1 and 2 := eye frame + 1 (presentation 11..9); a spell: `tint_as` saved, `life_force::tint(spell)` set, `set_standard_draw`, tint restored; else `set_standard_draw` | the draw writes position and rotation in state 2 (the original's order) | spell or none; state 2 or not | – | – |
| C6 | `80800A54` (dad's message hook) | block spell, state, timer, partner, local speed | `ACTIVATED` → C7 → 1. `DIALOG_ENDED` → C8 → 1. `DIALOG_STEP` → C9b → 1. `AFTER_LOOP` 0: `life_force::spawn(own, position + 60 up, 150, 3.2, 0x12)` → block spell; 1: `spawn_at_point(UFO, position + 2000 up, 0)` → 1; 2: partner := `spawn_at_point(BEAM, position, 0)`'s marker; 3: `drawn_point(own, 4)` → `spawn_at_point(GLOW, point, 0)`, its partner := own marker; → 1. `MUMBO_SPELL` → `defer_message(0)`, C13(0x15, 0x30, own), state 7, timer 6. `SPELL_DONE` → spell := none. `SHOT_END` 7: position from block + 6500 up, state 4, C13(0x2D, 0x31, own), speed 800 → 4; 0x2D: block position, C13(0x27, 0x30, own), state 5 → 4; 0x27: C17, `cutscene_runs(0x4A)` → `end_cutscene`, flag 0x375 → 4; others → 3. `POD_NODE_REACHED` → state 2: C5's camera placement; → 3. `DIALOG_CAMERA` → `set_shot_scaled(framing, scale)` → 1. `DIALOG_SHOT` → C16 (halves). `ARRIVED` from 0x45B → C13(0x1A, 0x30, own), `say` 0x12AA, state 10 → 1; else C14 = 3 → `defer_message(1)`, C13(0x45, 0x2030, own) → 1. `RESOURCES_*` → C19, C20. `UFO_LEFT` → C17, delete. `RESOLVE_DIALOG` → 0x12A9 − C14. Others 0 | `DIALOG_SHOT`'s high half unsigned; the framing's scale passed as its bits [D]; `AFTER_LOOP` 2 and 3 do not check the spawn (panic "alien dad: spawn failed") | each case; `AFTER_LOOP` 0..3 and others | – | – |
| C7 | `80800F28` (activation) | latch, `visible`, kid markers | the UFO; latch := false; not flag 0x375: intro := `cutscene_runs(0x4A)` or (not `in_cutscene` and flag 0xB6 and `map_entrance` not 10 and not 6); the shot's flags 0x30 or (in a cutscene or the cutscene) 0x2830; intro → latch, state 1, UFO `start_animation(2)`, `set_visible(false)`, `say` 0x12A0, C13(0x2A, flags, UFO's marker). Kid markers := `first_of_id(0x456 + i)`'s marker or none (i 0..2). Not latched: delete the UFO; not 0x375 → delete self, return; not 0x376 → C11(2), state 6 | the entrance compare as `i16` | intro, met, thawed | – | – |
| C8 | `80801110` (dialog ended) | state, timer, block timers | 0x1287 → state 11, `say` 0x12B4 (options 0x144), C13(0x37, 0x30, own), timer 1.5; 0x12AA → C13(0x49, 0x30, own), state 12, block timers := ROM row; else `role_of_dialog(texts)` ≠ none → state 9 | – | – | – | – |
| C9b | `80801220` (dialog step) | – | 0x12A0 → `play_one_shot(position, ROM)` | K&R `s32 actor` | – | – | – |
| C9 | `808012AC` (blink by mode) | block mode | mode 0 → C10a; 1 → C10b; 3 → C10c; others nothing | – | modes 0..3 | – | – |
| C10a | `8080142C` (blink) | presentation 13..12, 11..9 | 0: `next_unit() < 0.03` → 1 (**one draw**); 1: frame 3 → state 3, else frame + 1; 3: frame − 1, 0 → state 0 | the 3-bit frame wraps as the field | – | – | – |
| C10b, C10c | `8080152C`, `80801868` (eyes opening, closing) | block timers, presentation bits | `step_timer_or_expire` on both timers; progress and phase by `remap_clamped`; by blink state as the C; state 3: frame := **`(s32)` of `remap_clamped`**, field := **`(u32)` of `remap_clamped`** (O9: both conversions); expired → field, state 0, duration; progress 1 → C11(2) / C11(0) | the two conversions (stop points); the 3-bit field keeps the low bits | the blink states 0..3 | – | – |
| C11 | `80801324` (set the expression mode) | block mode, durations, presentation bits | mode := the argument; 0: bits 0; 1: bits 0, durations 0.8, progress 6; 2: frame 3, durations 0.4; 3: state 2, frame 3, durations 0.3, progress 5 | – | 0..3, others (mode stored only) | – | – |
| C12 | `80801C9C` | phase (word 1) | F-S2 (owner 0xD, the dad's framing, position, rotation) | the scale as its bits [D] | phases 0..3 | – | – |
| C13 | `80801D40` | phase | F-S3 with the speaker (none: own) | – | phases 0..3 | – | – |
| C14 | `80801DD0` | – | count of flags 0x372..0x374 set | – | – | – | the C's dead `| 0` |
| C15 | `80801BD4` (the UFO landed) | `visible`, state | `set_visible(true)`, `clear_activity_radius(actor, true)`, state 2, `say` 0x12B3, C13(0x22, 0x30, own); the UFO `set_visible(false)` | the repeated masks are no-ops | – | – | – |
| C16 | `80801254` | phase | F-S5 (frame: C12 with shot 2, 1) | – | – | – | – |
| C17 | `80801C60` | phase | F-S1 | – | – | – | – |
| C18 | `80801B9C` | – | `approach_by_form(position, ROM rules, ROM texts)` | K&R; **[D]** `int` without `return` | – | – | the result |
| C19 | `80801E28` | block 1 | none yet: `acquire_expression(1, 0x62)`, `set_look_limits(60, 15)`, `set_range(1000)` | the limits as float bits [D]; `s32` without `return` [D] | – | – | – |
| C20 | `80801E80` | block 1 | present → `release_expression(1)` | – | – | – | – |
| C21 | `80801EB4` (UFO's first update) | spin block, local, timer | spin yaw := yaw; on a path (`path_focus`): target 100, speed 100, `set_path_speed(1200)`, C14 = 3 → delete; else speed 100, target 10, local end := position, local start := position, start y := 1000, `start_animation(5)`, timer 6 | – | path or not | – | – |
| C22 | `80801F98` (UFO's alternative update) | state | C25; 3: nothing; 2: `follow_path`, `past_path_point(0.8)` → state 3, C15 on the dad (`first_of_id(0x45A)`); 4: `follow_path`, `at_path_end` → delete; C26 | 0.8 as its bits [D]; the dad exists (panic) | states 2..4, others | – | – |
| C23 | `80802058` (UFO's update) | state, timer, position, speed | C25; 5: timer, `lerp(position, end, start, remap_cosine_eased(timer, 0, 6, 1, 0))`, done → `send_to_actor_id(DAD, ARRIVED, actor id)`, state 6; 7: speed += 300 × delta, y += speed × delta, done → `send_to_actor_id(DAD, UFO_LEFT, 0)`, delete; C26 | – | – | – | – |
| C24 | `80802188` (UFO's draw) | spin block | `set_distance_fade` (`func_80101970`); rotation (x, spin yaw, z); `set_pre_draw_hook(standard_pre_draw, actor)`; `draw_model(position, rotation, scale, func_801018D8, model_of(marker))` | – | – | – | – |
| C25 | `80802218` (spin) | spin block | speed := `approach(speed, target, delta × 15)`; yaw += speed × delta | – | – | – | – |
| C26 | `80802284` (hum) | – | `model_centre`; `update_loop_sound(centre, state ≠ 1, ROM)` | – | – | – | the result |
| C27 | `808022CC` (take off) | state, speed, timer, spin | state 7, speed 100, timer 5, target 100, speed 10 | – | – | – | – |
| C28 | `80802330` (glow's first update) | timer | timer := 0.85 | – | – | – | – |
| C29 | `80802340` (glow's update) | position, scale, timer, local word 3 | `drawn_point(partner, 4)` into the position; 1: timer, `set_scale(remap_cosine_eased(timer, 0, 0.85, 0.2, 0.08))`, done → state 2, timer 2.5; 2: word 3 += 800 × delta, `set_scale(cos_degrees(word 3) × 0.08 + 0.2)`, timer → state 3, `start_fade_out_and_delete` (falls into 3: nothing) | the point is written only when found (D4) | states 1..3 | – | – |
| C30 | `8080000C_chalienbeam` (first update) | local start, end, position, timer, shadow mode | start := position; y += 600; end := position; timer 3; shadow mode 2; `set_alpha_and_stop_fade(0xC0)` | the copy's extra argument [D] | – | – | – |
| C31 | `80800088_chalienbeam` (update) | position, timer | 1: done := timer; `lerp(position, end, start, remap_cosine_eased(timer, 0, 3, 1, 0))`; done → state 2 | – | – | – | – |
| C32 | `80800110_chalienbeam` (message) | state | `DISMISS` → `start_fade_out_and_delete` [D: called without the actor, the register holds it], state 3 → 1; others 0 | – | – | – | – |
| C33 | `8080015C_chalienbeam` (draw) | yaw | yaw := the camera rotation's y; `set_standard_draw` | – | – | – | – |

Exceptions: none to O6/O7. **O9**: C2 (the yaw to `i16`), C10b/C10c (the
two conversions to integers per frame). Random: C10a (`next_unit`).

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

`ShotPhase` and the F-S functions are 5c-5's (`actors::npc::dialog_shot`).

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chaliendad_entrypoint_0` | `dad::dad_info` (with `dad_entry`) | ported | C1 | fixed |
| F2 | `chaliendad_entrypoint_2` | `ufo::ufo_info` (the UFO's descriptor; Q-5c2-2) | ported | C1 | fixed |
| F3 | `chaliendad_entrypoint_1` | `glow::glow_info` (the glow's descriptor; Q-5c2-2) | ported | C1 | fixed |
| F4 | `80800024` | `dad::first_update` | ported | C2 | fixed |
| F5 | `808000AC` | `dad::update` (split by state into private `step_*` helpers, §7) | ported | C3 | fixed |
| F6 | `808008C8` | `dad::on_remove` | ported | C4 | fixed |
| F7 | `80800918` | `dad::draw` | ported | C5 | fixed |
| F8 | `80800A54` | `dad::on_message` | ported | C6 | fixed |
| F9 | `80800F28` | `dad::activate` | ported | C7 | preferred |
| F10 | `80801110` | `dad::dialog_ended(world, actor, dialog: i32, answer: i32)` | ported | C8 | fixed |
| F11 | `80801220` | `dad::dialog_step(world, actor, dialog: i32, answer: i32)` | ported | C9b | preferred |
| F12 | `808012AC` | `dad::update_blink` | ported | C9 | preferred |
| F13 | `80801324` | `dad::set_expression_mode(world, actor, mode: i16)` | ported | C11 | preferred |
| F14 | `8080142C` | `dad::blink` | ported | C10a | preferred |
| F15 | `8080152C` | `dad::open_eyes` | ported | C10b | preferred |
| F16 | `80801868` | `dad::close_eyes` | ported | C10c | preferred |
| F17 | `80801B9C` | `dad::approach` | ported | C18 | preferred |
| F18 | `80801BD4` | `dad::step_out_of_ufo` (pub: the UFO calls it) | ported | C15 | preferred |
| F19 | `80801C60` | `dad::end_shot` → F-S1 | merged | C17 | fixed |
| F20 | `80801C9C` | `dad::frame_for_dialog` → F-S2 | merged | C12 | fixed |
| F21 | `80801D40` | `dad::start_node_shot(world, actor, node, flags, speaker)` → F-S3 | merged (Q-5c2-1) | C13 | fixed |
| F22 | `80801254` | `dad::answer_dialog_shot` → F-S5 | merged | C16 | fixed |
| F23 | `80801DD0` | `dad::kids_saved(world) -> i32` | ported | C14 | preferred |
| F24 | `80801E28` | `dad::acquire_expression` | ported | C19 | preferred |
| F25 | `80801E80` | `dad::release_expression` | ported | C20 | preferred |
| F26 | `80801EB4` | `ufo::first_update` | ported | C21 | fixed |
| F27 | `80801F98` | `ufo::alternative_update` | ported | C22 | fixed |
| F28 | `80802058` | `ufo::update` | ported | C23 | fixed |
| F29 | `80802188` | `ufo::draw` | ported | C24 | fixed |
| F30 | `80802218` | `ufo::spin` | ported | C25 | preferred |
| F31 | `80802284` | `ufo::hum` | ported | C26 | preferred |
| F32 | `808022CC` | `ufo::take_off` (pub: the dad calls it) | ported | C27 | preferred |
| F33 | `80802330` | `glow::first_update` | ported | C28 | fixed |
| F34 | `80802340` | `glow::update` | ported | C29 | fixed |
| F35 | `chalienbeam_entrypoint_0` | `beam::beam_info` | ported | C1 | fixed |
| F36 | `8080000C_chalienbeam` | `beam::first_update` | ported | C30 | fixed |
| F37 | `80800088_chalienbeam` | `beam::update` | ported | C31 | fixed |
| F38 | `80800110_chalienbeam` | `beam::on_message` | ported | C32 | fixed |
| F39 | `8080015C_chalienbeam` | `beam::draw` | ported | C33 | fixed |

39 originals, 39 entry points; F19 to F22 are thin wrappers over 5c-5's
`dialog_shot` (read the phase from word 1, call, write back).

Bundles: `AlienDadWorld`, `UfoWorld`, `GlowWorld`, `BeamWorld` over
`ActorWorld`, `ContentWorld`, `ProgressWorld`, `CutsceneWorld`,
`PlayerWorld` (entrance), `ManagerWorld`, `CollectiblesWorld` (5a-5),
`DialogWorld`, `ApproachWorld`, `ExpressionWorld`, `ShadowWorld`,
`DeflectWorld`, `PathWorld`, `DialogShotWorld`, `SoundWorld`,
`RenderWorld`, `EngineWorld`, 5a-2's `SpellWorld` (life force),
`FrameworkWorld` (spawns, `defer_message`).

## 6. The cut

`alien_family/dad.rs` (F1, F4 to F25), `ufo.rs` (F2, F26 to F32),
`glow.rs` (F3, F33, F34), `beam.rs` (F35 to F39); `alien_family/mod.rs`
holds `AlienFamilyData` and the actor ids (shared with `kids.rs`).

## 7. Idioms

- C3 (270 lines): `update` reads the state and calls one private helper
  per state group (`step_arrival` 2..5, `step_thaw` 7, 8, 11,
  `step_leave` 12..14) and the common tail; the order of calls is kept.
- The block's `kids` are `Option<MarkerId>`: the C stores the marker
  pointer or NULL; `send_to_marker` with none is the original's NULL
  send (stage F answers 0 for none: checked against `func_8010114C`).
- The blink's fields: read into locals through D2's placeholder views,
  stored back once (K5).

## 8. Names (ids N)

N1 actor ids: `ALIEN_KIDS` (0x456..0x458), `ICE_BLOCK` (0x459), `ALIEN_DAD`
(0x45A), `UFO` (0x45B), `BEAM` (0x466), `GLOW` (0x467) in
`alien_family::ids`. N2 flags: `KID_SAVED` (0x372..0x374), `DAD_MET`
(0x375), `DAD_THAWED` (0x376), `DAD_ENTRY` (0xB6). N3 the cutscene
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

1. Answer Q-5c2-2 by swapping the mapping's targets of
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
