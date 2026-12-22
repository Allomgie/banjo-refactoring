# Plan: `actors::bosses::weldar` (from `ch/weldarboss.c` (Weldar's part; the torch light's is in `weldar_parts.md`); Weldar; decomp revision dd255b2)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-7 (2026-12-22):** headings, §2 names and the wave-4 items aligned to main (beda6cd); the changes, the items still missing on main and the open points are in `claude-workspace/wave5/coord/plancheck/PC_5b-7.md`. Rule 19a: callees whose port item fits `ActorWorld` are called directly; the others are methods of the unit's narrow services trait with the port item's name and signature (no stand-in traits, no `workers/p5` crate).

> **PROGRESS NOTE (group planner 5b-7; a resumed run starts here)**
>
> - **State (2026-11-21): done.** The three plans are written, the
>   scratch crate declares all 136 functions (`cover.sh`) and passes
>   `cargo check` without warnings; the group report is the last section
>   of this plan. Nothing is next.
> - **The cut (136 functions, 4,641 lines of C):**
>
> | Unit (plan) | Rust files | From | Functions |
> |---|---|---|---:|
> | `weldar.md` (this plan) | `weldar/mod.rs`, `weldar/floor.rs` | `ch/weldarboss.c`: Weldar (0x465) | 46 |
> | `weldar_parts.md` | `weldar/{torch_light, fireball, fuse_box, doors, head}.rs` | `ch/weldarboss.c` (the torch light 0x468), `weldarboss/{fireball,fusebox,doors}.c`, `ch/weldarhead.c` | 41 |
> | `old_king_coal.md` | `old_king_coal/mod.rs`, `old_king_coal/pieces.rs` | `ch/boiler/boss.c` (0x118 and its pieces) | 49 |
>
> - **C read in full:** all six TUs (`weldarboss.c` twice,
>   `weldarboss/{doors,fireball,fusebox}.c`, `weldarhead.c`,
>   `boiler/boss.c`), and the callees' definitions where a plan was thin
>   (`func_80100120`, `func_800D731C`, `func_800DBE60`, `func_800F6590`,
>   `func_800F8150`).
> - **Documents read:** the three briefs; `STAGE_F_RECORD.md`; 5-0's
>   `INTERFACE.md`; `QUESTIONS_W4_W5.md` (the rows of the group);
>   `ARCHITECTURE.md` §4.3, §4.12–§4.14 and the decision log;
>   `PORTING_GUIDE.md` §3, §6–§8; `VERIFICATION.md` §3–§4;
>   `REVIEW_CRITERIA.md` §4–§5; the sibling plans 5b-4 `hag1.md`, 5b-5
>   `klungo.md` §0, 5b-6 `dragon_brothers.md`, `terry_parts.md`; 5a-1
>   `door.md` (the library's functions); 5c-6 `sub_game.md` §5; 4d
>   `l6/furnace_fire.md`; the callees' rows in the wave-4 and wave-5
>   plans (`tools/lookup.txt`).
> - **Tools** (`workers/p5/g5b7/tools`, run as `wsl.exe -d ubuntu --
>   bash -l workers/p5/g5b7/tools/<script>`
>   from PowerShell): `c.sh '<regex>'` (grep the six TUs), `g.sh '<regex>'
>   <files>` (grep the workspace), `lookup.sh` → `lookup.txt` (the
>   callees' rows in the plans), `kit.sh`, `def.sh <func>` (a core
>   function's definition), `fns.sh` (the function names per TU),
>   `okc.sh`, `okc2.sh` (Old King Coal's callees in the plans),
>   `cover.sh`, `check.sh`, `check2.sh` (a fresh check).
> - **Answers applied (2026-12-12):** the catalog's answers
>   (`wave5/QUESTIONS_W5.md`) for all twelve ids Q-5b7-1..12, in this
>   plan and the unit plans, and where they touch the group P1-03's
>   message table, P1-11's spawn guard and P4-01 (`enable_timer`); the
>   scratch crate follows. **Open:** nothing of the group's own; waiting
>   on others: stage F's neutral accessors (P1-17), the owners' names for
>   the (P) demands (4a, 4b, 4c, 4d: P2-28), 0x3B3's owner (P4-04).

## 0. For the whole group (read with every plan of 5b-7)

### 0.1 The pattern

Two boss fights of 5-0's **bosses** family, with their arena kinds.
**Weldar** (0x465, Grunty Industries) is one kind with a 50-state fight
in three phases: he sucks the player in and blows him out, spits
**fireballs** (0x124), drops the **nuts and bolts** minions (0x43E to
0x440, 5b's enemies), jumps and lands, and finally electrifies the
floor's cell borders. A **torch light** (0x468) rides his welding torch.
The arena has two **doors** (0x431 the entry, 0x341 the big door), two
**fuse boxes** (0x345 and 0x3AE) and the **falling fuses** (0x46A) that
end the fight. The **head** (0x146, `weldarhead.c`) is Weldar's head
after the fight: a talking prop that hosts the sub game and spawns a
shock pad. **Old King Coal** (0x118, the boiler plant) fights with the
**furnace** (0x321, 4d's core kind `furnace_fire`) and loses his three
**pieces** (0x223 to 0x225: left arm, right arm, head), which are kinds
of his TU.

- **Modules** (K2): the mapping's, one file each; Weldar's kind keeps
  its floor in a child file `weldar/floor.rs` (this plan, §6). Child
  items `pub(super)` where the parent calls them (p).
- **Data blocks:** Weldar's block 0 is `Weldar` (0xB8 bytes), the torch
  light's `TorchLight` (0x10), the head's `Head` (0x30 with 5c-6's
  `SubGame` embedded), Old King Coal's `OldKingCoal` (0x80) and block 1
  the expression (R-view); the doors keep 5a-1's door block. All by the
  descriptors' block sizes (R-zero). Views do not overlap (checked by
  offset).
- **Local blocks:** the fireball keeps `Motion` with O3 views (5b-3's
  pattern: target, velocity, the light id). Old King Coal's local words
  4 and 5 are an own struct (R-local, `OldKingCoalLocal`); the fuse box
  B keeps its marker point in an own struct; the others use none.
- **Cross-kind access** goes through the partner (5-0 Q-5-5): the torch
  light and the fireball keep Weldar at +0x3C; Weldar keeps the torch
  through `kit::link` (block +0x30) and reads its `TorchLight`
  (R-other); Old King Coal keeps the furnace at +0x3C; the pieces write
  Old King Coal's marker (`old_king_coal.md`).
- **States** are `AnimationIndex` constants (`state::…`); every `match`
  on a state ends with `_ => {}`.
- **Descriptors** (each plan's §6.1): 5-0's slots with 5b-2's standard
  values (spawn `construct_from_argument`, handlers
  `HandlersRef::DAMAGEABLE` (main's `subsystems::combat`, getter `func_80108ED0`), draw `set_standard_draw`
  `func_80101870` or `draw_with_message_setup` `func_801018A4`, the
  empty hook `do_nothing`, the alternative update `follow_path`, no draw
  `draw_nothing` `func_8010A730`).
- **Messages** are `Message` constants (§0.4); a hook replies 1 when
  handled, 0 otherwise, unless a row says.
- **Bundles** (K3, rule 19a): `WeldarServices: ActorWorld` (narrow, the
  callees outside `ActorWorld`) with the blanket bundle `WeldarWorld` for
  the modules of Weldar (the two door kinds add 5a-1's `DoorWorld`, as
  `lobby_door`'s services do); `OldKingCoalServices: ActorWorld` with
  `OldKingCoalWorld` for `old_king_coal`. No group base trait, no
  `bundle!`/`hooks!` macros (plan check 5b-7).
- **Data** (K6): `WeldarContent`, `OldKingCoalContent` in
  `Content::bosses` (main's `bt-game-content` `state.rs` `Bosses`, empty: each unit adds its field), with the ROM tables in
  `WeldarData`, `OldKingCoalData` (the descriptors, animation tables,
  sound and particle descriptions, the speed curves, the debris point,
  the light colours, the attack-time pairs). Code literals (actor ids,
  text ids, flags, shots, states, thresholds) are named constants of
  their unit.
- **Handles** of other actors are `Option<MarkerId>` (5b-4 §0.1); a
  player is a `PlayerSlot` (4c), "none" `Option<PlayerSlot>` where the
  C keeps -1.

### 0.2 Flag views and fields this group names or needs (R-bit, L1)

| Where | Bits / bytes | View | Owner | Readers / writers in the group |
|---|---|---|---|---|
| actor +0x3C | – | the partner (Q-5-5) | 5-0 | torch light, fireball → Weldar; Old King Coal → furnace; the minion drop gets Weldar's marker by message |
| actor +0x38 | – | `scale` | stage F | Weldar (shadow, debris), head (pad's scale), Old King Coal |
| actor +0x48, +0x44 | – | yaw, pitch | stage F | all; the torch light's pitch and yaw from Weldar's bones |
| actor +0x50, +0x54 | – | `target_pitch` (the fireball's spin), `target_yaw` | 4a g1 | fireball; Weldar, Old King Coal (turning) |
| actor +0x58 | – | `timer` (T25) | 5-0 | Weldar, Old King Coal, falling fuse |
| actor +0x5E | byte | main's `Actor::health[2]` (the field `health: [u8; 3]` at +0x5C); Old King Coal's private view `health` (Q-5b7-2, as Q-5b6-2) | 4a's flag table | Old King Coal |
| lifecycle +0x64 | 16 | `visible` | 4a g3 | Weldar (hidden until the walk in, hidden by the debris model 0x86F), torch light (visible in states 2 to 4), Old King Coal |
| territory +0x70 | 15..10 | the state (`TerritoryFlags::kind_state`) | F | every kind |
| | 0 | the positional sound's argument (`TerritoryFlags::sounds_are_positional`) | 4a g1 | Weldar (loop sounds) |
| presentation +0x78 | 7..6 | main's `PresentationFlags::light_mode` / `set_light_mode` (Weldar stores 1; Q-5b7-2) | 4a's flag table | Weldar (retry, cutscene, state 4) |
| activity +0x7C | 12 | `ActivityFlags::drawn_this_frame()` | stage F | Weldar (the suction test, the torch's follow in the draw) |
| marker +0x1A | 15..5 | the attacker's slot, `Marker::player()` (Q-5b4-5) | 4b g2 | Weldar (`STRUCK`) |
| marker +0x24 | 31..22 | the marker's kind (`MarkerPacked::kind`) | F | Weldar (`STRUCK`: players only) |
| marker +0x28 | 13..11 | `MarkerPacked::marker_bit_13`, `marker_bit_12` (main) and `marker_bit_11` / `set_marker_bit_11` (missing on main, PC_5b-7 M3; D-W5-74): Old King Coal's three pieces present (Q-5b7-2) | 4a's flag table | Old King Coal, the pieces |
| marker +0x18 | 4..1 | bits 4..1 of the word, i.e. of the low halfword at +0x1A (main's `Marker::actor_slot`, whose bits 4..0 are not the actor index; not `contact_kind`, which is word bits 20..17): D-W5-72's core accessor `Marker::hit_test_parts` / `set_hit_test_parts`, missing on main (added by 5b-4's `lamps` or `old_king_coal`, whichever comes first; PC_5b-7 M4, D-W5-74), used as a mask | 4a's flag table | the pieces (`old_king_coal.md`) |

No other `unknown_<offset>` byte of `Actor` is touched (L1; checked
against the six TUs' offsets).

### 0.3 Demand of the group (R-up)

| Item | Original | Owner | Planned as | Units |
|---|---|---|---|---|
| G1 | the fields of §0.2 formerly unnamed | 4a's flag table (P1-17; wave-4 change) | neutral accessors by position, private views by use (Q-5b7-2) | weldar, old_king_coal |
| G2 | `func_800F4AF4`, `func_800F4B20` | 4c (facade row "–") | main: `subsystems::camera::player_control::{force_camera, clear_forced_camera}` (they take the player's region tracker and control); services methods `force_camera(player: PlayerSlot, mode: u8)`, `clear_forced_camera(player: PlayerSlot)` (the names the player states' local traits use) | weldar |
| G3 | `_chelectricfence_entrypoint_1` | 4d (`electric_sparks`, 5-0 row) | main: `subsystems::effects::electric_sparks::electric_zap(world, actor, position: &Vec3)` (bound `ElectricSparkBounds`); services method `electric_zap(actor, position)` as `ElectricFenceServices` has it | weldar |
| G4 | `_glid_entrypoint_0` with a vertex callback | 4d L6 / `bt_render::model::mesh_groups` | D-W5-27 (main has closed kernels, no `MeshVisitor`): a new copyable variant of `world::mesh_fx::MeshKernel` carrying the floor's alpha, run by `ModelRenderWorld::run_mesh_kernel(groups, mesh, kernel)` over the groups of `SceneWorld::map_layer_mesh_groups` (as D-W5-72's `AddPositionY`); the variant is missing on main (PC_5b-7 M6), the unit adds it | weldar (floor) |
| G5 | `func_800D731C`, `func_800DBE60` (the model's animated-texture slot and its frame) | 4a g1 / `bt_render` (4b-1 `manager.md` lists the first) | main: `ModelWorld::texture_slot_of(id: u16) -> u8` (0 for none); services method `set_texture_frame(slot: u8, entry: i32, frame: i32)` as `FireTorchServices` has it | weldar |
| G6 | `func_80100120` (run the kind's first update now), `func_800F8150` (4c `set_shown`, [D]: the second argument passes in its register) | 4a g2, 4c-5 | main: `framework::manager::run_first_update` (bound `ResourceWorld`), services method `run_first_update(actor: ActorIndex)` as `SwitchServices` has it; the appearance model's `set_shown(shown: i32)`, services method `set_player_shown(player: PlayerSlot, shown: i32)` (the first-person viewmodel's local trait's name) | weldar |
| G7 | `_chboilerid_entrypoint_5`, `_6` | 4d L6 `furnace_fire.md` F13, F14 | main: `world::mesh_fx::furnace_fire::{cool_furnace, heat_furnace}` (bound `FurnaceEnv`); services methods `cool_furnace(furnace: ActorIndex)`, `heat_furnace(furnace: ActorIndex, duration: f32)` | old_king_coal |
| G8 | `_subaddieskeleton_entrypoint_3`, `_dbmorph_entrypoint_3`, `_4`, `func_800AE0E8`, `_plcamera_entrypoint_10`, `_capod_entrypoint_6`, `_chexploder_entrypoint_12`, `_gcdialogcamera_entrypoint_4`, `_5` | 4a kit, 4b, 4d L1/L3/L5 | main (no stand-in traits): `kit::skeleton::drawn_point_or_position` (direct; `ActorWorld + EngineWorld`); `ModelRenderWorld::apply_morph_weights`, `transform_morphed_vertices`, `bone_matrix_count`; `player_camera::player_dynamic_mode`; `pod::main_start_node_camera` (with `PodFlags`); `exploder::api::set_exploder_radius`; `dialog::camera::set_shot_position`, `set_shot_direction`: services methods by those names and signatures | old_king_coal |

The units' other services are existing items of their owners, called
directly where the bound fits `ActorWorld`, else as services methods
with the item's name and signature (rule 19a): 4a's `kit::link`,
`kit::find`, `kit::audio`, `kit::skeleton`, `kit::marker`, `kit::talk`,
`kit::util` (`_subaddieDll_entrypoint_7`, the shake), the expression,
`DeferredCalls::push` with `spawn_bouncing` (`chbaddiesetup` 5 and 10),
`spawn_at_point`, `defer_message`, `set_ignored_hit_sources` and
`heed_hit_sources` (`func_80109EEC`, `_EF4`), the animation and turn
functions, player sense (`yaw_to_player_of`, `predicted_position`,
`first_player_outside_transformations`, `nearest_player_in_cone`,
`noticeable_player_within_circle`); 4b's flags, music, timers, HUD
counter (`func_800D2498`), shakes (`acquire_shake`, `set_defaults`,
`set_amplitude`, `ramp`, `start_shake`), the camera controller
(`dynamic`) and components (`set_sway_reference`), the scene's map
layer and map mesh (`func_800BF744`, `func_800BEA88`), the dialog
(`func_800C064C`, `func_800C067C`), the lights (`allocate`,
`set_enabled`, `set_radii_pair`, `set_position`, `set_color`), paths;
4c's player API (`api_main_player.md`, `send_interrupt`,
`send_interrupt_at`, `hit`, `hit_from_marker`, `push_out_of_cylinder`,
`place`, `move_to`, `set_control_lock`, `force_state`,
`recall_clockwork_kazooie`, the drone's walk); 4d's pod camera (L1
`main_enter_pod_with_node_camera`, `main_release_pod`), player camera
(`snap_player_camera`, `_plcamera_entrypoint_9`), cutscene director,
front end (the replay entries), intro text, exploders (L5), shadow
(`chbadshad`), deflect (`keep_out_of_cylinder`); 5a-1's door library;
5a-5's jiggy (`func_800D1000`); 5c-6's sub game; `bt_core`'s maths,
time, `Rng` and waves (`_mlwave`); `bt_input`'s rumble; `bt_render`'s
particles.

### 0.4 Messages the group reads or sends (P2-18: the senders' names; P1-01, P1-03)

| Id | Name | Owner | Readers (r) / senders (s) |
|---|---|---|---|
| 0x05 | `Message::TARGET_DETONATE` (the catalogue's; D-W5-73, PC-5b7-1: `BLOW` dropped) | catalogue | Weldar (s to fuse box A), the falling fuse (s to fuse box B), the fuse boxes (r) (Q-5b7-1) |
| 0x07, 0x08 | `door::messages::OPEN`, `door::messages::CLOSE` (5a-1's module constants, P1-03; `door::OPEN` is the door's state) | 5a-1 (`door`) | Weldar (s to 0x431, 0x341), Old King Coal (s `OPEN` to 0x46D) |
| 0x07 | the module constant `weldar::messages::FUSES_OUT` (P1-03) | this group | fuse box B (s to Weldar), Weldar (r: the fuses are out) (Q-5b7-1) |
| 0x0A | no global name (P1-01, P1-03): the module constant `weldar::messages::START_FALLING` | this group | Weldar (s to the falling fuses), the falling fuse (r: start) (Q-5b7-1) |
| 0x0A | to the cable spark 0x33D (5d-2's `CABLE_SPARK`): 5a-2's `mumbo_pad::messages::MUMBO_CAST`, the meaning the cable spark reads (5d-2 `cable_spark.md` C5; P1-01: the receiver of that meaning imports the sender's constant) | 5a-2 | fuse box A (s to 0x33D) (Q-5b7-1, Q-5b7-8) |
| 0x0B | `SHOT_END` | 5a-1 | Weldar, the head, Old King Coal (r; replies 4 or 3) |
| 0x1F | `PRE_DRAW` (W4) | 4a g1 | fireball, Old King Coal |
| 0x2C | `OWNER_GONE` (4d T3, W4), global (P1-03: 5b-7 uses it) | 4d | Weldar (s to a player's egg that hits him while he sucks) |
| 0x2E | `DIALOG_ENDED` | 4a g3 | Weldar, the head, Old King Coal |
| 0x32 | `PLAYER_NOTICE` | 4a g3 | the head, Old King Coal |
| 0x3D | `AFTER_LOOP` | 4a g2 | Weldar, the head, Old King Coal |
| 0x3F, 0x40 | `STRUCK`, `SHOT` | 4a g3 | Weldar, fireball, Old King Coal |
| 0x4F | `DISMISS` (W4, P1-03) | 4d L9 | fuse box B (s to 0x3B3, 5d-1's big fan, `ch/factory/prop.c`; D7) |
| 0x52 | `Message::DIALOG_AIM_YOURSELF` (the catalogue's name) | 4d L3 | the head, Old King Coal |
| 0x57 | `Message::DIALOG_FRAME_SHOT` (the catalogue's name) | 5c-5 | the head, Old King Coal |
| 0x8D | `ASK_EXPLOSION_CENTRE` (4d L5's exploder, global; the question to the source for the explosion centre; the argument is the model id; a reply above 0 leaves the centre in the reply vector; round 2's D1; W4's `ASK_MODEL` renamed, W-22; main still has `Message::ASK_MODEL`: the rename is 5b-4's unit's, D-W5-71, or this unit's if it comes first) | 4d | Weldar (replies a point) |
| 0x8E | `nuts_and_bolts::messages::LAUNCHED` (D-W5-70: the receiver's module constant, added by 5b-2's shovel unit; Weldar is the sender and imports it; the first of the two units adds it; D-W5-74, PC-5b7-2) | 5b-2 | Weldar (s to the dropped minion, with his marker) |
| 0x90 | `EXPLODED` (W4) | 4d L5 | Weldar, fuse boxes, Old King Coal |
| 0x95 | `ACTIVATED` | existing | Weldar, torch light, the big door, Old King Coal |
| 0x96 | `PLAYER_DIED` (4d S5, W4; P1-03) | 4d S5 | Weldar, Old King Coal |
| 0x9F | `Message::PARTY_DEFEATED` (missing on main; 5b-4's unit adds it, D-W5-71, or the first user) | 5b-4 (Q-5b4-1) | Weldar, Old King Coal |

### 0.5 The group's questions

- **Q-5b7-1 (against 5-0's message table, P2-18; joins Q-5b5-1).
  Message ids with a second meaning, and one without a name.** 0x05 is
  sent and read only inside the group (a fuse box blows): own,
  provisional `BLOW`. 0x07 (`OPEN`, 5a-1) is also what fuse box B sends
  Weldar when it blows (he answers with the end of the fight). 0x0A
  (`CAST`, 5b-4) starts the falling fuses here, and fuse box A sends it
  to kind 0x33D (outside the group; `ch/powerhut.c` sends the same).
  0x2C (`OWNER_GONE`, 4d T3) goes to a player's egg. Options as
  Q-5b5-1: (a) one name per id, chosen by the author; (b) a private
  alias per meaning next to the shared name. Recommendation (b) until
  (a) is settled; planned so (`group::messages`: `FUSES_OUT` = 0x07,
  `START_FALLING` = 0x0A as private aliases).
  **Answered (2026-12-12, P1-01):** P1-01's rule 2: the private aliases
  become module constants for good, `weldar::messages::{BLOW,
  FUSES_OUT, START_FALLING}` (0x05, 0x07, 0x0A), declared by Weldar's
  module; `OWNER_GONE` stays 0x2C's global name; fuse box A's 0x0A to
  the cable spark 0x33D uses the meaning the cable spark reads, 5a-2's
  `mumbo_pad::messages::MUMBO_CAST` (§0.4).
  (Plan check 5b-7: for 0x05 the catalogue's `Message::TARGET_DETONATE`
  replaces `BLOW`, D-W5-73, PC-5b7-1 in §11.)
- **Q-5b7-2 (L1, against stage F, 4a g1, 4b g2; joins Q-5b6-2 and
  Q-5b4-5). Fields without a name:** actor +0x5E (Old King Coal's
  health), presentation +0x78 bits 7..6 (Weldar stores 1 there at the
  retry, in the cutscene and when the big door closes), marker +0x28
  bits 13..11 (Old King Coal's pieces present; the pieces clear them)
  and marker +0x18 bits 4..1 used as a mask by the pieces.
  Recommendation: the owners name them; planned as neutral accessors with
  the offsets in their doc.
  **Answered (2026-12-12, P1-17):** one neutral accessor per field or
  bit range, named by position in 4a's flag table (all four are in
  P1-17's merged list); the kinds wrap private views.
- **Q-5b7-3 (demand against 4a g1/g2, 4b-1 and 4c). Callees without a
  planned name** (G5, G6): the model's animated-texture slot and frame
  setter, "run the first update now" (`func_80100120`), and 4c's
  `func_800F8150` (a facade of `set_shown` whose second argument the C
  passes through the register: [D]). Recommendation: the owners' names;
  planned as provisional methods of the stand-in traits.
  **Answered (2026-12-12, P2-28):** as planned: the names go into the
  owners' blocks as (P) (wave-4 change, part A's work item); the
  owners' names win.
- **Q-5b7-4 ([D] for the porter). K&R functions without `return` whose
  callers do not read a result, and calls with extra arguments**: the
  plans' rows mark them [D]; the port returns nothing where no caller
  reads (O6) and passes what the callee reads. The porter checks each
  against the assembly (VERIFICATION §3) and states it in DEVIATIONS
  where a register value is passed on.
  **Answered (2026-12-12, P2-10):** as planned, [D]: the porter reads
  the assembly in `oracle_build/us`; a missing return returns the
  callee's result; float bit patterns become `f32`; extra arguments a
  callee does not declare are dropped.
- **Q-5b7-5 (REVIEW_CRITERIA §4.13, for the author). Bytes kept only
  for the oracle:** Weldar's block +0x38 (the position copied at the
  first update; nothing in the game reads it) and the zero points in
  `.bss` that nothing writes (Weldar's arena centre, the fireball's
  fallback point). Recommendation: the block field stays (it is part of
  the block's image the oracle compares); the `.bss` points become
  `Vec3::ZERO` constants with the symbol as a doc alias, since no store
  of the game reaches them. Planned so.
  **Answered (2026-12-12, P2-06):** as planned: the block field stays;
  the never-written `.bss` points become zero constants with the symbol
  as a doc alias.

The units' own questions continue the numbers: Q-5b7-6, -7 (this plan),
-8 onwards (`weldar_parts.md`, `old_king_coal.md`).

## 1. Summary

Weldar in his arena (0x465). He waits until the main player stands on
the floor near him in Banjo's form, closes the entry door, walks in,
turns, closes the big door and talks. The fight runs in **rounds** of
attacks (`attacks_left`: 5 or, with the floor electrified, 8): he turns
to the **target player** (the first player outside the transformation
mask 0x10000, else the main player), throws **fireballs** from his
mouth, then **sucks** (the players in a cone are pulled to his mouth; a
caught one is held, hidden, and spat out) and **blows**. A player's egg
that hits him while he sucks counts as a **hit** (health 6, the HUD
item 0xFD): phase 1 (states 7 to 17), phase 2 adds the dropped minions
(18 to 27), phase 3 the **jumps** (28 to 43: up, track the player,
fall, land with a shock wave). The last hit of phase 3 **electrifies the
floor** (the cells' borders shock the players) and the rounds start
again; the next end is the **dying** (45 to 47: the debris, the fuses).
The torch light follows his torch bone in the draw. This plan has the
kind, its states (`set_state` with 30 cases), the messages, the suction,
the jumps, the camera helpers and the floor.

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. `S` = the actor's state. All
calls of the block go through `func_80100094(actor, 0)` (the block
accessor, not repeated below).

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chweldarboss_entrypoint_0` | – | – | – | the descriptor (§6.1) |
| C2 | `func_80800018`; first update [K&R] | block, yaw, `visible`, presentation 7..6 | the director's flag test (`_glcutDll_19`, 0x8A) → delete; outside a cutscene: defeated (0x18C) → intro text off, delete; retry (0x174) and the main player present but not in transformation mask 1 → delete; the two marker points (0x154: 0x32 home, 0x33 player start); yaw towards home; the spawn copy; the link record cleared; `defer_message(0)` (the torch); `set_ignored_hit_sources(0x40)`; floor mode 1; map layer 3 off; the six mesh groups shown; health 6; caught and target -1; line timer 0.25; then: in a cutscene → home := position, S 0x33 (`start_animation`), presentation 1; retry → home := position, the player rests (`force_state` way 1), placed at the start, the drone walk, the camera snapped, S 6, the line 0x1356, the shot 0x11, `restore_music`, presentation 1; replay → S 2; else intro text on, `visible` off | – | each branch; flags and replay both ways |
| C3 | `func_808002BC`; on remove [K&R] | the three loop sounds | `kit::audio` loop release ×3 (torch, dying, suction) | – | – |
| C4 | `func_8080030C`; update [K&R] | many | the target player (C43); the HUD (C33); the target's position; the state's step (§6.2); then C13, C14, C15, C36, C40, C30; S 32 → `keep_out_of_cylinder` (radius 600) | – | every S of §6.2 and one other (`_ => {}`) |
| C5 | `func_808014CC`; message hook | many | §6.3 | – | each message of §6.3; default 0 |
| C6 | `func_80801944`; draw [K&R] | – | the model's animated-texture slot → the torch frame (+0x84); mesh groups 3..8 by `parts_shown`; dying → position saved, `kit::util` shake (0xF); the standard draw; position restored; `drawn_this_frame` → the torch light at bone 5, pitch 90 − and yaw of the angles from bone 5 to bone 6 | **Draws** | dying both ways; the torch present or not |
| C7 | `func_80801AA0`; many | many | `start_animation(S)`; C28 (the follow camera off); §6.2's entering cases; then, for the cases that say, C28 | – | each S of §6.2; 1, 6, 15, 20, 29..31, 33, 34, 36, 50 only store |
| C8 | `func_80801F30`; C5 (`DIALOG_ENDED`) [K&R] | `attacks_left` | by text: 0x1355, 0x1356 → retry flag set, unlock the replay entry 0x28, C42, S 7, music 7, map layer 1 off, every 0x3A7 below −2600 deleted (`kit::find` 2, 3); 0x135D → S 46; 0x135E → C34, line 0x135F, shot 0x1F; 0x135F → C42, S 8, C27; 0x1359 in S 15 → C42, S 18, 3 attacks; 0xCEB → answer > 0: restart (`_gcfrontend_11`), else `_10` | – | each text; others nothing |
| C9 | `func_80802100`; C5 (`SHOT_END`) | – | 0x1D: S 2 → S 3; else the torch and Weldar deleted, C42, flag 0x9C9, the cutscene (0x10F, 0x45); 0x12 → S 47; 0x39 → `shot_running` cleared; 0x29 → the shot 0x32, `messages::START_FALLING` (0x0A, Weldar's module constant, P1-01) to 0x46A | – | reply 4 for 0x1D, 0x12, 0x29; 3 otherwise |
| C10 | `func_80802214`; many | – | 0x1359 while 0x1358 is the open dialog → that dialog ended; `kit::talk` (speaker 0xB5) | – | [D] returns the kit's word; no caller reads it (O6: none) |
| C11 | `func_8080227C`; C5 (`AFTER_LOOP`) | partner of the spawned, link | 0: the torch light (0x468) at the position, linked, its partner; 1: the fireball (0x124) at the mouth, its target the target player predicted 0.8 s ahead, its partner; 2: a minion 0x43E + `next_int_in(0, 3)` at the mouth with the yaw, its first update run now, the reply vector := the target's position at height 0, `LAUNCHED` with Weldar's marker; the C writes through each spawn's result unchecked (`weldarboss.c`:1378, :1383, :1388): `None` panics "weldar: torch light spawn failed", "weldar: fireball spawn failed", "weldar: minion spawn failed", guards never hit (P1-11 as for Q-5b2-12, §9) | the yaw's conversion (2) | kinds 0..2, others nothing |
| C12 | `func_808023BC`; C14 | – | the linked torch → its guarded `set_state` (`torch_light` F6) | – | torch present or not |
| C13 | `func_808023F8`; C4 [K&R] | – | `visible` → the shadow at height 0, scale × remap of the height (0..3000 → 5..1.4) | – | – |
| C14 | `func_8080247C`; C4 [K&R] | torch loop sound | the torch present: by the animation (0x36F: on in two windows unless `torch_off`; 0x373: on at 0.53, off at 0.75; 0x372: on at 0.7; other: off) C12; the torch's intensity > 0 → on; the loop sound at the torch, its pitch by the intensity | – | each animation; the torch absent → nothing |
| C15 | `func_808026BC`; C4 [K&R] | health, `next_part` | the animation's events (0x371 the suction's sounds, dust, the shake on the stomp; 0x372, 0x375 C18 at 0.5 / 0.75; 0x3E7, 0x373 sounds; 0x373 at 0.6: health − 1 and the debris (0x86E) at the bone `next_part` + 7) | – | each animation; the frame parity both ways |
| C16 | `func_808029D8`; C20 | suction loop sound | a random distance 300..1000, its scale; a point ahead of the mouth; the suction particles; the loop sound | – | – |
| C17 | `func_80802ABC`; C15 | – | the stomp sound at the phase → shake and rumble | – | – |
| C18 | `func_80802B1C`; C4 (landing) | – | eight dust particles in a ring (random radii and heights), the sound, shake, rumble | – | – |
| C19 | `func_80802C9C`; C4 | – | the animation's timer through one of three speed curves (ROM) | – | curves 0..2; other → 0.0 |
| C20 | `func_80802D2C`; C4 (S 11, 22, 38) | `target_yaw`, caught | the countdown; the turn to the target (120/s); C16, C21; on frames with `drawn_this_frame`: the nearest player in the cone before the mouth (2300, 600) → C23; C24 → 1: S next, 2: return; the countdown ended → S timeout | – | C24's three answers; no player |
| C21 | `func_80802E80`; C4, C20, C22 [K&R] | – | C22 (all players); two `keep_out_of_cylinder` before him | – | – |
| C22 | `func_80802F14`; many [K&R] | – | each present slot 0..7, all or not interruptible or with a state → `push_out_of_cylinder` (600, −100, 300) | – | `all` both ways |
| C23 | `func_80803080`; C20 [K&R] | – | the player noticeable and not in a state of class 0xA → its position; the pull's strength by the distance; `move_to` the anchor pulled towards the mouth | – | – |
| C24 | `func_80803184`; C20 [K&R] | target, caught | none or not noticeable → 0; the player's reach meets the mouth (175): in mask 0x10000 → the interrupt 0x86, the target := the main player, C45, 2; else the swallow sound, rumble, caught := the player, 1; else 0 | – | the three answers (`SwallowResult`) |
| C25 | `func_808032A8`; C4 (S 16, 26, 42) | `holding` | holding: the caught player placed under the mouth; at 0.7 the spit: sound, `send_interrupt_at(0x92)` ahead 700, shown again, `holding` cleared | – | – |
| C26 | `func_80803378`; C7 | – | the hold time by health (1..6 → 0..3) | – | – |
| C27 | `func_808033D8`; many | – | 5 or, with the floor electrified, 8 | – | both |
| C28 | `func_8080340C`; C7 [K&R] | `follow_camera` | off → `force_camera(target, 0x14)`, on; C30 | – | [D] `s32` without `return`; no caller reads it (O6: none) |
| C29 | `func_80803460`; C7 | `follow_camera` | on → `clear_forced_camera(target)`, off | – | – |
| C30 | `func_808034A0`; C4, C28 [K&R] | – | on → the player camera's target 700 above him (`_plcamera_9`), the main camera's sway reference | – | – |
| C31 | `func_80803528`; C4 (S 30, 35) [K&R] | `landing_lock` | not locked, below 300, the target within 200 and on the floor (C39) → locked, `set_control_lock(2)` | – | – |
| C32 | `func_808035D0`; C4 | `landing_lock` | locked → unlock, the interrupt 0x5A, cleared | – | – |
| C33 | `func_8080367C`; C4 | – | S 7..44 → the HUD item 0xFD with health | – | the bounds |
| C34 | `func_808036C8`; C8 | floor | electrified, mode 2, fade 10, the wave (300, 300, 0.25), map layer 3 on | – | – |
| C35 | `func_8080373C`; C5, C7 | floor | mode 4, fade 2 | – | – |
| C36 | `func_80803770`; C4 | floor | §6.4 | the alpha's two conversions (in range) | modes 1..4 and one other |
| C37 | `func_808038F8`; C36 [K&R] | `shock_cooldown` | each present slot on the floor without a state: the cell (800) of its position, outside 50..750 → `hit(0xD)`, `electric_zap` 20 up, cooldown 2 | **the four float-to-int conversions** of the cells | [D] returns the count; no caller reads it (O6: none); inside and outside the border |
| C38 | `func_80803B48`; many | – | noticeable, stable, the height above the floor < 50 | – | [D] the parameter declared a pointer |
| C39 | `chweldarboss_entrypoint_2`; the mesh kernel | – | the floor's alpha (Weldar's `floor_alpha` low byte) into each vertex's alpha | – | G4 (Q-5b4-7) |
| C40 | `func_80803C18`; C4 | torch phase, torch frame | phase += 22·dt; the torch: off → frame 5; else remap of its intensity (0..1 → 4..0) + `fmod(phase, 2)` | **two float-to-int conversions** (in range unless the phase grows past 2^31 frames) | torch states |
| C41 | `func_80803CF0`; many [K&R] | `shot_running` | a shot running → `main_release_pod`, flags with 0x2000; `main_enter_pod_with_node_camera(marker, shot, flags)`; running | – | both |
| C42 | `func_80803D64`; many [K&R] | `shot_running` | running → cleared, `main_release_pod` | – | – |
| C43 | `func_80803D98`; C4 | – | the first player outside the mask 0x10000, else the main player | – | – |
| C44 | `func_80803DD8`; C5 (`SHOT`), C24 | – | S 11, 12 → S 14; 22, 23 → 25; 38, 39 → 41 | – | returns handled (O13) |
| C45 | `func_80803624`; C4 (S 45, 46) | dying loop sound | the loop sound at the position while `dying` | – | both |
| C46 | `func_80802FE4`; C4 (S 12, 23, 39) | `target_yaw` | the countdown (the plain one, `func_800D90A4`); the turn to the target (120/s); F21; at the end S next | – | – |

C24's interrupt 0x86 and C25's 0x92, C32's 0x5A are 4c's interrupt
ids: 0x92 and 0x5A are main's `InterruptId::DRAGGED_HURT` and
`SQUASHED_TO_LAST_HEALTH` (`state_machine/answers.rs`); 0x86 has no
player name on main (only the clockwork's own `DETONATE_NOW`), so the
unit adds one beside its answer (PC_5b-7 M8).

Exceptions: O6 at C10, C28, C37 (results no caller reads). No O7
exception. [D] rows: C10, C28, C37, C38 and the K&R definitions.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| data block 0 (0xB8) | game state | `Weldar` (T1) |
| `B_80804AE0` (16 bytes `.bss`, never written) | game state | `ARENA_CENTRE: Vec3 = Vec3::ZERO` (Q-5b7-5) |
| the descriptor, animation table, sound and particle descriptions, speed curves, the debris point `D_808048EC` | initialised data | the descriptor; `WeldarData` (T6) |

Offsets checked: home +0x00, player start +0x18, link +0x30, spawn copy
+0x38, mouth +0x44, bone 6 +0x50, vertical speed +0x5C, bytes
+0x60..+0x70, halfwords +0x72..+0x79, lines said +0x7A..+0x7F, torch
phase +0x80, torch frame +0x84, wave +0x88..+0xA3, shock cooldown +0xA4,
fade +0xA8, floor mode +0xAC, alpha +0xAE, loop sounds +0xB0..+0xB2,
line timer +0xB4.

## 4. Types

Files: `crates/bt-game-content/src/actors/bosses/weldar.rs` (or
`weldar/mod.rs`) and `weldar/floor.rs` (the planner's scratch
declarations under `workers/p5` no longer exist).

- **T1 `Weldar`** (`KindState`; fields and offsets in the file):
  `home`, `player_start` (`kit::marker`'s 0x18-byte poses,
  `kit::marker::FoundProp`), `torch: TrackedActor` (4a g3's `kit::link` record), `spawn_point`, `mouth`,
  `torch_tip`, `vertical_speed`, `holding`, `restore_music`,
  `floor_electrified`, `attacks_left`, `follow_camera`, `landing_lock`,
  `next_part`, `torch_off`, `parts_shown: [bool; 6]`, `dying`, `health`,
  `door_closed`, `shot_running`, `jumped`, `caught:
  Option<PlayerSlot>`, `target: PlayerSlot`, `said: LinesSaid`,
  `torch_phase`, `torch_frame`, `floor: Floor` (T3), `loops:
  [LoopSound; 3]`, `line_timer`. Fixed: fields and types; names (p).
  `Default` is the zeroed block (R-zero). The halfwords the C writes -1
  into (`caught`, `target`) are `Option` / the slot type at the door
  (O4: the C's -1 is `None`).
- **T2 `LinesSaid`** (six bools, the lines 0x1357, 0x1358, the first
  hit, 0x135A, 0x135B, 0x135C).
- **T3 `Floor`** (`floor.rs`): `wave: Wave` (bt_core's `_mlwave`
  record), `shock_cooldown`, `fade`, `mode: FloorMode`, `alpha: i16`.
- **T4 `FloorMode(i16)`** `OFF` 1, `FADE_IN` 2, `ON` 3, `FADE_OUT` 4
  (O2: a newtype, 0 is the zeroed block's).
- **T5 `SwallowResult`** `{ Missed, Caught, Interrupted }` (C24's 0, 1,
  2; O2: produced by C24 alone).
- **T6 `WeldarData`**, **T7 `WeldarContent`**.
- **T8 `PartKind(i32)`** `TORCH` 0, `FIREBALL` 1, `MINION` 2 (O1: it
  arrives as `AFTER_LOOP`'s argument, which Weldar queued himself);
  **T9 `SpeedCurve`** `{ Walk, Forward, Turn }` (C19's 0..2; O2:
  produced by the kind alone); **T10** the pod shot's flags are main's
  `subsystems::camera::pod::PodFlags` (0x2000 is its
  `LETTERBOX_IN_AT_ONCE`; the plan read it as "replace the running
  shot": the porter checks the meaning against the pod).
- Constants (p): `WELDAR_ID` 0x465, `TORCH_LIGHT_ID` 0x468,
  `FIREBALL_ID` 0x124, `MINION_FIRST` 0x43E, `ENTRY_DOOR_ID` 0x431,
  `BIG_DOOR_ID` 0x341, `FUSE_BOX_A_ID` 0x345, `FALLING_FUSE_ID` 0x46A,
  `PLATFORM_ID` 0x3A7 (deleted below −2600), the flags 0x174 (retry),
  0x18C (defeated), 0x6AD, 0x9C9, the text ids 0x1355..0x135F, 0x1366,
  0x18B9, 0xCEB, the shots, the HUD item 0xFD, the debris models 0x86E,
  0x86F, 0x870, `SUCK_MASK` 0x10000 (the transformation mask), the
  interrupts 0x86, 0x92, 0x5A, 0xD; `state::…` for S 1..50.

## 5. Functions (ids F…)

`<W>` is `WeldarWorld`. Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chweldarboss_entrypoint_0` | `weldar_info`, `weldar_entry` | ported | C1 |
| F2 | `func_80800018` | `first_update` | ported | C2 |
| F3 | `func_808002BC` | `on_remove` | ported | C3 |
| F4 | `func_8080030C` | `update` + §6.2's helpers | split (600 lines) | C4 |
| F5 | `func_808014CC` | `on_message` + §6.3's helpers | split (125) | C5 |
| F6 | `func_80801944` | `draw(world, actor, list)` | ported | C6 |
| F7 | `func_80801AA0` | `set_state` + `enter_state` helpers (§6.2) | split (150) | C7 |
| F8 | `func_80801F30` | `dialog_ended(world, actor, text, answer)` | ported | C8 |
| F9 | `func_80802100` | `shot_ended(world, actor, shot) -> i32` | ported (O13) | C9 |
| F10 | `func_80802214` | `say(world, actor, text, options)` | ported (O6) | C10 |
| F11 | `func_8080227C` | `spawn_part(world, actor, part: PartKind)` | ported | C11 |
| F12 | `func_808023BC` | `command_torch(world, actor, state)` | ported | C12 |
| F13 | `func_808023F8` | `cast_shadow` | ported | C13 |
| F14 | `func_8080247C` | `update_torch` | ported | C14 |
| F15 | `func_808026BC` | `animation_events` | ported | C15 |
| F16 | `func_808029D8` | `suction_effects` | ported | C16 |
| F17 | `func_80802ABC` | `stomp(world, actor, at: f32)` | ported | C17 |
| F18 | `func_80802B1C` | `landing_effects` | ported | C18 |
| F19 | `func_80802C9C` | `speed(world, actor, curve: SpeedCurve) -> f32` | ported | C19 |
| F20 | `func_80802D2C` | `suck(world, actor, caught_state, end_state)` | ported | C20 |
| F21 | `func_80802E80` | `blow_players_back` | ported | C21 |
| F22 | `func_80802F14` | `push_players_out(world, actor, all: bool)` | ported | C22 |
| F23 | `func_80803080` | `pull_player(world, actor, player)` | ported | C23 |
| F24 | `func_80803184` | `try_swallow(world, actor, Option<PlayerSlot>) -> SwallowResult` | ported | C24 |
| F25 | `func_808032A8` | `spit_player` | ported | C25 |
| F26 | `func_80803378` | `hold_time -> f32` | ported | C26 |
| F27 | `func_808033D8` | `attacks_per_round -> u8` | ported | C27 |
| F28 | `func_8080340C` | `follow_camera_on` | ported (O6) | C28 |
| F29 | `func_80803460` | `follow_camera_off` | ported | C29 |
| F30 | `func_808034A0` | `update_follow_camera` | ported | C30 |
| F31 | `func_80803528` | `lock_landing_player(world, actor, target: &Vec3)` | ported | C31 |
| F32 | `func_808035D0` | `release_landing_lock` | ported | C32 |
| F33 | `func_80803624` | `dying_sound` | ported | C45 |
| F34 | `func_8080367C` | `show_health` | ported | C33 |
| F35 | `func_808036C8` | `floor::electrify` | ported | C34 |
| F36 | `func_8080373C` | `floor::fade_out` | ported | C35 |
| F37 | `func_80803770` | `floor::update` | ported | C36 |
| F38 | `func_808038F8` | `floor::shock_players` | ported (O6) | C37 |
| F39 | `func_80803B48` | `on_floor(world, player) -> bool` | ported | C38 |
| F40 | `chweldarboss_entrypoint_2` | `floor::vertex_alpha` (the kernel) | ported (G4) | C39 |
| F41 | `func_80803C18` | `update_torch_frame` | ported | C40 |
| F42 | `func_80803CF0` | `start_shot(world, actor, shot, flags: PodFlags)` | ported | C41 |
| F43 | `func_80803D64` | `end_shot` | ported | C42 |
| F44 | `func_80803D98` | `target_player -> PlayerSlot` | ported | C43 |
| F45 | `func_80803DD8` | `hit_while_sucking -> bool` | ported (O13) | C44 |
| F46 | `func_80802FE4` | `blow(world, actor, next_state)` | ported | C46 |

46 originals: 43 ported, 3 split (F4, F5, F7).

## 6. The cut

### 6.1 The descriptor

| update | alt. | draw | remove | handlers | first update | spawn | message | blocks |
|---|---|---|---|---|---|---|---|---|
| F4 | `follow_path` | F6 | F3 | `HandlersRef::DAMAGEABLE` | F2 | std | F5 | block 0 `Weldar` |

### 6.2 The update (F4) and the set-state (F7)

`update` (F4): the target player (F44), the HUD (F34), the target's
position; then the state's step in four helpers, each a `match` ending
in `_ => {}`, in the C's order of cases:

- `approach_states` (S 1 to 5): 1 the main player within 7000 on the
  floor in transformation mask 1 → S 2; 2 the entry door closed once;
  3 walk (curve 0 × 500), the line 0x1366 when the line timer ends, at
  home within 200 → S 4; 4 → S 5 at the animation's end; 5 flag 0x6AD
  clear → the line 0x1355, S 6.
- `round_states` (S 7 to 27, the two phases on the ground): 7 to the
  arena centre (curves 1 × 700, 2 × 100) and at the end S 8 with the
  round's attacks; 8 and 18 turn to the target (curve 2) until facing
  within 10 at the animation's end; 9 the fireball (`AFTER_LOOP` 1 at
  0.3) and the attacks count; 19 the minion (`AFTER_LOOP` 2, the sound
  at the mouth); 20 until no minion of 0x43E..0x440 is left; 10, 21 the
  suction's start (F21); 11, 22 F20 (caught → 16 / 26, the end → 12 /
  23); 12, 23 the blow (F46 → 13 / 24); 13, 24 back
  to S 8 / 18; 14 the first hit (line 0x1359, S 15) or phase 2 (S 18,
  3 attacks); 25 → 28; 16, 26 F25 → 17 / 27; 17, 27 the hold's end:
  unlock the caught player, C42, back to the round.
- `jump_states` (S 28 to 43): 28 and 33 the crouch (sound, at 0.85 up
  with speed 3000); 29 rising (gravity 1000/s²; above 2750 once: over the
  target when it is more than 600 away, C42; then towards the target
  within 2500 at 600/s; falling below 0 → S 30, not collidable); 30 the
  fall (towards the target above 1500, F31, landing at 0: F18, F32,
  S 31, collidable); 31 → 32 (timer 10); 32 the chase (curves 1 × 1400,
  2 × 160, clamped to ±2000, the deflect after the switch) until the
  timer → 33; 34, 35 the same towards the arena centre (35: once below
  3000 the sound and the shot 0x3C; landing → S 36); 36 → 37 with C42;
  37..40 as 10..13 (S 38 → 42 / 39; 40 → 28); 41 the third phase's hit:
  floor not electrified → 44, else the torch off, S 45; 42, 43 as 16,
  17 (43 → 28).
- `end_states` (S 45 to 48): 45 the dying sound; 46 at the timer: the
  burst 300 up (`DeferredCalls::push(spawn_bouncing, actor 5, the
  point, the yaw)`, two particle bursts, the debris 0x86F, the sound),
  the dying sound; 47 at the timer the defeated flag, `Message::TARGET_DETONATE`
  (0x05, the catalogue's; D-W5-73) to 0x345;
  48 at the timer → S 49.

After the step: C13, C14, C15, C36, C40, C30, and in S 32 the deflect.

`set_state` (F7): `start_animation`, C29, then the entering cases in two
helpers, each a `match` with `_ => {}`: `enter_fight_state` (S 2, 3, 4,
5, 7..14, 16..19, 21..28, 32, 35, 37..43: shots, doors, music, timers,
the hold, the once-lines, the camera follow) and `enter_end_state` (S 44
to 49). The cases that turn the follow camera on (C28) do it after the
`match`, as the C does.

### 6.3 The message hook (F5)

| Message | Helper | Reply |
|---|---|---|
| `DIALOG_ENDED` | F8 with the argument's two halfwords (text, answer) | 1 |
| `SHOT_END` | F9 | its result |
| `AFTER_LOOP` | F11 with the argument | 1 |
| `STRUCK` | `struck`: the striker (the argument's marker) a player (kind 0); not in S 11, 12, 16, 22, 23, 26, 38, 39, 42; S 32 → S 33 first; `hit_from_marker(slot, 7, own marker)` | 1 |
| `SHOT` | inline: F45 and then, only if handled, `is_egg(marker)` → `OWNER_GONE` to the egg | 1 |
| `EXPLODED` | `configure_debris`: by the model (the reply pointer's exploder): 0x86E pieces 2 scale 1, option 1; 0x86F `visible` off, speeds 1000, 1200; 0x870 speeds 3000, ranges 450, two options, option 0xB, ranges 320 | 1 |
| `ASK_EXPLOSION_CENTRE` | `debris_point`: 0x86E the exploder's position 200 back towards Weldar into the reply vector, the next part hidden, `next_part` + 1; 0x870 the fixed point (ROM) turned by the angles to the exploder, 500 out, 200 down, into the reply vector | 1; 0 for other models |
| `messages::FUSES_OUT` (0x07, Weldar's module constant, P1-01) | inline: S 48 | 1 |
| `ACTIVATED` | inline: the link refreshed; `restore_music` → music 1, cleared | 1 |
| `PLAYER_DIED` | inline: replay → F10 (0xCEB, 0x4E), 1 | 1; 0 outside the replay |
| `PARTY_DEFEATED` | inline: music 0, F36, S 50, C42 | 1 |

### 6.4 The floor (`floor.rs`, F35–F38, F40)

`update` by `FloorMode`: `OFF` nothing; `FADE_IN` the fade's countdown,
the wave's step, alpha := the wave's value in 0..255 (truncated), at the
fade's end and the wave past 0.75 → alpha 255, `ON`; `ON` the shock
cooldown's countdown → F38; `FADE_OUT` alpha := remap of the fade
(2..0 → 255..0), at its end `OFF` and map layer 3 off. In the two fading
modes the map's mesh (`func_800BEA88(0, 1)`) gets the kernel F40 over
its vertex group 1 with Weldar's marker.

## 7. Idioms

- The block through `block_mut::<Weldar>` in short borrows (K5); the
  torch's `TorchLight` through the link's actor (R-other).
- The six `parts_shown` bytes as `[bool; 6]` (O1: stored 0/1, tested as
  bytes); the mesh groups are 3 + index.
- The "nearest player in the cone" answer -1 is `None` at the door
  (O4).
- The C's player loops over slots 0..7 (`do … while (i != 8)`) are
  `for slot in PlayerSlot::all()`, in order.
- Random draws (`func_800DC178`, `func_800DC128`) through
  `EngineWorld::rng_mut`, in the C's order.
- The floor's cell test (C37) keeps the C's branches on the sign
  (`pos / 800` truncated, minus one below zero) with the four
  conversions through `truncate_to_i32`.

## 8. Names

- N1 **round**: the attacks between two suctions (`attacks_left`).
- N2 **target player**: C43's choice; the **caught** player is the one
  the suction holds.
- N3 **parts**: the six mesh groups the debris removes one by one
  (`parts_shown`, `next_part`); N18's parts of the boss are the torch
  light, fireballs, minions, fuses.
- N4 **floor**: the electrified floor (mode, wave, alpha, shocks).

## 9. For the specification and the adapter

- Stub results: `_glcutDll_entrypoint_19`, `_20` both ways, the replay
  both ways, every flag both ways in C2; `kit::find` with 0 to 2
  platforms below and above −2600; C24's three answers.
- C37's conversions: positions in ±10,000 and one case at the cell
  borders; the stop is out of reach for the arena's positions.
- C11's yaw conversion is the spawn's (4a g2's `spawn_at_point`).
- [D]: C10, C28, C37 return values no caller reads; `func_800F8150`'s
  second argument passes in its register (Q-5b7-3).
- **DEVIATIONS row (P1-11 as for Q-5b2-12):** C11's three spawns
  (`weldarboss.c`:1378, :1383, :1388) panic on `None` where the console
  writes through null; unreachable while the descriptors 0x468, 0x124
  and 0x43E..0x440 have the standard constructor (`P1-11_CHECKS.md` §1).
  Guards never hit.

## 10. Considered and rejected

- **One file for the kind**: rejected; the floor is a separate concern
  with its own state and a kernel, so `floor.rs` (5b-4's form of child
  files).
- **A `Phase` enum over the states**: rejected; the C's states are the
  animation indices (5-0 K2), the phases are three sets of them, named
  by the helpers.
- **The `.bss` arena centre as a field**: rejected; nothing writes it
  (Q-5b7-5).

- **`ASK_MODEL` for 0x8D** (4d L5 N3's wave-4 name): replaced by the coordinator's D1 (round 2,
  2026-12-13): the exploder asks its source for the explosion centre;
  the global name is `ASK_EXPLOSION_CENTRE`, no module alias. (Plan check
  5b-7: main still has `ASK_MODEL`; D-W5-71 gives the rename to 5b-4's
  unit.)

## 11. Open questions

- **Q-5b7-6 (this unit). The states without a case.** The update has no
  case for S 6, 15, 44, 49, 50 (they wait for a dialog's end or a
  message), and `set_state` no entering case for 1, 6, 15, 20, 29..31,
  33, 34, 36, 50. Kept as the C (`_ => {}`); recorded for the reviewer.
  **Settled (2026-12-12, P3-13):** no decision asked; the states without
  a case are kept, as planned.
- **Q-5b7-7 (against the mapping's `asm_review` of `func_808014CC`).**
  The review says `SHOT` "bounces the egg back if `func_80803DD8` says
  he is not vulnerable". The C sends 0x2C to the egg only when
  `func_80803DD8` *handled* the hit (he was sucking and goes to the hit
  state), and only then asks whether the shot is an egg. Likewise
  animation 0x373 of `func_808026BC` is the hit that costs a part
  (health − 1, debris from bone 7 + `next_part`), not a spit.
  Recommendation: the mapping's notes corrected; planned as the C.
  The mapping's `rust_notes` (a `Phase × SubState` enum) are not
  followed (§10).
  **Answered (2026-12-12, P2-34):** accepted: the asm-review notes of
  `func_808014CC` and `func_808026BC` are corrected; the mapping moves
  with P4-05 at the porting; planned as the C.

Questions of the plan check 5b-7 (`PC_5b-7.md` §6; PC-5b7-3 is in
`old_king_coal.md` §11, PC-5b7-4 in `weldar_parts.md` §11):

- **PC-5b7-1. 0x05: Weldar's module constant `weldar::messages::BLOW`
  (Q-5b7-1, P1-01) against the catalogue's `Message::TARGET_DETONATE`.**
  The catalogue's 0x05 tells a target to go off, one name for every
  sender; the fuse boxes blow when they get it: the same meaning.
  Recommendation: the catalogue's name (D-W5-12), `BLOW` dropped.
  **Answered (provisional, D-W5-73, 2026-12-22):** `Message::TARGET_DETONATE`;
  `BLOW` is dropped, `FUSES_OUT` and `START_FALLING` stay Weldar's
  module constants. Flagged for the author (it changes P1-01's answer
  for 0x05).
- **PC-5b7-2. 0x8E: D-W5-70 put `LAUNCHED` in the receiver's module
  "until a sender is shown"; Weldar is the sender** (to the minion he
  drops, with his marker). Recommendation: keep
  `nuts_and_bolts::messages::LAUNCHED`, Weldar imports it.
  **Answered (provisional, D-W5-74, 2026-12-22):** `LAUNCHED` stays in
  `nuts_and_bolts` (D-W5-70); Weldar imports it; the first of the two
  units (5b-2's shovel, this one) adds it.

## 12. Checks

- [x] All 46 functions declared with their aliases (`cover.sh`: the
  group's 136 aliases against the six TUs' 136 functions, none missing,
  none extra, no duplicate).
- [x] `cargo check` passes (`check.sh`; no warning).
- [ ] Not checked: the assembly of the K&R functions (C10, C28, C37,
  C38).

## Group report

Group 5b-7 (Weldar and Old King Coal), planner brief §12, written
2026-11-21 at the end of the run.

### Per unit

| Unit | C lines | Planned | Ported | Split | Merged | Deferred | Dropped | O6 / O7 exceptions | Questions | Compiled |
|---|---:|---:|---:|---:|---:|---:|---:|---|---|---|
| `weldar.md` (`weldar/mod.rs`, `floor.rs`) | ≈2,220 | 46 | 43 | 3 (F4, F5, F7) | 0 | 0 | 0 | O6: 3 (C10, C28, C37); O7: 0 | Q-5b7-1..5 (group), -6, -7 | yes |
| `weldar_parts.md` (`weldar/{torch_light, fireball, fuse_box, doors, head}.rs`) | ≈910 | 41 | 41 | 0 | 0 | 0 | 0 | O6: 6 (C11, C12, C15, C19, C23, C27); O7: 0 | Q-5b7-8, -9 | yes |
| `old_king_coal.md` (`old_king_coal/mod.rs`, `pieces.rs`) | 1,513 | 49 | 47 | 2 (F7, F8) | 0 | 0 | 0 | O6: 4 (C26, C32, C39, C43); O7: 0 | Q-5b7-10..12 | yes |

### For the group

- **136 functions** from six TUs (4,641 lines): 131 ported, 5 split, none
  merged, deferred or dropped; 13 O6 exceptions, no O7 exception.
- **The cut:** `weldar` (`ch/weldarboss.c` 2,342 lines, of them the
  torch light ≈120; `weldarboss/doors.c` 130, `fireball.c` 195,
  `fusebox.c` 292; `weldarhead.c` 169) and `old_king_coal`
  (`ch/boiler/boss.c` 1,513). `boiler/id.c` (4d's furnace) and
  `boiler/bossdoor.c` (the arena door 0x46D, `interactables`) are not in
  the group.
- **Plans:** `claude-workspace/wave5/plans/5b-7/weldar.md` (with §0 for
  the group, the progress note and this report), `weldar_parts.md`,
  `old_king_coal.md`.
- **Declarations:** `workers/p5/g5b7/src/` (`group.rs`, `lib.rs`
  `Bosses`, `weldar/`, `old_king_coal/`; `local.rs`, `stand_ins.rs`
  copied from 5b-6); `cover.sh` 136 of 136, `cargo check` clean.
- **Message names** (P1-01): the module constants `weldar::messages::{BLOW,
  FUSES_OUT, START_FALLING}` (`weldar/mod.rs`); the group's
  `group::messages` holds the global names.
- **Open questions: 12** — Q-5b7-1 (message ids with a second meaning),
  -2 (unnamed fields), -3 and -11 (callees without a planned item, G5,
  G6, G8), -4 ([D] for the porter), -5 and -12 (bytes kept for the
  oracle), -6 (Weldar's states without a case), -7 and -10 (the
  mapping's notes on `weldarboss.c` and `boiler/boss.c`), -8 (kind
  identities 0x33D, 0x3B3), -9 (the head's code-written talk table).
  All carry a provisional recommendation; the plans follow it.
- **Documents read in full** (§3): the three briefs; `STAGE_F_RECORD.md`;
  5-0's `INTERFACE.md`; `ARCHITECTURE.md` §4.3, §4.12–§4.14 and the
  decision log; `PORTING_GUIDE.md` §3, §6–§8; `VERIFICATION.md` §3–§4;
  `REVIEW_CRITERIA.md` §4–§5; the sibling plans named in the progress
  note. Read by rows only: `QUESTIONS_W4_W5.md` (the group's rows), the
  wave-4 and wave-5 plans' rows of each callee (`tools/lookup.txt`,
  `okc.sh`, `okc2.sh`), the mapping's entries of the six TUs.
- **Not done:** the assembly of the [D] functions and calls is not
  checked (Q-5b7-4; the porter's VERIFICATION §3 step); Weldar's bytes
  +0x60..+0x79 are declared in the plan's order, their single offsets
  are the porter's to confirm against the C; the second update slot
  used by Old King Coal and the falling fuse is planned as the
  descriptor has it, without a check of 5-0's slot semantics beyond its
  table.
