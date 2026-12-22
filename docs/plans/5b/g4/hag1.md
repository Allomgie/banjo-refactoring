# Plan: `actors::bosses::hag1` (from `ch/digger/boss.c`, decomp `dd255b2`; Gruntilda's kind and script)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-4 (2026-12-22):** the callees, messages, flag accessors, module paths and the group's services bounds are aligned with main (`main` at `3c78a01`) and with the checked 5b-1 plans; `hag1.md` §0.6 maps every callee of the six TUs to main's item. The record of every change, the items main lacks and the open questions is `claude-workspace/wave5/coord/plancheck/PC_5b-4.md`.

> **PROGRESS NOTE (group planner 5b-4; a resumed run starts here)**
>
> - **State (2026-11-21): done.** All nine plans written (the table
>   below); the group report is final. All six TUs read in full;
>   declarations of all nine units compile in
>   `workers/p5/g5b4` (`scripts/r.sh` with `cmd.sh` = `cargo check`;
>   `scripts/cover.py` checks the cut against the declared aliases). The
>   group report is the last section of this plan.
> - **The cut (197 functions):**
>
> | Unit (plan) | Rust file | From | Functions |
> |---|---|---|---:|
> | `hag1.md` (this plan) | `bosses/hag1/mod.rs` | `boss.c`: Grunty's kind, script, cameras, dialogs, ending | 48 |
> | `quiz.md` | `bosses/hag1/quiz.rs` | `boss.c`: the questions | 13 |
> | `moves.md` | `bosses/hag1/moves.rs` | `boss.c`: spin, charge, open hatch | 12 |
> | `attacks.md` | `bosses/hag1/attacks.rs` | `boss.c`: spell rounds, shell volleys, minion jumps, carried item | 29 |
> | `machine.md` | `bosses/hag1/machine.rs` | `boss.c`: the Hag 1 kind, parts, exhaust, deflector ring, treads | 33 |
> | `engine.md` | `bosses/hag1/engine.rs` | `boss.c`: engine and drill | 18 |
> | `lamps.md` | `bosses/hag1/lamps.rs` | `boss.c`: the four lamps and the electrified hull | 12 |
> | `shell.md` | `bosses/hag1/shell.rs` | `ch/digger/bossshell.c` | 12 |
> | `exit_lift.md` | `bosses/hag1/{exit_lift, interior, battery, follower}.rs` | `bossdoor.c`, `bossinterior.c`, `bossbattery.c`, `bossdeflect.c` | 20 |
>
> - **Tools:** `workers/p5/g5b4/scripts/` (`r.sh` runs `cmd.sh` into
>   `out.txt`; `boss.txt`, `small.txt` the C for reading; `graph.py` the
>   call graph of `boss.c`; `mine.py` the mapping's entries).
> - **Answers applied (2026-12-12):** the catalog's answers
>   (`wave5/QUESTIONS_W5.md`) for all thirteen ids Q-5b4-1..13, in this
>   plan and the unit plans, and where they touch the group P1-02 (0x49),
>   P4-03 (the `CAST` sender check), P4-05 (the mapping moves) and
>   P1-11's spawn guard (attacks, machine, exit lift, shell); the
>   scratch crate follows. **Settled (2026-12-13, D6):** the portcullis
>   flags' one name is 5a-1's `PORTCULLIS_SWITCH_FLAGS` (P) (W-9). Waiting on others: the
>   owners' names for the (P) demands (4a, 4b, 4d, stage F: P1-17,
>   P1-22, P2-26), 5b-1's widened `landed` (P2-18), the owners of
>   `ch/bounce.c` and `ch/baddiesetup.c` (P4-04).

## 0. For the whole group (read with every plan of 5b-4)

### 0.1 The pattern

The group is the Hag 1 fight without its minions (5b-1's
`hag1::minions`). `boss.c` holds **two kinds** that are partners (5-0's
partner link, Q-5-5, both ways): **Grunty** (Gruntilda, `grunty_info`)
and the **machine** (the Hag 1 digger, actor 0x203, `machine::info`),
which Grunty spawns on `MAP_LOADED` (0x49, P1-02) and rides. Grunty's script drives
everything; the machine's update runs its parts. The four small TUs are
the arena's kinds (exit lift, interior controller, batteries, the
machine's follower) and the mortar shell.

- **One module, several files** (ARCHITECTURE §4.14): the mapping
  assigns all of `boss.c` to `actors::bosses::hag1`; the module is
  `hag1/mod.rs` (Grunty) with private child files by act and part
  (`quiz`, `moves`, `attacks`, `machine`, `engine`, `lamps`) and the
  mapping's modules `shell`, `exit_lift`, `interior`, `battery`,
  `follower` (the mapping's `deflector`, renamed by P2-34) beside them. The child files' items are `pub(super)`
  where Grunty or the machine calls them (p).
- **Data blocks:** Grunty's block 0 is `Grunty` (T1 here; 0x10C bytes
  and the option menu at +0x10C, P1-15: `option_menu()` overridden);
  each child file declares its part as a struct embedded in `Grunty`
  (`moves::Moves`, `quiz::Quiz`, `attacks::{AttackRound, ShellVolley,
  MinionJump, CarriedItem}`, `moves::Hatch`). The C's views do not
  overlap (checked by offset, §3), so no O3 view is needed. The
  machine's block 0 is `machine::Hag1` with `engine::{Engine, Drill}`,
  `lamps::Lamps`, `Exhaust`, `DeflectorRing`, `Treads`. Both are made by
  the descriptors' block sizes (R-zero). The machine's local block is
  `Motion` (the move steps move it); Grunty's local block is unused.
- **Cross-kind access** goes through the partner: `machine_of` (Grunty →
  machine) and `machine::grunty_of` (machine → Grunty), then the other
  kind's block by `block_mut`. Grunty writes the machine's lamps,
  engine, drill, parts, exhaust and ring through the machine's
  functions; the machine writes one field of Grunty's
  (`ShellVolley::both_sides`, R-other, `machine.md` C3).
- **States:** Grunty's script runs on `Phase` (+0x00, T2), not on the
  actor's animation state; the small kinds use `AnimationIndex`
  constants (`state::…`). Every `match` on a state ends with `_ => {}`.
- **Descriptors** (§6.1 of each plan): 5-0's slots with 5b-2's standard
  values (spawn `construct_from_argument`, handlers
  `damageable_handlers`, draw `set_standard_draw` /
  `draw_with_message_setup`, the empty hook `do_nothing`). On main the
  handlers slot is `handlers: Some(HandlersRef::DAMAGEABLE)` (the place
  of `damageable_handlers`; the group needs no new `HandlersRef`
  place), an empty slot is `None`, and a dropped or merged original
  keeps its `#[doc(alias)]` on an empty `fn` or on the item that covers
  it (the alias rule of 2026-12-20).
- **Messages** are `Message` constants (§0.4); the message hooks reply 1
  when handled and 0 otherwise unless a row says otherwise.
- **Services** (rule 19/19a of the wave, the erratum above; plan check
  5b-4): a callee whose main item is bound by `ActorWorld` alone (the
  framework's functions on `&Framework`/`&mut Framework`, `Actor` and
  flag methods, `bt_core` math, `send_message`, `spawn_at_actor`,
  `spawn_at_point`, `set_collidable`, `markers::clear_prop_flag`,
  `kit::find`, `MessageReplies`) is called directly; every other callee
  is a method of the kind's narrow services trait with the main item's
  exact name and signature, its doc naming the original and the main
  item. The traits: `Hag1Services: ActorWorld + ContentWorld` for all of
  `boss.c` (one module), `ShellServices`, `ExitLiftServices`,
  `InteriorServices` and `Hag1BatteryServices` with the bundle
  `Hag1BatteryWorld` (main's `interactables::battery::BatteryServices`
  is the factory battery's; PC-5b4-4, D-W5-72), each with its bundle
  `<Kind>World` and a blanket impl
  (main's pattern: `WaspStatueServices`, `SwitchServices`). Grunty and
  the interior call 5b-1's walker, so their bundles add 5b-1's
  `WalkerWorld`: `Hag1World: Hag1Services + WalkerWorld`,
  `InteriorWorld: InteriorServices + WalkerWorld` (main's precedent
  `WaspStatueWorld: WaspStatueServices + WaspDoorServices + DoorWorld`;
  PC-5b4-5, D-W5-72). The follower calls nothing and has no services trait. The
  group's draft base `BossWorld` (`workers/p5/g5b4/src/group.rs`) is
  not ported. §0.6 names main's item for every callee.
- **Data** (K6): `Hag1Content { data: Hag1Data, target_point }` in
  `Content::bosses.hag1`; `Hag1Data` has one struct per unit (T8).
  Code literals (actor ids, text ids, phases, thresholds) are named
  constants of their unit.
- **Actor ids** another kind spawns, finds or messages (the machine 0x203,
  `SPELL_ID`, `CARRIED_ITEM_ID`, `SHELL_ID`, `BOMBLET_ID`, `COMPANION_ID`,
  `DEFLECTOR_ID`, `FOLLOWER_ID`, the ground minion 0x131) are main's
  `bt_game_content::actor_ids` constants of `ActorId` (main's T7 rule,
  5-0 §4.3: the decomp's name where its headers have one, no `_ID`
  suffix; the unit that ports the first user adds it). The ground
  minion's is 5b-1's `actor_ids::GROUND_MINION` (`flyers_minions.md`
  T4); the plans' `*_ID` names below stand for these constants.
- **Handles** of other actors (the C's marker pointers at +0x64, +0xC8,
  +0xD4, +0xE4 of Grunty, +0x00, +0xA8, +0xB0 of the machine) are
  `Option<MarkerId>`; the actor is found by stage F's marker lookup
  (`func_80106790`), as 5b-1's `TrackedActor` does without the number
  check (the C keeps the bare pointer: O1, the oracle compares it).

### 0.2 Flag views and fields this group names or needs (R-bit, L1)

| Where | Bits / bytes | View | Owner | Readers / writers in the group |
|---|---|---|---|---|
| actor +0x3C | – | the partner (Q-5-5) | 5-0 | Grunty and the machine (both ways); Grunty clears both on `EXPLODED` |
| actor +0x18 (local) | – | `Motion` (R-motion) | 4b / 5b-1 | the machine (moved by the move steps), the shell, the bomblets |
| actor +0x18 (local) | words 0..2, 4 | own structs (R-local) | this group | the battery's home, the exit lift's height |
| actor +0x54 | – | `Actor::target_yaw: f32` (main has no split view; the shell and Grunty use it as a float) | 5-0 | the shell (the bomblets' turn), set by Grunty |
| actor +0x58 | – | `timer` (T25) | 5-0 | battery, exit lift, bomblet |
| actor +0x62, +0x68, +0x6A | halfwords | main's named fields `Actor::model_radius` (i16), `vertex_radius` (u16), `vertex_draw_radius` (u16) (Q-5b4-8's accessors exist under these names) | stage F | the follower's first update |
| lifecycle +0x64 | 20 | `LifecycleFlags::kind_latch`; the ground minion's `landed` over it, `pub(in crate::actors::bosses::hag1)` (5b-1 `flyers_minions.md` T3; P2-18; Q-5b4-4) | 5-0 / 5b-1 | Grunty's minion jump and the interior set it on minions |
| | 16 | `LifecycleFlags::visible` | 4a g3 | Grunty (`shown`, `play_animation`) |
| ids +0x6C | 8..0 | `ActorIds::kind_value` / `set_kind_value` | 5-0 | the exit lift (its pod shot runs) |
| | 20..9 | the actor's own id, `ActorIds::actor_id`: the battery finds its link with `kit::find::nearest_to_actor(framework, actor, Some(id), …)` (the nearest other actor of its own id; the plan's former "31..23" was wrong) | 4a g3 | the battery |
| territory +0x70 | 3 | `TerritoryFlags::resources_acquired` | F | Grunty's expression update |
| | 0 | the loop sound's argument (`kit::audio`, 5b-2's pattern) | 4a g1 | every loop sound |
| | 15..10 | the state | F | the small kinds |
| behaviour +0x74 | 15..7 | the variant, `BehaviourFlags::placement_value` / `set_placement_value` | 4a g2 | battery (flag, model), deflectors (Grunty's machine sets 0x43/0x3E), minions (100) |
| | 17 (byte +0x75 bit 1) | `BehaviourFlags::in_snapshot` / `set_in_snapshot` (one bit: the plan's former "bit 17" and "bit 9 (+0x75 bit 1)" rows named it twice) | stage F | Grunty sets it on herself (hatch) and clears it on herself, on deflectors and on minions |
| presentation +0x78 | 23..20 | `PresentationFlags::kind_index` / `set_kind_index` (**wraps**) | 5-0 | the interior's countdown |
| activity +0x7C | 12 | `ActivityFlags::drawn_this_frame` | stage F | Grunty's `TARGET_POINTS` |
| marker +0x18 | 4..1 | the bits 4..1 of the halfword +0x1A (`Marker::actor_slot`; the C's bitfield is the word +0x18): the part a custom hit test is asked for (cube_props' private `hit_test_part`). Main has no public accessor yet: the lamps unit adds `Marker::hit_test_parts` / `set_hit_test_parts` (a four-bit mask, public in the core; cube_props switches to it; PC-5b4-6, D-W5-72) | stage F | the lamps |
| marker +0x1A | 15..5 | the striker's slot: `Marker::player()` | stage F | the lamps' `STRUCK` |
| marker +0x24 | 31..22 | the marker's kind: `MarkerPacked::kind()` | F | Grunty's `SHOT` (the egg kinds) |
| marker +0x28 | 3 | a draw layer of `MarkerPacked::draw_layers` (bits 8..1): `set_target_classes(DrawLayerMask)` with the layer value the lamps set while one is lit (the halos draw in the second pass) | F | the lamps |

### 0.3 Demand of the group (R-up)

| Item | Original | Owner | Planned as | Units |
|---|---|---|---|---|
| G1 | `TARGET_POINTS`' reply: a pointer to one point in the overlay's `.bss` | stage F (`ReplyRef`, P3-20), 4b g3 N7 | **missing on main** (PC-5b4 M2): main's `ReplyRef` has `Marker`, `AnimationTable`, `IceChunks`; the variant `ReplyRef::Hag1TargetPoint` (P1-22) and its resolution in `bt_game`'s `FrameworkWorld::target_points`; the point in `Hag1Content::target_point` (Q-5b4-2) | hag1 |
| G2 | `_glid_entrypoint_0` with the TUs' own vertex callbacks | main: `MeshKernel` (`world::mesh_fx`), run by `ModelRenderWorld::run_mesh_kernel(groups, mesh, kernel)` (D-W5-27: kernels follow main) | **missing on main** (PC-5b4 M5): `MeshKernel::AddPositionY(i16)` (the exit lift's height) and `MeshKernel::AddTextureT(i16)` (the treads), each with a kernel function in `bt_render::model::mesh_kernels` that carries the callback's alias (PC-5b4-7, D-W5-72; main's animated `MeshKernel::Offset` is not the same); main's `LeafKernel` is the mesh-effect leaves' and is not used (Q-5b4-7's `OffsetField` becomes this) | machine, exit_lift |
| G3 | lifecycle bit 20 of a ground minion (`landed`) | 5b-1 | settled: `minions::ground`'s `landed` over `kind_latch`, `pub(in crate::actors::bosses::hag1)` (5b-1 T3; P2-18; Q-5b4-4) | attacks, exit_lift |
| G4 | marker views: +0x18 bits 4..1 as a mask, +0x1A bits 15..5, +0x28 bit 3 | stage F | +0x1A is `Marker::player()`; +0x28 is `MarkerPacked::set_target_classes`; **missing on main** (PC-5b4 M3): `Marker::hit_test_parts` / `set_hit_test_parts` over +0x1A bits 4..1 (the mask; §0.2; D-W5-72) | lamps |
| G5 | actor +0x62/+0x68/+0x6A, behaviour bit 17 | stage F | exist: `model_radius`, `vertex_radius`, `vertex_draw_radius`, `BehaviourFlags::in_snapshot` (§0.2) | exit_lift (follower), moves, machine, attacks |
| G6 | the timer slot's expiry hook with an owner (`func_800CE928(8, hook, owner)`) | 4b timers (main: `TimerExpiry`, `set_timer_expiry`) | main's shape (`interactables::wasp_statue` is the pattern): `const QUIZ_TIMER: TimerSlot = TimerSlot(8)`; `pub const DIGGER_BOSS: TimerExpiry = TimerExpiry(8)` (allocated, PC-5b4-3, D-W5-72; the quiz unit adds it and its arm in `run_timer_expiry`, PC-5b4 M4); `set_timer_expiry(QUIZ_TIMER, Some((DIGGER_BOSS, i32::from(marker.0))))`; the hook `quiz::time_up(world, marker: MarkerId)` with `#[doc(alias = "chdiggerboss_entrypoint_2")]`, dispatched by `bt_game`'s `TimerWorld::run_timer_expiry` (P2-26; Q-5b4-10) | quiz |
| G7 | catalogue messages 0x9B, 0x9F, 0xA2, 0xB5 (§0.4) and the name of 0x8D | `framework::messages` | **missing on main** (PC-5b4 M1): added by U9 `hag1`, in its first commit (the skeleton with Grunty's state and `Hag1Content`, which opens the `boss.c` batch), which also renames `ASK_MODEL` to `ASK_EXPLOSION_CENTRE` with its doc fixed and switches the senders `actors::player::states::die` and `party::roster` from their private constants to `PARTY_DEFEATED` and `PLAYER_LEFT` (D-W5-71); 0x9A `BEAT` is 5b-1's (M3 there) | hag1, attacks |
| G8 | `Content::bosses.hag1` | content state | **missing on main** (PC-5b4 M6): `Bosses` is an empty struct; the first unit adds `hag1: Hag1Content` | hag1 |

The units' other callees are existing items on main (`3c78a01`),
listed with their main names in §0.6 (no new demand beyond G1 to G8):
the option menu, dialog and pod camera, warps, front end, intro text,
exploders, the electric fence's `electric_zap`, `kit::{talk, find,
audio, marker, fade, util, custom_hits}`, the expression, the light
list, occlusion probes, timers, progress, session, music, scene, the
player API, sprite animators, bone overrides; and 5b-1's
`ai::walker::{lift_sight_limit, target_main_player}` with the ground
minion's host `Walker` (5b-1 U1: not on main yet, so the group waits
for it).

### 0.4 Messages the group reads or sends (P2-18: the senders' names; P1-01, P1-03)

| Id | Name | Owner | Readers / senders in the group |
|---|---|---|---|
| 0x07 | `hag1::messages::LOWER_LIFT` (module constant, P1-03) | this group | Grunty sends, the exit lift reads |
| 0x0A | `hag1::messages::CAST` (module constant; 0x0A has no global name, P1-01, P1-03) | this group (Q-5b4-1) | Grunty sends to her spell and her carried item; the argument layout is checked against 5b-5's reading (P4-03, `attacks.md`) |
| 0x0B | `SHOT_END` | 5a-1 | Grunty (replies 3 or 4) |
| 0x1F, 0x9C | `PRE_DRAW`, `POSE` (main's names; the plan's former `POSE_BONES`) | 4a g1 | Grunty, the machine, the battery |
| 0x20 | `OPTION_EVENT` | 4d L4 | Grunty |
| 0x29, 0x2A | `RESOURCES_ACQUIRED`, `RESOURCES_RELEASED` | 4a | Grunty (the expression) |
| 0x2E, 0x2F | `DIALOG_ENDED`, `DIALOG_STEP` (4a g3 Q-g3-32's name, P1-03; not `DIALOG_CUE`) | 4a g3 | Grunty |
| 0x3D | `AFTER_LOOP` | 4a g2 | Grunty (0, 1, 2, 4, 5), the machine (3, 6, 7), the shell |
| 0x3F, 0x40 | `STRUCK`, `SHOT` | 4a g3 | the machine, Grunty, battery, shell, bomblet |
| 0x49 | `MAP_LOADED` (4a g2 N47, P1-02; not `CUTSCENE_STEP`) | 4a g2 (W4) | Grunty, the interior |
| 0x4F | `DISMISS` (P) | 4d L9 | the machine sends to its companion |
| 0x52 | `DIALOG_AIM_YOURSELF` (main's name; the plan's former `DIALOG_CAMERA`) | 4d | Grunty |
| 0x57 | `DIALOG_FRAME_SHOT` (main's name; P1-03's `DIALOG_SHOT` (P) and the planner's `CAMERA_REQUEST` are not used) | 4d (Q-5b4-1) | Grunty |
| 0x8D | `ASK_EXPLOSION_CENTRE` (4d L5's exploder, global; the question to the source for the explosion centre; the argument is the model id; a reply above 0 leaves the centre in the reply vector; round 2's D1, no module alias; W4's `ASK_MODEL` renamed, W-22). **Main still has `Message::ASK_MODEL`** with a doc that says "model id", while its reader, the exploder, takes the reply vector as the centre: U9 `hag1`, in its first commit (the skeleton with Grunty's state and `Hag1Content`, which opens the `boss.c` batch) renames it and fixes the doc (PC-5b4-1, D-W5-71) | 4d L5 (Q-5b4-1) | Grunty (replies a point) |
| 0x90 | `EXPLODED` (W4, P1-03) | 4d L5 (Q-5b4-1) | Grunty, the battery |
| 0x95 | `ACTIVATED` | existing | Grunty, machine, battery, exit lift |
| 0x96 | `PLAYER_DIED` (4d S5, W4; P1-03) | 4d S5 | Grunty |
| 0x9A | `BEAT` | 5b-1 (its M3: the walker unit adds it to the catalogue) | Grunty sends to the ground minions |
| 0x9B | `DROP_TO` (global, P1-03 "as is"); **not in main's catalogue** (PC-5b4 M1) | this group (Q-5b4-1) | Grunty sends to her carried item |
| 0x9F | `PARTY_DEFEATED` (global, P1-03); **not in main's catalogue**: the sender `actors::player::states::die` has a private `DEATH_MESSAGE` constant, which U9 replaces by the catalogue's (PC-5b4 M1, PC-5b4-2, D-W5-71) | the sender's owner (Q-5b4-1) | Grunty |
| 0xA2 | `TARGET_POINTS` (global, P1-03); **not in main's catalogue**: its reader is `FrameworkWorld::target_points(actor) -> Vec<Vec3>` (PC-5b4 M1) | 4b g3 N7 (Q-5b4-1, Q-5b4-2) | Grunty |
| 0xB5 | `PLAYER_LEFT` (global, P1-03); **not in main's catalogue**: the sender `party::roster` has a private `PLAYER_REMOVED` constant, which U9 replaces by the catalogue's (PC-5b4 M1, PC-5b4-2, D-W5-71) | the sender's owner (Q-5b4-1) | Grunty |

### 0.6 Main's items for the group's callees (plan check 5b-4)

Every callee of the six TUs, by main's item at `3c78a01` (found by
`doc(alias)`). "Direct": bound inside `ActorWorld`, called as it is;
"services": a method of the kind's services trait (§0.1) with this
name and signature. Where a unit's row names a callee by its original
name or by an older planned name, this table's item is meant.

| Original(s) | Main's item | Call |
|---|---|---|
| `func_800F4F34`, `func_800F4E5C` | `PlayerWorld::push_out_of_sphere`, `push_out_of_turned_box` | services |
| `func_800F48BC` ("push") | `PlayerWorld::advance_by_velocity` | services |
| `func_800F7A2C` ("launch"), `func_800F79DC` | `state_machine::requests::hit_from_point(player, kind, &point)`, `hit_from_marker` | services |
| `func_800F018C` ("launch velocity") | `bt_core::math::geometry::closest_point_on_line` | direct |
| `func_800F6478` ("present") | `is_noticeable` (`actors::player::lifecycle::queries`) | services |
| `func_800F581C` ("status bit 28") | `actors::player::api::queries::floor_contact` (the contact's surface flags) | services |
| `func_800F55FC` | `PlayerCollision::floor_flags` (`SurfaceFlags`) | services |
| `func_800F8004`, `func_800F6D24` ("pause test") | `PlayerWorld::input_frozen`, `is_locked` | services |
| `func_800F5BF0` | `PlayerWorld::add_aim_offset` | services |
| `func_800F4BB8` | `PlayerWorld::can_talk_on_button` | services |
| `func_800F8294`, `func_800F82D4`, `func_800F8300` | `PlayerWorld::place`, `set_control_lock(player, ControlLock)`, `set_control_lock_at` | services |
| `func_800F7B9C`, `func_800F7C58` | `StateMachineWorld::send_interrupt`, `send_interrupt_with_word` | services |
| `plsu_1`, `func_800F5410` | `PartyWorld::slot_of_transformation`, `transformation_of` | services |
| `func_800F5EF8` | `player_camera` | services |
| 4c `first_player_outside_transformations`, `predicted_position`, `nearest_player_in_cone` | `actors::framework::player_sense::*` (same names) | services (their bounds are wide) |
| `func_800D9078`, `func_800D90A4`, `func_800D91EC` | `bt_core::time::step_timer`, `FrameTime::step_timer_or_expire`, `count_up_to_limit` | direct |
| `func_800F12D4` | `bt_core::math::scalar::remap_cosine_eased` (eased, **not linear**) | direct |
| 4a's `remap` (clamped) | `bt_core::math::scalar::remap_clamped` | direct |
| `func_8001210C` | `FrameCounter::masked` (services `frame_masked`/`frame_parity` read the engine's counter) | services |
| `func_800136E4`, `func_800F1A88` | `normalize_degrees`, `pitch_and_yaw_of_vector` (`bt_core::math`) | direct |
| `func_800EFD24` | `bt_core::math::vec3::clear` (sets the vector to zero) | direct |
| `func_80016B30` | `InputState::hold_frames(pad, Button)` | services |
| `_subaddieDll_entrypoint_7` | `kit::util::shake(world, actor, amount)` | services (`EngineWorld`) |
| `_subaddiecustomhits_entrypoint_4` | `kit::custom_hits::hit_sphere` / `CustomHitsWorld::custom_hit_point` | services |
| `func_8010963C` | `effects::spawn_hit_sparks_at` / `EffectsWorld::spawn_hit_flash` | services |
| `_chelectricfence_entrypoint_1` | `subsystems::effects::electric_sparks::electric_zap(world, actor, &position)` (bound `ElectricSparkBounds`; there is no `EffectsWorld::electric_zap`) | services `electric_zap(actor, &position)`, as 5a's fence |
| `func_800BABB8`, `func_800BBCB8` ("emit preset") | `ParticleWorld::run_particle_script`, `create_from_script(position, point, scale, count, ParticleScriptRef) -> EmitterId` | services |
| `_fxegg_entrypoint_5`, `_fxgenlist_entrypoint_2` | `effects::egg_effects::spawn_egg_smoke` (`EffectsWorld::spawn_egg_effect_5`), `generic_presets::explosion_script` | services |
| `_chlightfader_entrypoint_1` | `EffectsWorld::fade_out_light` | services |
| the light list (allocate, position, radii, colour, flags, lit, free) | `LightServices::{allocate_light, set_light_position, set_light_radii, set_light_radii_pair, set_light_colour, set_light_flags, set_light_lit, free_light}` (`LightId`) | services |
| sprite animators (`func_800E8B74` …) | `bt_render::sprite::frame_animator::FrameAnimators::{create, destroy, frame, set_duration, set_keys, set_frame_count}` | services |
| occlusion probes | `OcclusionWorld::{register_probe, unregister_probe, set_probe_position, set_probe_tolerance, probe_visibility}` (handles are `u8`) | services |
| the camera shake | `subsystems::camera::shakes::start_shake_at(world, ShakeAxis, amplitude, decay, position)` (there is no `CameraWorld::start_shake_at`) | services |
| the rumble | `EngineWorld::rumble_mut().request_constant(channel, intensity, duration)` | services |
| `_capod_entrypoint_2`, `3`, `6`, `7`, `8`, `21`, `22` | `main_enter_pod`, `main_leave_pod`, `main_start_node_camera`, `main_set_dialog_shot`, `main_set_pod_camera_kind`, `main_enter_pod_with_fixed_camera`, `main_release_pod` | services |
| dialog camera entries 0, 3, 4, 5, 8 | `dialog_camera_takes(shot)`, `set_shot_scaled`, `set_shot_position`, `set_shot_direction`, `place_at_player` | services |
| `_plcamera_entrypoint_8`, `9`; `func_80116088`; `func_80110014`; `func_800F4AF4`, `func_800F4B20` | `place_player_camera_behind`, `set_player_camera_target`; `set_sway_reference`; `Camera::dynamic`; `force_camera`, `clear_forced_camera` | services |
| `_gcgoto_entrypoint_1`, `2`; `func_800A7AD4`; `func_800C964C` | `warp_to`, `warp_with_transition`; `set_listed_warp_transition`; `start_listed_transition` | services |
| `_gcfrontend_entrypoint_9`, `10`, `11`; `func_800D395C` | `SessionWorld::unlock_frontend_entry` (9); `leave_replay_entry` (10), `restart_replay_entry` (11); `in_replay_mode` (trait methods on main; `bt_game` still forwards them to `not_ported!`: the front end is not ported) | services |
| `_chintrotext_entrypoint_1`; `func_800D2498` | `show_intro_text`; `ui::show_counter(world, HudItem, value, extra)` | services |
| `_gcnewoption_*` | `subsystems::ui::option_menu`: `update_option_menu`, `draw_option_menu`, `OptionMenu::{set_mode, start, set_option_text, set_title_cycle, set_off, wave_out, set_selection_lit, marked_answer, close, hide_others, set_visible_count, set_option_count}`, `pick_random_portraits`, `set_title_portrait`, `message_option_owner`, `reset_option_menu`, `free_option_menu` | services |
| exploder entries 3, 5, 6, 9, 11, 12, 13, 15 | `explode`, `explode_model`, `set_exploder_speed`, `set_exploder_section`, `drop_exploder_bones`, `set_exploder_radius`, `set_exploder_impact_sound`, `set_exploder_dust` | services |
| `func_800FE850`, `func_800FDC28` | `Music::keep_theme_phase` (sets the keep-phase flag: **not** "the music stopped"), `set_theme_phase` | services |
| `func_800FC660`, `func_800FC6B0`, `func_800FC74C` | `start_track_at` (`MusicWorld::start_track`), `start_track_if_free`, `stop_track` | services |
| `func_800DA980` | `GameFlags::count_set(first, count)` | services |
| `func_800CE88C`, `func_800CE8D8`, `func_800CE928`, `func_800CEA38`, `func_800CEAA8`, `func_800CEBD8` | `enable_timer`, `start_timer`, `set_timer_expiry`, `set_timer_sounds_when_gated`, `timer_running` (bound `TimerState`), `show_timer` (bound `TimersEnv`) | services |
| `func_800EB854`; `func_800BEA88`; `func_801065A4` | `Scene::current_draw_layer` (`SceneWorld::draw_world`); `SceneWorld::map_layer_mesh_groups(MapLayer)`; `MeshFx::groups_of(instance)` | services |
| `func_800EA05C`, `func_800EA090` | `current_map`, `map_entrance` | services |
| `_glid_entrypoint_0` with a callback | `ModelRenderWorld::run_mesh_kernel(groups, mesh, MeshKernel)` (G2) | services |
| `func_801040A8`, `func_800AE6BC`, `_dbskeleton_entrypoint_1` | `metrics::bone_matrices_of`, `ModelRenderWorld::bone_overrides`, `bt_assets` `Skeleton::scale` | services |
| `func_80103110`; `func_80103014` | `Actor::set_active`; `sync_marker_rotation` | direct; services |
| `func_80108658` | `spawn::set_lighting_options(world, actor, KindFlags, Option<&NodeProp>)` | services |
| `func_8010A570`, `func_8010A5B0`; `func_8010A624` | `markers::set_collidable`; `markers::clear_prop_flag` | direct |
| `func_80106790`, `func_801069A4` | `Actors::of_marker` (`HitWorld::actor_of_marker`), `Actors::holds_marker` | direct |
| `kit::find` | `first_of_id`, `next_of_id`, `count_of_id`, `nearest_to_actor` | direct |
| `kit::marker` | `props_of_id_and_selector` | services |
| `kit::skeleton` (`_subaddieskeleton_entrypoint_0`, `2`) | `kit::skeleton::bone_position`, `drawn_point` | services |
| `kit::fade` | `set_tint_components`, `Actor::start_fade_out_and_delete` | direct |
| `kit::audio` | `update_loop_sound`, `stop_source`, `update_source`, `new_one_shot`, `play_one_shot`, `play_one_shot_at` (`SoundDesc`) | services (`SoundWorld`) |
| `kit::talk`; `func_800C0850` | `start_dialog`; `clear_dialog_choice` | services |
| the expression | `update_expression`, `Actor::acquire_expression`, `release_expression` | services |
| the standard hooks | `set_standard_draw`, `draw_with_message_setup`, `draw_nothing`, `do_nothing` (`func_80102EC0`), `construct_from_argument`, `damageable_handlers` | descriptor slots |
| handlers, draw layers, deferred messages | `set_handlers_enabled(framework, …)`, `set_target_classes(framework, …)`; `defer_message` (`DeferredWorld`) | direct; services |
| animation | `play_animation`, `start_animation`, `is_stopped`, `has_passed`, `timer_within`, `animation_id`, `bone_overrides_of` (`AnimationWorld`) | services |
| `set_model`; the move steps | `ResourceWorld::set_model`; `subsystems::physics::steps::move_actor<W: StepsEnv>(world, actor, &mut Motion, MoveSteps) -> MoveResult` (`MoveResult::HIT_WALL` is the wall bit) | services |
| `func_8010CD28`, `func_8010CD50` | `yaw_to_player(framework, actor)`, `yaw_to_player_of` | direct |
| sound defaults; `func_8010D930` | `SoundWorld::set_default_sound`, `set_default_volume`, `set_default_pitch`; `HitWorld::play_in_channel` | services |
| `_chbounce_entrypoint_3`; `_chbaddiesetup_entrypoint_5` with `_entrypoint_10` | `HitWorld::set_bounce_yaw(yaw)`; `HitWorld::queue_reward_spawn(words: [u32; 5])` (as 5b-1) | services |
| `_sucoaster_entrypoint_4`, `5` | 5b-1's `ai::walker::{lift_sight_limit, target_main_player}::<W, Walker>` (**not on main yet**: 5b-1 U1) | through `WalkerWorld` |
| a marker handle | `kit::link::TrackedActor` exists; the plans keep `Option<MarkerId>` (O1, §0.1) | – |

### 0.5 The group's questions

- **Q-5b4-1 (against 5-0's message table, P2-18). Message names.**
  Without a sender's name: 0x57 (Grunty asks the dialog camera with two
  halfwords and replies 2 or 1), 0x9B (sent to the carried item with a
  height), 0x9F (sent by `_basudie_entrypoint_1` when the party is
  dead), 0xA2 (4b g3 N7's target points; "4a names the message"), 0xB5
  (sent by `func_800F759C` when a player leaves the party). Two names
  for one id: 0x0A (5b-2 `PROJECTILE_LANDED`, 5a-2 `MUMBO_CAST`; here
  "fly at this player with this text") and 0x90 (`EXPLODED` in 4d L5,
  `DESTROYED` elsewhere). 0x8D's 4d name `ASK_MODEL` does not fit
  Grunty's reply (a point 250 above her). Recommendation: the senders'
  owners name them; planned as in §0.4 (provisional).
  **Answered (2026-12-12, P1-03):** the message table of P1-03 by P1-01's
  rule: 0x57 global `DIALOG_SHOT` (P) (against the planner's
  `CAMERA_REQUEST`, §10); 0x9B `DROP_TO`, 0x9F `PARTY_DEFEATED`, 0xA2
  `TARGET_POINTS`, 0xB5 `PLAYER_LEFT` global as named; 0x0A
  `hag1::messages::CAST` and 0x07 `hag1::messages::LOWER_LIFT` module
  constants; 0x90 `EXPLODED` (W4); 0x8D global `ASK_EXPLOSION_CENTRE`
  (round 2's D1 replaces "`ASK_MODEL` with Grunty's meaning a module
  alias"); 0x2F is `DIALOG_STEP`, 0x49 `MAP_LOADED`.
- **Q-5b4-2 (against stage F's `ReplyRef`, P3-20, and 4b g3 N7).**
  Grunty answers `TARGET_POINTS` by writing her aim point into a word
  of the overlay's `.bss` (`B_8080A300`, declared as one `s32`; the
  point's three floats run past it) and setting the pointer register to
  it. Options: (a) a `ReplyRef` variant for this point, the point kept in
  `Hag1Content::target_point`; (b) a general `ReplyRef::Points` over a
  content-owned list. Recommendation (a), planned so (`group.rs`
  `ReplyRefDemand`); the reader (4b g3) resolves it through the content.
  **Answered (2026-12-12, P1-22):** (a): a typed `ReplyRef` variant for
  Grunty's target point (`ReplyRef::Hag1TargetPoint`, stage F), the point
  in the boss's `Content` state (`Hag1Content::target_point`).
- **Q-5b4-3 (against 5a-1; QUESTIONS_W4_W5's point on the portcullis
  grills).** The batteries set and test game flag 0xA1D plus their
  variant; 5a-1's grill switches use 0xA1D to 0xA1F. Options: (a) the
  same flags (one named set, the owner 4b's flag catalogue); (b)
  different spaces. Recommendation: (a) if the variants are 0 to 2 (the
  batteries are what the switches stand for in the Hag 1 arena); the
  plan names the base `battery::FIRST_FLAG` meanwhile.
  **Answered (2026-12-12, P2-27):** (a): the flags 0xA1D and up are the
  switches' storage, one constant beside `GameFlag` (T8) with one name;
  `battery::FIRST_FLAG` becomes a re-export of it (`exit_lift.md` T4).
  **Answered (2026-12-13, D6):** the name is 5a-1's
  `PORTCULLIS_SWITCH_FLAGS` (P) (`arch_grill.md`, W-9);
  `battery::FIRST_FLAG` re-exports it.
- **Q-5b4-4 (against 5b-1 `flyers_minions.md`, R-other at C19).** 5b-1
  made the ground minion's `landed` view `pub(super)` for its spawner.
  Grunty's minion jump (`attacks.md` C21) and the interior
  (`exit_lift.md` C12) also set it on minions they spawn. Recommendation:
  `pub(in crate::actors::bosses::hag1)`; planned so.
  **Answered (2026-12-12, P2-18):** widened as planned: the minion's
  module is `actors::bosses::hag1::minions::ground`, under `hag1`, so
  5b-1 declares `landed` `pub(in crate::actors::bosses::hag1)` with the
  users in its doc (`flyers_minions.md` §2, T3).
- **Q-5b4-5 (against 4b g2 N8 and stage F). Marker fields the lamps
  use.** +0x18 bits 4..1 (4b g2's `struck_part`) are set and cleared
  one bit per lamp (a mask of the dark lamps); +0x1A bits 15..5 give the
  striker's player slot; +0x28 bit 3 is set while a lamp is lit.
  Recommendation: 4b g2 adds a mask view of the four bits and names the
  other two; planned as neutral accessors (`lamps.md` C6, C11).
  **Answered (2026-12-12, P1-17):** neutral accessors by position in 4a's
  flag table (wave-4 change): marker +0x18 bits 4..1, +0x1A bits 15..5
  (`player_of_marker`), +0x28 bit 3; the lamps wrap private views.
- **Q-5b4-6 (against the mapping and 5-0's registry, Q-5-7). Kind
  identities.** `bossdeflect.c`'s descriptor is actor 0x4FF, which the
  machine spawns once and keeps 300 above itself (`machine.md` C9); the
  mapping's note ("likely actor 0x50A") and the module name
  `deflector` fit the four 0x50A actors the machine places around
  itself, whose TU is outside the group. Actor 0x178 (the exhaust's
  companion) is also spawned by `ch/clinker.c`. Options for 0x4FF: (a)
  keep `hag1::deflector` (the mapping); (b) rename the module after what
  it is (`follower`). Recommendation (b); planned with the mapping's
  name until the author decides. 0x178 named `COMPANION_ID` (p).
  **Answered (2026-12-12, P2-34):** (b): 0x4FF's module is
  `hag1::follower` (a mapping move, P4-05, at the porting); 0x178 is
  `COMPANION_ID`.
- **Q-5b4-7 (demand against 4b-4's `run_mesh_kernel`).** The exit lift
  and the treads hand `_glid_entrypoint_0` their own vertex callbacks,
  each adding an amount to one field of a mesh group's vertices (the
  height; the texture's t). 4b-4 plans kernels as an enum of
  `bt_render::model::mesh_kernels`. Options: (a) one kernel
  `OffsetField { field: PositionY | TextureT, amount: i16 }` in
  `bt_render`, the two callbacks merged into the call sites; (b) a
  callback kernel with an owner. Recommendation (a), planned so: the two
  callbacks are "merged" (`exit_lift.md` F7, `machine.md` F33).
  **Answered (2026-12-12, P1-21):** (a) by 4d L6's rule G3: the callbacks
  need only values read before the call, so `OffsetField` is a
  `LeafKernel` variant; the porter checks the side (P4-08).
- **Q-5b4-8 (L1, against stage F). Actor fields without a name** the
  group touches: +0x62, +0x68, +0x6A (three halfwords the follower sets
  to one size), behaviour +0x74 bit 17. Recommendation: stage F names
  them (the sizes are, by their use elsewhere, the actor's collision
  extents); planned as neutral accessors with the offsets in their doc.
  **Answered (2026-12-12, P1-17):** neutral accessors by position in 4a's
  flag table (wave-4 change): actor +0x62, +0x68, +0x6A and behaviour
  bit 17 (the same accessor 5b-2's caveman uses); the kinds wrap private
  views.

Questions of the plan check (record `PC_5b-4.md` §6):

- **PC-5b4-1 (main's catalogue). The name of 0x8D.** Main still has
  `Message::ASK_MODEL` with a doc that says "model id"; the exploder
  reads the reply vector as the explosion's centre, and Grunty replies
  a point. Recommendation: rename it in a PS step with the doc fixed.
  **Answered (provisional, D-W5-71, 2026-12-22):** the 5b-4 unit that
  adds M1's catalogue messages also renames `ASK_MODEL` to
  `ASK_EXPLOSION_CENTRE` and fixes its doc: U9 `hag1`, in its first commit (the skeleton with Grunty's state and `Hag1Content`, which opens the `boss.c` batch)
  (§0.3 G7, §0.4).
- **PC-5b4-2 (main's senders). Private constants for 0x9F and 0xB5.**
  `actors::player::states::die` (`DEATH_MESSAGE`) and `party::roster`
  (`PLAYER_REMOVED`) name the two messages privately. Recommendation:
  the senders use the catalogue's constants once U9 adds them.
  **Answered (provisional, D-W5-71, 2026-12-22):** the same unit (U9's
  first commit) switches both senders to `PARTY_DEFEATED` and
  `PLAYER_LEFT` (§0.4).
- **PC-5b4-4 (naming). The battery's services trait.** Main's
  `interactables::battery::BatteryServices` is the factory battery's.
  Recommendation: `Hag1BatteryServices` / `Hag1BatteryWorld`.
  **Answered (provisional, D-W5-72, 2026-12-22):** `Hag1BatteryServices`
  with the bundle `Hag1BatteryWorld` (§0.1, `exit_lift.md` §4).
- **PC-5b4-5 (rule 19a). The walker in Grunty's and the interior's
  bundles.** Two walker calls are bound by 5b-1's `WalkerServices`.
  Recommendation: `Hag1World: Hag1Services + WalkerWorld` and
  `InteriorWorld: InteriorServices + WalkerWorld`, as main's
  `WaspStatueWorld`.
  **Answered (provisional, D-W5-72, 2026-12-22):** as applied (§0.1).

PC-5b4-3 is in `quiz.md` §11, PC-5b4-6 in `lamps.md` §11, PC-5b4-7 in
`exit_lift.md` §11.

The units' own questions continue the numbers: Q-5b4-9 (this plan),
-10 (quiz), -11 (attacks), -12 (lamps), -13 (exit_lift).

## 1. Summary

Gruntilda in the Hag 1 fight. She sits on the machine (her partner),
talks through the dialog and pod cameras, and runs a script of
**phases** (+0x00): each act is "wait for the animation, say the line
once, then start the act" and, when the act reports its end, the next
phase. The acts are the quiz (`quiz.md`), the machine's spin and charge
and the open hatch (`moves.md`), the spell rounds, shell volleys, minion
jumps and carried item (`attacks.md`). Her message hook dispatches the
dialog's endings and cues (`dialog_ended`, `dialog_cue`) to the next act.
The ending: the machine's parts explode in five stages, then the exit
lift lowers. This plan has her kind, the script and its shared helpers
(cameras, lines said once, phases, the ending).

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. The callees' names are their
owners' (§0.3).

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chdiggerboss_entrypoint_0` | – | – | – | the descriptor (§6.1) |
| C2 | `func_80800000`; C9 | the machine's `whir` | by `animation_id`: per animation the sound calls (`kit::audio`); one animation at its end C3 (5); one at its half sets the machine's `whir` | – | each animation id of the table and one other |
| C3 | `func_80800180`; many | `visible`; machine part 5 | `play_animation`; animation ≠ 0 → `visible` set; a partner → `machine::show_part(5, !shown)` | – | animation 0 and others; with and without a partner |
| C4 | `func_80800508`; draw hook | – | the scene pass (`func_800EB854`): 3 → the option menu's draw; 0 → `draw_with_hook(pre_draw_by_message)`; others nothing | – | passes 0 to 3 |
| C5 | `func_80800568`; C11 (`PRE_DRAW`) | `accessory_shown` | `standard_pre_draw`; the mesh group's switch | – | – |
| C6 | `func_808005DC`; C11 (`POSE`) | – | the skeleton's handle (`func_801040A8`, `func_800AE6BC`), C38 | – | [D] `func_801040A8` called with no argument (the register passes the actor) |
| C7 | `func_80800618`; C11, C33, quiz | `accessory_shown` | – | – | the index is always 0 (O5: the parameter dropped) |
| C8 | `func_808008F8`; first update | the block, scale, handlers | flag 'C' set, or map 0x15D entered not by entrance 6 → delete and return; the 15 lines: set game flag → C14; behaviour byte +0x75 bit 1 cleared (`set_in_snapshot(false)`); block 0 made (option menu's size + 0x10C); `set_handlers_enabled(false)`, `set_collision_scale`, `set_scale`; health; `set_target_classes`; C37 (phase 1, animation 1); `quiz::reset`; C29; clear flags 0xA4F, 0xA50 | – | each branch; the flag table's zero entries skipped |
| C9 | `func_80800A4C`; update | the block | C2, C40, `attacks::jump_step`; the phase's step (§6.2); territory bit 3 (`TerritoryFlags::resources_acquired`) → the expression's update | the acts' | **every phase value and one outside** (`_ => {}`) |
| C10 | `func_808019A8`; on remove | – | C23, `quiz::release` (dropped, empty), the jump's release (dropped, empty), C43, C39, `attacks::release_carry_sound`, the expression's release | – | – |
| C11 | `func_80801A04`; message hook | – | §6.3 | – | each message and argument of §6.3; default reply 0 |
| C12 | `func_80801DE0`; C11 (`ACTIVATED`) | many | §6.4 | – | maps 0x15D, 0x19A, other; phases 0x2D, 0x37, other |
| C13 | `func_80802158`; C8, C14 | – | the line's game flag from `GruntyData::said_flags` | – | lines 0 to 14 |
| C14 | `func_80802170`; many | `said[line]` | not said: the game flag (if any) set, marked; returns whether it was said | – | – |
| C15 | `func_808021E8`; C9, attacks | `said[line]` | – | – | the C reads +0xFD + line: the same array |
| C16 | `func_80802228`; many | partner | the marker's actor | – | **panics without a partner** (O9: the C reads through NULL); [D] no result declared |
| C17 | `func_80802248`; many | – | `first_player_outside_transformations(CLOCKWORK_KAZOOIE's mask)`; none → `main_player` | – | – |
| C18 | `func_80802288`; C11 | `visible` | – | – | – |
| C19 | `func_80802298`; C11, attacks | – | the point ahead and above by the scale (order as the original) | – | O6: the out-parameter is the result |
| C20 | `func_80802314`; many | – | `count_set_flags(0xA4F, 2)`, 2 minus it | – | 0, 1, 2 set |
| C21 | `func_80802718`; C11 (`DIALOG_FRAME_SHOT`) | `camera` | the dialog camera's request; granted and the camera not SPEAKER → C24 | – | reply 2 granted, 1 not |
| C22 | `func_80802778`; C24, C26 | `controls_locked` | the pod's start (`_capod_entrypoint_2`, the flags with the C's extra bit); not locked → `set_control_lock(target, true)`, locked | – | – |
| C23 | `func_808027F4`; many | `controls_locked`, `camera` | locked → unlock; camera not FREE → the pod's end, the player camera's release, FREE; returns whether it was not FREE | – | – |
| C24 | `func_80802878`; many | `camera` | FREE → C22 then as POD; POD → the pod's switch, SPEAKER; SPEAKER → C27, the dialog camera's start, the pod's shot | – | the fall-through of the C's `switch` (each mode) |
| C25 | `func_8080290C`; many | – | C26 with her own marker | – | – |
| C26 | `func_80802938`; C25, C47 | `camera` | FREE → C22; then POD; the pod's shot of the subject | – | fall-through as C24 |
| C27 | `func_808029C8`; C11, C24 | – | the framing from `camera_distance`, `look_yaw`, scale, position (order as the original); the dialog camera's three setters | – | – |
| C28 | `func_80802AB8`; C11 (`SHOT_END`) | – | by shot: the next shot; or unlock, warp to map 0x19A, the transition; or line and shot; or flag, front end, camera, C37; or `moves::start_charge` | – | reply 4 for the handled shots, 3 else |
| C29 | `func_80802BE0`; C8, C35 | `camera_distance` | – | – | – |
| C30 | `func_80802C0C`; moves, attacks | – | the target's camera follow, C31 | – | – |
| C31 | `func_80802C40`; C30, moves | – | the player camera's aim at her (500 up) and the sway reference | – | – |
| C32 | `func_80802CB4`; moves | – | the player camera's release | – | – |
| C33 | `func_80802F00`; C9 | – | C37 (animation 2), C24, C7, `lamps::hold_uncollidable`; the main player nearer than 550 → placed on the circle; `set_control_lock(main, true)` | – | the distance on both sides of 550 |
| C34 | `func_80803660`; many | – | `kit::talk` (text, options, her speaker word) | – | the C's result unread: none (O6) |
| C35 | `func_80803694`; C11 (`DIALOG_ENDED`) | phases, quiz | §6.5 | – | each text id of §6.5 and one other |
| C36 | `func_808039C0`; C11 (`DIALOG_STEP`) | the machine's lamps, animation, drill, engine | §6.5 | – | each text and cue |
| C37 | `func_80803BE8`; many | `phase`, moves' parameters | the phase; an animation → C3; four phases set the lamps and the moves' parameters (§6.2) | – | O4: -1 is `None` |
| C38 | `func_80806528`; C6 | – | two bone overrides by `look_yaw`; with a partner whose engine runs: the bob (`engine` bob value, the skeleton's length) on the same two bones | – | engine off and on |
| C39 | `func_808059A4`; C12 | `moves.turn_sound`, `moves.spin_step` | both cleared | – | – |
| C40 | `func_80806300`; C9 | `look_yaw` | SPEAKER → -1; else turn `look_yaw` towards the target (4a's yaw to a player, the angle helpers) and whether within 10 | – | result -1, 0, 1 (unread by C9: kept, O6 not applied: the caller is ported as the C) |
| C41 | `func_808059CC`; C10 | `moves.turn_sound` | `kit::audio`'s loop release | – | – |
| C42 | `func_80806648`; C12 | `round.hit_sound` | cleared | – | – |
| C43 | `func_8080666C`; C10 | `round.hit_sound` | released | – | – |
| C44 | `func_80809150`; C35 | ending | `machine::set_ring(false)`, C37 (phase 0x43, animation 1), flag 0x43, front end, music, the ending's fields reset (stage -1), C46 | – | – |
| C45 | `func_808091E4`; C9 | `ending.stage_timer` | the timer ran out and C46 false → false; else true | – | the stage timer at its end |
| C46 | `func_80809234`; C44, C45 | `ending` | stage += 1 (**wraps** from -1); stage ≥ 5 (unsigned) → stop the music, false; else the duration, the exploder (model, position), stop the previous stage's music (not at 0), start this one's, true | – | stages -1 to 5 |
| C47 | `func_80809310`; C11 (`EXPLODED`) | `ending.exploded`, partner | the exploded part (`MessageReplies::pointer`); C26 with the stage's shot; three exploder settings; C48; the previous part released; a partner → both links cleared, the machine deleted | **Draw:** C48's | with and without a previous part and a partner |
| C48 | `func_808093F8`; C47 | `ending.emitters` | four effects, each freeing the previous emitter; eight sparks on a ring (random radius and height); the sound; the rumble | **Draws:** two per spark, one per random setter | – |

Exceptions: O6 at C19 (out-parameter → result), C34 (result dropped),
C7 (constant index dropped, O5); O9 at C16 (no partner panics). No O7
exception.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| Grunty's data block 0 (0x10C bytes and the option menu) | game state | `Grunty` (T1) with the units' parts; offsets in `src/hag1/mod.rs` and each unit's §4 |
| the overlay's `.bss` `B_8080A300` | game state | `Hag1Content::target_point` (Q-5b4-2) |
| data block 1 | game state | 4a g1's expression |
| `D_80809E44` (descriptor), `D_80809D10` (animations) | initialised data | the descriptor; `GruntyData::animations` |
| `D_80809EE4` (the lines' game flags), `D_80809DB8` … `D_80809E38` (animation sounds) | initialised data | `GruntyData::{said_flags, animation_sounds}` |
| `D_8080A204` with `D_8080A1FE`, `_206`, `_208` (TU note: linker aliases) | initialised data | `GruntyData::ending_stages: [EndingStage; 5]` (O8: one typed table; the C's aliases read the previous record's music and this record's duration) |
| `D_8080A22C`, `D_8080A240`, `D_8080A250` … `D_8080A2B8` | initialised data | `GruntyData::{defeat_particles, defeat_sound}` |

The offsets of the parts were checked against every access in the C:
moves +0x14..+0x3F, quiz +0x40..+0x58, round +0x5C..+0x78, volley
+0x7C..+0x97, hatch +0x98..+0xA3, jump +0xA4..+0xCB, carried +0xCC..+0xD8,
ending +0xDC..+0xF8, accessory +0xFC, lines said +0xFD..+0x10B. No two
views overlap.

## 4. Types

Declarations: `workers/p5/g5b4/src/hag1/mod.rs` (compiled).

- **T1 `Grunty`** (`KindState`, `option_menu()` → `Some(&mut menu)`):
  `phase: Phase` +0x00, `health: u8` +0x02, `carrying: bool` +0x03,
  `hatch_round: bool` +0x04, `camera: CameraMode` +0x08 (`i16`),
  `controls_locked: bool` +0x0A (`i16`, 0/1 only: O4), `camera_distance:
  f32` +0x0C, `look_yaw: f32` +0x10, the parts (§3), `accessory_shown:
  bool` +0xFC, `said: [bool; 15]` +0xFD, `menu: OptionMenu` +0x10C.
  Fixed: the fields and their types; the names (p).
- **T2 `Phase(pub i16)`** (O1: the raw value; the porter names the
  phases as `phase::…` constants by act, §6.2).
- **T3 `CameraMode(pub i16)`**: `FREE` 0, `POD` 1, `SPEAKER` 2 (O2).
- **T5 `Ending`**: `stage: u32` (starts `u32::MAX`, wraps: O1),
  `stage_timer`, `exploded: Option<MarkerId>`, `emitters: [Option<
  EmitterId>; 4]`, `wait: f32` (+0xF8).
- **T6 `EndingStage { shot: i16, music: i16, duration: f32 }`**, **T7
  `GruntyData`**, **T8 `Hag1Data`** (one struct per unit), **T9
  `Hag1Content`**.
- `BoneOverridesRef` is main's (`actors::framework::world`).
- Constants (p names): `MAP_ARENA` (0x19A), `MAP_CAULDRON_KEEP` (0x15D),
  `MAP_INSIDE` (0x18A), `ENTRANCE_FROM_ARENA` (6), `FLAG_HAG1_DEFEATED`
  (0x43), `FLAG_INTRO_SEEN` (0x44), `FLAG_INTERIOR_FIRST` (0xA4F, two
  flags), the HUD items (0x10A health, 0x10B interior targets), the
  text ids of §6.5, the health stages (50, 40), the camera distances.

## 5. Functions (ids F…)

`<W>` is `Hag1World`. Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chdiggerboss_entrypoint_0` | `grunty_info`, `grunty_entry` | ported | C1 |
| F2 | `func_80800000` | `animation_sounds` | ported | C2 |
| F3 | `func_80800180` | `play_animation(world, actor, AnimationIndex)` | ported | C3 |
| F4 | `func_80800508` | `draw(world, actor, &mut DisplayList)` | ported | C4 |
| F5 | `func_80800568` | `pre_draw` | ported | C5 |
| F6 | `func_808005DC` | `pose_bones(world, actor, model)` | ported | C6 |
| F7 | `func_80800618` | `show_accessory(world, actor, shown)` | ported | C7 |
| F8 | `func_808008F8` | `first_update` | ported | C8 |
| F9 | `func_80800A4C` | `update` (with the act helpers of §6.2) | split | C9 |
| F10 | `func_808019A8` | `on_remove` | ported | C10 |
| F11 | `func_80801A04` | `on_message` | ported | C11 |
| F12 | `func_80801DE0` | `activated` | ported | C12 |
| F13 | `func_80802158` | `said_flag(world, line) -> i32` | ported | C13 |
| F14 | `func_80802170` | `say_once(world, actor, line) -> bool` | ported | C14 |
| F15 | `func_808021E8` | `has_said(world, actor, line) -> bool` | ported | C15 |
| F16 | `func_80802228` | `machine_of(world, actor) -> ActorIndex` | ported | C16 |
| F17 | `func_80802248` | `target_player(world) -> PlayerSlot` | ported | C17 |
| F18 | `func_80802288` | `shown(world, actor) -> bool` | ported | C18 |
| F19 | `func_80802298` | `aim_point(world, actor) -> Vec3` | ported | C19 |
| F20 | `func_80802314` | `interior_targets_left(world) -> i32` | ported | C20 |
| F21 | `func_80802718` | `camera_request(world, actor, first, second) -> i32` | ported | C21 |
| F22 | `func_80802778` | `start_pod_camera(world, actor, flags)` | ported | C22 |
| F23 | `func_808027F4` | `end_camera(world, actor) -> bool` | ported | C23 |
| F24 | `func_80802878` | `speaker_camera(world, actor, shot, blend)` | ported | C24 |
| F25 | `func_8080290C` | `pod_shot(world, actor, shot, flags)` | ported | C25 |
| F26 | `func_80802938` | `pod_shot_at(world, actor, subject, shot, flags)` | ported | C26 |
| F27 | `func_808029C8` | `frame_speaker` | ported | C27 |
| F28 | `func_80802AB8` | `shot_ended(world, actor, shot) -> i32` | ported | C28 |
| F29 | `func_80802BE0` | `set_camera_distance` | ported | C29 |
| F30 | `func_80802C0C` | `follow_with_camera` | ported | C30 |
| F31 | `func_80802C40` | `aim_player_camera` | ported | C31 |
| F32 | `func_80802CB4` | `release_player_camera` | ported | C32 |
| F33 | `func_80802F00` | `begin_talk(world, actor, Phase)` | ported | C33 |
| F34 | `func_80803660` | `say(world, actor, text, options)` | ported | C34 |
| F35 | `func_80803694` | `dialog_ended(world, actor, text, argument)` | ported | C35 |
| F36 | `func_808039C0` | `dialog_cue(world, actor, text, cue)` | ported | C36 |
| F37 | `func_80803BE8` | `set_phase(world, actor, Phase, Option<AnimationIndex>)` | ported | C37 |
| F38 | `func_80806528` | `pose_body(world, actor, bones, model)` | ported | C38 |
| F39 | `func_808059A4` | `clear_turn_sound` | ported | C39 |
| F40 | `func_80806300` | `look_at_player(world, actor) -> i32` | ported | C40 |
| F41 | `func_808059CC` | `release_turn_sound` | ported | C41 |
| F42 | `func_80806648` | `clear_hit_sound` | ported | C42 |
| F43 | `func_8080666C` | `release_hit_sound` | ported | C43 |
| F44 | `func_80809150` | `start_ending` | ported | C44 |
| F45 | `func_808091E4` | `ending_running(world, actor) -> bool` | ported | C45 |
| F46 | `func_80809234` | `next_ending_stage(world, actor) -> bool` | ported | C46 |
| F47 | `func_80809310` | `exploded` | ported | C47 |
| F48 | `func_808093F8` | `defeat_effects` | ported | C48 |

48 originals: 47 ported, 1 split (F9). The helpers of F9 are §6.2's.

## 6. The cut

### 6.1 The descriptors

| Kind | update | alt. | draw | remove | handlers | first update | message | blocks |
|---|---|---|---|---|---|---|---|---|
| Grunty | F9 | `do_nothing` | F4 | F10 | std | F8 | F11 | block 0 `Grunty` (0x10C + the menu), block 1 the expression |
| machine (0x203) | `machine.md` | `do_nothing` | `machine.md` | `machine.md` | std | `machine.md` | `machine.md` | block 0 `machine::Hag1` (0xEC) |

### 6.2 The update (F9, 532 lines: split)

`update` runs C2, C40, `attacks::jump_step`, then the phase's step,
then the expression. The phases come in pairs: a **talk phase** waits
for the animation to end, then `say_once(line)` decides between saying
the line (`set_phase(next)`, `pod_shot` or `speaker_camera`, `say`) and
starting the act at once; the **act phase** runs the act's step
(`quiz::update`, `moves::spin`, `moves::charge`, `attacks::volley_step`,
`attacks::round_step`, `moves::hatch_open`, `attacks::carry_step`, C45)
and, on its end, sets the next phase (for the round: result 1 or 2 by
`health` against the stage limits 50 and 40). The ending's last phases
use `ending.wait`, the main player's interrupts, the replay mode
(`SessionWorld`) with the front end, or the line at the warp.

The cut (p): `update` keeps the prologue, the `match` and the epilogue;
the arms call one helper per act family, each under 80 lines:
`intro_step` (phases before the first quiz), `quiz_step`, `move_step`
(spin, charge), `volley_step`, `round_step`, `hatch_step`, `carry_step`,
`ending_step`. The porter names the phases (`phase::…`) after the act
and its half (`QUIZ_1_TALK`, `QUIZ_1`, …) from the C's arms; the C's
`switch` has no default and falls from the last case into the next
(kept: one arm with both bodies in order).

### 6.3 The message hook (F11)

| Message | Argument | Call; reply |
|---|---|---|
| `MAP_LOADED` (0x49) | – | spawn the machine at her (`spawn_at_actor`), link both partners; 1 |
| `DIALOG_FRAME_SHOT` (0x57) | two halfwords | C21's reply |
| `OPTION_EVENT` | index, event (halfwords, P2-139) | `quiz::option_event`; 1 |
| `ACTIVATED` | – | C12; 1 |
| `SHOT_END` | the shot | C28's reply |
| `DIALOG_ENDED`, `DIALOG_STEP` | text, argument (halfwords) | C35, C36; 1 |
| `DIALOG_AIM_YOURSELF` | – | C27; 1 |
| `PRE_DRAW`, `POSE` | the model | C5, C6; 1 |
| `SHOT` | the marker | `carrying` → `attacks::shot_while_carrying`, else `attacks::shot`; 1 |
| `AFTER_LOOP` | 0, 1/2, 4, 5 | `attacks::cast_spell`, `launch_shell(side)`, `launch_minion`, `take_item`; any other argument: 1 |
| `PLAYER_DIED` | – | not replay → 0; else `speaker_camera`, line; 1 |
| `PARTY_DEFEATED` | – | the four lamps off, music, `accessory_shown` off, then by C18 (the C's test of `visible`, under the bit's owner name with a doc line on its use here, P2-20): set → C37 (one phase), else C37 (another); 1 |
| `RESOURCES_ACQUIRED`, `_RELEASED` | – | the expression's create, release; 1 |
| `TARGET_POINTS` | – | `drawn_this_frame()` (activity +0x7C bit 12) and C18 → `target_point` := C19, the reply `ReplyRef::Hag1TargetPoint` (P1-22; Q-5b4-2; missing on main, §0.3 G1); 1 |
| `EXPLODED` | – | C47; 1 |
| `ASK_EXPLOSION_CENTRE` (0x8D, global; D1; main's `ASK_MODEL` until renamed, §0.4) | – | the vector register := position + 250 up; 1 |
| `PLAYER_LEFT` | – | `attacks::player_left`; 1 |
| other | – | 0 |

### 6.4 The activation (F12)

Three branches by the map: Cauldron Keep (0x15D) and the arena (0x19A)
each with its first-visit line (flag 0x44), intro text, music and
`LOWER_LIFT` to the exit lift; back from inside the digger (phases 0x2D
and 0x37): C20, the hatch's lamps relit (`moves::relight_lamps`),
`attacks::reset_jump`, C42, C39, the engine and drill modes, the next
phase.

### 6.5 The dialog dispatch (F35, F36)

`dialog_ended` maps each text id to the next act's start (§6 of the act
units: `moves::start_spin`, `quiz::start`, `attacks::start_volley(n)`,
`attacks::start_round(n)` with `set_goes_on`, `allow_jumps`,
`machine::set_exhaust_mode`, `attacks::start_carry`, `ready_throw`,
C44, warps, front end). `dialog_cue` maps (text, cue) to the machine's
lamps, animation, drill and engine modes. Both are one `match` on the
text id, each arm one to four calls: no helper (p); the text ids are
named constants (`text::…`).

## 7. Idioms

- `func_80802228` and `func_808026F8` are K&R functions without a
  `return`: the result is the callee's register ([D]); ported with a
  result.
- `set_phase`'s -1 is "no animation" (O4); `speaker_camera`'s and
  `pod_shot_at`'s `switch` fall through on purpose (each mode does the
  later modes' work).
- The C's halfword packing of `OPTION_EVENT`, `DIALOG_*` and
  `DIALOG_FRAME_SHOT` arguments is undone in the hook (4d L4's
  `message_option_owner` packing).

## 8. Names

| Original | Name |
|---|---|
| `chdiggerboss` kinds | **Grunty** (Gruntilda), the **machine** (the Hag 1 digger) |
| Grunty +0x00 | the **phase** |
| +0x02, +0x03, +0x04 | **health**, **carrying**, the **hatch round** |
| +0x0C, +0x10 | the **camera distance**, the **look yaw** |
| +0xFC, +0xFD.. | the **accessory** (mesh group 5), the **lines said** |
| `func_80802248` | the **target player** (not the Clockwork Kazooie) |
| flags 0xA4F, 0xA50 | the **interior targets** (set inside the digger, outside the group) |

## 9. For the specification and the adapter

- **State:** `Grunty` by offset (§3), the partner link, `visible`,
  behaviour bits, `target_point`; the machine's block where Grunty
  writes it.
- **Cases:** every phase (and one outside); every message and
  `AFTER_LOOP` argument; `SHOT_END` with each handled shot; each
  `DIALOG_ENDED` text and `DIALOG_STEP` pair; the activation's three
  branches; the ending's stages -1 to 5; health at 50 and 40 and one
  each side; the camera modes 0 to 2 for C23, C24, C26; the main player
  at 550 (C33).
- **Stubs (O13):** `kit::talk` (C34) returns a value the plan drops;
  the pod and dialog cameras return as their owners say; the scene pass
  (C4) 0 to 3.
- **Panics:** C16 without a partner (the specification never has one
  missing while Grunty runs).
- **Draws:** C48.

## 10. Considered and rejected

- **The phases as an `enum`:** the C stores and compares the raw `i16`
  and some arms fall through; a newtype keeps the values the oracle
  compares (O1).
- **One bundle per file:** the files are one module (the mapping's);
  their bundles would be the same.
- **O3 views over Grunty's block:** the parts do not overlap (§3).
- **The acts as Grunty's sub-kinds or a trait:** every act is called
  from the one script with different arguments; plain functions.
- **`CAMERA_REQUEST` for 0x57** (the planner's name): rejected by P1-03;
  the message is the global `DIALOG_FRAME_SHOT` (main's name).
- **`DIALOG_CUE` for 0x2F** (cited as 4a g3's): rejected by P1-03 and
  P4-06 (a citation slip); 4a g3's name is `DIALOG_STEP`.

- **`ASK_MODEL` for 0x8D** (4d L5 N3's wave-4 name, and for Grunty a
  module alias): replaced by the coordinator's D1 (round 2,
  2026-12-13): the exploder asks its source for the explosion centre;
  the global name is `ASK_EXPLOSION_CENTRE`, no module alias.

## 11. Open questions

(The group's questions Q-5b4-1 to -8 are in §0.5; this unit's own:)

- **Q-5b4-9. The `PARTY_DEFEATED` branch tests `visible` (C18)** to
  choose between two phases. That reads as "the replay runs" elsewhere;
  the C's test is the lifecycle halfword's bit 0. Planned as the C
  (C18); the author confirms the meaning for the name.
  **Answered (2026-12-12, P2-20):** keep the C's test under the bit's
  owner name (`visible`, 4a's), with a doc line on its use here (§6.3);
  the author may name the branch.

## 12. Checks

- [x] All 48 functions read in full; each once in §5.
- [x] Draws C48; stop C16 (panic); wrap C46.
- [x] F9 split (§6.2); no other function over 80 lines.
- [x] No values of data; text ids, maps and flags are code literals.
- [x] Declarations compile (`src/hag1/mod.rs`).
- [ ] Not checked: the phases' names (porter, §6.2); the 4d names of
      the pod's and dialog camera's entry points; [D] C6, C16.

## Group report

Group 5b-4 (Hag 1 without its minions), planner run of 2026-11-21.
**State: done.** Nine units, 197 functions, every one planned;
declarations compile in `workers/p5/g5b4` (`cargo check`, clean;
`scripts/cover.py`: 191 declared, the six others merged or dropped).

### Per unit

| Unit (plan) | Planned | Merged | Split | Deferred | Dropped | O6/O7/O9 exceptions (rule) | Own questions | Compiled | Not checked |
|---|---:|---:|---:|---:|---:|---|---|---|---|
| `claude-workspace/wave5/plans/5b-4/hag1.md` | 48 | 0 | 1 (F9) | 0 | 0 | O6 at C19, C34, C7 (O5); O9 at C16 | Q-5b4-9: `PARTY_DEFEATED` tests `visible` | yes (`src/hag1/mod.rs`, `src/group.rs`) | phase names; 4d entry names; [D] C6, C16 |
| `.../5b-4/quiz.md` | 13 | 0 | 0 | 0 | 1 (empty release) | O6 at C8; O9 at C8 (a group outside 0..2) | Q-5b4-10: the timer hook's owner argument | yes (`src/hag1/quiz.rs`) | the menu's 4d entry names |
| `.../5b-4/moves.md` | 12 | 0 | 1 (F6) | 0 | 0 | none | – | yes (`src/hag1/moves.rs`) | the arena bound's specials |
| `.../5b-4/attacks.md` | 29 | 0 | 0 | 0 | 1 (empty on-remove helper) | O5 at C6; O9 at C1, C18, C22, C25 (absent spell, minion, item) | Q-5b4-11: the reward drop's kit calls | yes (`src/hag1/attacks.rs`) | the 4c interrupt names; [D] C11 |
| `.../5b-4/machine.md` | 33 | 1 (the tread callback F33, Q-5b4-7) | 0 | 0 | 0 | O9 at C9, C23 (stale follower and deflector handles) | – | yes (`src/hag1/machine.rs`) | [D] C3, C12, C13; the companion's kind |
| `.../5b-4/engine.md` | 18 | 0 | 0 | 0 | 0 | none | – | yes (`src/hag1/engine.rs`) | the sprite animator's names |
| `.../5b-4/lamps.md` | 12 | 0 | 0 | 0 | 0 | none (wrap at C4) | Q-5b4-12: the halo's duplicated test | yes (`src/hag1/lamps.rs`) | the occlusion probe's names |
| `.../5b-4/shell.md` | 12 | 0 | 0 | 0 | 0 | O6 at C8 | – | yes (`src/hag1/shell.rs`) | – |
| `.../5b-4/exit_lift.md` | 20 | 1 (the lift callback F7, Q-5b4-7) | 0 | 0 | 2 (the follower's empty update and message hook) | O6 at C12; O9 at C16 (wrap at C10) | Q-5b4-13: the interior's countdown wraps | yes (`src/hag1/{exit_lift, interior, battery, follower}.rs`) | [D] C6, C14 |

"Planned" counts the functions of the unit (merged and dropped ones are
named in its plan's §5). O7: no exception in the group.

### For the group

- **Shared types** (`workers/p5/g5b4/src/group.rs`, §0; the draft crate's,
  not ported: on main the services traits of §0.1, main's types of §0.6
  and the missing items of §0.3 replace them): the base bundle
  `BossWorld`, the `bundle!`/`hooks!` macros, the message names of
  §0.4, `SoundDesc`, `LoopSound`, `ProbeId`, `AnimatorId`, `TimerSlot`,
  `TransformationId`, `VertexField`, `LeafKernel` and `MeshKernelWorld`
  (Q-5b4-7, P1-21), the `ReplyRef` stand-in with `Hag1TargetPoint`
  (Q-5b4-2, P1-22), the stand-ins of 5b-1's walker calls
  (`ai`); in `hag1/mod.rs` `Hag1Content`, `Hag1Data`, `Grunty`, `Phase`,
  `CameraMode` that every `boss.c` unit uses. `local.rs` and
  `stand_ins.rs` are copies of 5b-3's crate (`ContentWorld` changed to
  `bosses`).
- **Questions against interface plans:** Q-5b4-1 (5-0's message table),
  Q-5b4-2 (stage F `ReplyRef`, 4b g3), Q-5b4-3 (5a-1, 4b flags),
  Q-5b4-4 (5b-1), Q-5b4-5 (4b g2, stage F), Q-5b4-6 (the mapping, 5-0
  registry), Q-5b4-7 (4b-4), Q-5b4-8 (stage F, L1). The units' own:
  Q-5b4-9 (`PARTY_DEFEATED` tests `visible`), Q-5b4-10 (4b timers: the
  hook's owner argument), Q-5b4-11 (the wave-5 owners of `ch/bounce.c`
  and `ch/baddiesetup.c`: the reward drop's calls), Q-5b4-12 and
  Q-5b4-13 (porter checks: the halo's duplicated test, the interior's
  wrapping countdown).
- **The cut** (lines from the mapping):

| Unit | Rust modules | TUs (lines) | Functions |
|---|---|---|---:|
| hag1 | `bosses::hag1` (`mod.rs`) | `ch/digger/boss.c` part | 48 |
| quiz | `bosses::hag1` (`quiz.rs`) | `boss.c` part | 13 |
| moves | `bosses::hag1` (`moves.rs`) | `boss.c` part | 12 |
| attacks | `bosses::hag1` (`attacks.rs`) | `boss.c` part | 29 |
| machine | `bosses::hag1` (`machine.rs`) | `boss.c` part | 33 |
| engine | `bosses::hag1` (`engine.rs`) | `boss.c` part | 18 |
| lamps | `bosses::hag1` (`lamps.rs`) | `boss.c` part | 12 |
| (`boss.c` together) | | 5,196 | 165 |
| shell | `bosses::hag1::shell` | `bossshell.c` 229 | 12 |
| exit_lift | `bosses::hag1::{exit_lift, interior, battery, follower}` | `bossdoor.c` 161, `bossinterior.c` 112, `bossbattery.c` 120, `bossdeflect.c` 56 = 449 | 20 |
| **Total** | 6 mapping modules, 7 kinds (with the bomblet) | 5,874 | **197** |

- **Plan paths:** `claude-workspace/wave5/plans/5b-4/{hag1, quiz, moves,
  attacks, machine, engine, lamps, shell, exit_lift}.md`; §0 and this
  report in `hag1.md`.
- **§3 documents read in full:** the three briefs (`group_5b_4.md`,
  `group_b3_common.md`, `planner_brief.md` below its first `---`);
  `STAGE_F_RECORD.md`; 5-0's `INTERFACE.md`; 4a's `INTERFACE.md` (with
  §15–§17); 5b-2's `REPORT.md`; 5b-3's `anemone.md` (§0 and the group
  report); PORTING_GUIDE §3, §6–§8; VERIFICATION §3–§4; REVIEW_CRITERIA
  §4–§5; ARCHITECTURE §4.3–§4.8, §4.12–§4.16 and the decision log. Read
  in part (the rows the group uses): 4d `option_menu.md`, 4d L5
  `lights.md`, 4b `timers.md` §3, 4b g4 `progress.md` (mesh kernels),
  4c `INTERFACE.md` (transformations), 5b-1 `walker.md` and
  `flyers_minions.md`, QUESTIONS_W4_W5 (the grills).
- **Not done:** nothing in scope. No function was checked against the
  assembly beyond the [D] items named in the plans. Deferred by the
  brief: other wave-5 groups (the 0x50A deflectors, the carried item
  0x4F6, the spell 0x4F2, actor 0x178), registry rows (Q-5-7), wave-4
  modules.
