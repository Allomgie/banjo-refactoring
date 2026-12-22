# Plan: `actors::enemies::{minjo, crystal_baddie}` (from `ch/bad/jinjo.c`, `ch/crystalbaddie.c`; decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `WOKEN` → `Message::POSSESSED` (1); `LEFT_BEHIND` → `Message::RELEASED` (2); `OFFSET_QUERY` → `Message::ATTACH_POINT` (0x97); `POINT_QUERY` → `Message::ATTACH_POINT` (0x97) (the message constants only; a state-change reason `WOKEN` stays). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-2 (2026-12-22):** aligned to main as checked out in worker w7 (the names below are main's) and to 5b-1's checked API; the changes (old → new), the items main lacks (M1…) and the open points (PC-5b2-…) are in `claude-workspace/wave5/coord/plancheck/PC_5b-2.md`.

> **PROGRESS NOTE (group planner 5b-2; a resumed run starts here)**
>
> - **State (2026-11-21): done.** All seven plans are written; the
>   declarations are in `workers/p5/g5b2/src` (one file per unit) and
>   `cargo check` is clean. The full report went to the coordinator in
>   the hand-back (the tool refused a `REPORT.md` file here).
>   The crate builds against a `vendor/` copy of the snapshot's crates,
>   because the snapshot's `bt-audio/src/engine/sndplayer.rs` is
>   zero-filled (restored there from the main checkout).
> - **The cut into units** (188 functions, 7,009 lines by the mapping's sums):
>
> | Unit (plan) | Rust modules | From | Functions | Lines of C |
> |---|---|---|---:|---:|
> | `minjo.md` (this plan) | `enemies::minjo`, `enemies::crystal_baddie` | `ch/bad/jinjo.c`, `ch/crystalbaddie.c` | 27 | 868 |
> | `flower_baddie.md` | `enemies::flower_baddie`, `enemies::seaweed_baddy`, `enemies::plant_baddies` | `ch/flowerbaddie.c`, `ch/seaweedbaddy.c` | 25 | 912 |
> | `shovel.md` | `enemies::shovel`, `enemies::nuts_and_bolts` | `ch/newshovel.c`, `ch/nutsnbolts.c` | 29 | 1,068 |
> | `armoured_caveman.md` | `enemies::armoured_caveman`, `enemies::biggafoot` (with `::projectile`) | `ch/armouredcaveman.c`, `ch/biggafoot.c` | 29 | 998 |
> | `robot.md` | `enemies::robot` (head, walker, controller) | `ch/factory/robot.c` | 33 | 1,320 |
> | `oil_drum.md` | `enemies::oil_drum`, `enemies::toxic_cloud` | `ch/factory/drums.c`, `ch/factory/toxiccloud.c` | 23 | 1,196 |
> | `one_armed_bandit.md` | `enemies::one_armed_bandit` (with `::projectile`) | `ch/onearmbandit.c` | 22 | 647 |
>
>   No unit calls another; any order of porting. Each unit is one porter's
>   work (the robot alone, 33 functions, is the largest).
> - **Read in full:** the three briefs; 5-0's `INTERFACE.md`;
>   `QUESTIONS_W4_W5.md` (the items of this group); 5b-1's six plans
>   (`walker.md` §0 whole, the others' §2 to §8); the mapping entries of
>   the twelve TUs; the C of all twelve TUs (data initialisers hidden by
>   `rd.py`). Of 4a: `INTERFACE.md` §2, §4, the function tables of g1
>   (animation, body, model, presentation, expression), g2
>   (spawn_respawn), g3 (route, chase, joy, util, find, talk, sense,
>   contact). Of 4b-2: `physics_steps.md`, `physics.md` (the move and
>   push functions). Of 4d: `l5/exploders.md` §2, §5; `l1` (the pod
>   functions); `l9` (deflect); the rows of the other callees by grep.
> - **Not read:** the interface plans beyond the rows of this group's
>   callees; `STAGE_F_RECORD.md`; ARCHITECTURE, PORTING_GUIDE,
>   VERIFICATION. No function was checked against the assembly; the
>   asm-only and doubtful places are marked [D] in the plans.
> - **Tools** (`workers/p5/g5b2/tools`, run with `wsl.exe -d ubuntu --
>   bash|python3 <file>`): `tus5b2.py -v` (the mapping entries),
>   `mapfns.py` (each TU's functions), `callees.py` (the callees with the
>   first plan rows naming each, output `out/callees.txt`), `ported.sh`,
>   `inplans.sh <names>`, `defin.sh <names>`; C read with
>   `p5/g5a1/tools/rd.py`.
> - **Answers applied (2026-12-12):** the catalog's answers
>   (`wave5/QUESTIONS_W5.md`) for all seventeen ids Q-5b2-1..17 of the
>   group, in this plan and the six unit plans, and P1-07 (the robot's
>   `TannoyWorld`), P4-07 (the second look) and P4-09 (messages 1 and 2)
>   where they touch the group; the scratch crate follows. **Open:**
>   nothing of the group's own; waiting on others: the names of stage F's
>   neutral accessors (P1-17, P1-18: the 4a plan check) and of messages 1
>   and 2 (P4-09: 6-3).

## 0. For the whole group (read with every plan of 5b-2)

### 0.1 The pattern

The group is 5-0's family of the **route walkers and chasers**: twelve
kinds (with two projectiles and the robot's three, sixteen descriptors)
that follow a route or chase the player with `kit::route`'s steering, and
fall back on `kit::joy` when a player drives them. There is **no library**
(R-lib does not apply): each module is one kind (or a kind with its
projectile) after 5-0's K2, with private hooks named by the original's
aliases.

- **Files.** Each module is the mapping's target below
  `crates/bt-game-content/src/actors/enemies/` (`actors/enemies.rs` exists on main);
  code shared by two kinds goes below a mapped kind (standing placement rule, 2026-12-19).
- **The local block** (+0x18, 0x20 bytes) of every kind that moves is
  `Motion` (R-motion; `impl KindState for Motion` is in the core, D-W5-60, added by 5b-1's walker unit). It is read with `local_mut::<W, Motion>`, copied
  out around a move and stored back (K5). A kind that keeps its own
  values in `Motion`'s slots gets **private O3 views** over them
  (`fn target_speed(&Motion) -> f32`, `fn set_target_speed(&mut Motion,
  f32)`), as 5b-1's dinosaur does; §0.2 lists them. The anchor is the
  point the steering step heads to (`SteerOptions`' anchor bit,
  Q-g3-13): the chasers write the player's position into it each frame
  (`PlayerSense::position`), the returners their home.
- **Data block 0** holds the kind's `SteerResult` (0xC bytes, 4a g3)
  and the kind's words behind it, as one struct per kind (`Minjo`,
  `CrystalBaddie`, …), each `impl KindState`, held in the actor's `KindBlock` and read with `block`/`block_mut::<W, T>` (`actors::framework::local`, 5-0 §3; main's walking beehive is the
  precedent). "The block copy" is the steering step's
  `SteerBlock` copied into the kind's word on a turn frame and passed to
  `turn_after_step` on every frame: typed `SteerBlock` (the C widens the
  halfword into a word; nothing reads the upper half).
- **The route's result** is reset with `SteerResult::reset()` (`kit::route`; main's form takes no position: the original's third argument is not read).
- **The exploder of `EXPLODED` and `SKELETON_EXPLODED`** ("the message's pointer" in the rows):
  `MessageReplies::pointer`'s `ReplyRef::Marker`, then `ActorArray::of_marker`; both lie inside `ActorWorld`, so they
  are called directly (rule 19a). Main's `BreakServices::exploder_of_message` is the same pair kept as a services
  method before rule 19a.
- **Specifications (§9 of each plan).** A "Stubs" line is read with rule 19a: a callee whose port item's bound lies
  inside `ActorWorld` (the route kit's `is_turn_frame`, the player sense, `set_collidable`, the messages, …) runs for
  real and the case holds the state it reads; only the services methods are stubs.
- **The steer block** (the repeated sequence): on a turn frame
  (`kit::route::is_turn_frame`) the target yaw to the anchor
  (`yaw_towards`), `steer(…)` and the block copy; every frame
  `turn_after_step`, the speed approached to the target speed, a move.
  The kinds differ in the options, the numbers, the move word and the
  speed's source; it is **not** shared across modules (§10).
- **States** are `AnimationIndex` constants in each module (`state::…`);
  a `match` on the state number ends with `_ => {}` (Q-5-9: the
  specification runs all 64 values). The enter-state functions call
  `play_animation` first, as the C does.
- **Driven** is lifecycle bit 29 (`player_driven`, kit::joy): every kind
  of the group has a driven branch (`stick_strength_or_yaw`, `steer_by_stick`,
  `button_frames`); a C null pointer for the yaw becomes a dummy local
  with `StickYawOptions` 0 (nothing is written).
- **Descriptors** (§6.1 of each plan): 5-0's slots. The standard values:
  spawn `construct_from_argument` (`func_80107C2C`), alternative update
  `subsystems::paths::follower::follow_path::<W>` (`func_80105834`; bound `PathsEnv`, as main's `slab_door`), handlers
  `Some(HandlersRef::DAMAGEABLE)` (place 3, `damageable_handlers`, `func_80108ED0`; the group needs no place of its own), draw `set_standard_draw`
  (`func_80101870`) or `draw_with_message_setup` (`func_801018A4`).
- **Messages** are `Message` constants with the sender's names (P2-18);
  a number with more than one meaning is a module constant
  `<module>::messages::NAME` of the module that defines the meaning
  (P1-01); §0.4 lists the ones the group reads. A hook's reply is `i32`;
  "reply 1" means handled, the `default` arm replies 0.
- **Bundles** (K3): each module declares `pub trait <Module>World` with
  a blanket impl over the service traits it reaches (K4). Read with the erratum (rule 19a): the bound is a narrow
  `<Module>Services: ActorWorld + ContentWorld` with one method per callee whose port item's bound lies outside
  `ActorWorld`, and `<Module>World` is its bundle (main's `BeehiveServices` of the walking beehive is the nearest
  precedent). A callee an existing trait already has keeps that trait's name and signature
  (`HitWorld::queue_reward_spawn`, `HitWorld::play_in_channel`, `BreakServices::next_float_in`, `SessionWorld::in_replay_mode`, …).
- **Data** (K6): each module's ROM tables are `<Module>Data` in
  `Content::enemies` (the `Enemies` struct is empty on main: each unit adds its fields); code literals are named
  constants (no values in the plans). Each kind's `entry<W>() -> KindEntry<W>` names its data with
  `KindEntry { data: kind_data(overlay, address) }` (D-W5-42; main's helper is `crate::interactables::kind_data`,
  crate-visible, as the walking beehive uses it).

### 0.2 Flag views and fields this group names or needs (R-bit, L1)

| Where | Bits | View | Owner | Readers / writers in the group |
|---|---|---|---|---|
| lifecycle +0x64 | 29 | `player_driven()` | kit::joy (4a g3) | every kind |
| | 24 | `LifecycleFlags::lifecycle_bit_24`/`set_lifecycle_bit_24` (D-W5-9), read through each kind's private view `alert` (as 5b-1's walker) | main | cleared by the shovel, the crystal (shot), the robot walker (death), the bandit (death) |
| | 20 | `LifecycleFlags::kind_latch` (private views) | main (D-W5-8) | the caveman ("flag set once"), the robot controller ("refreshed"); cleared by the byte write `&= ~0x10` |
| | 19 | `LifecycleFlags::kind_latch_2`/`set_kind_latch_2` | main (D-W5-8) | the caveman, the biggafoot ("dialog said once"), the toxic cloud ("air timer running"), each through a private view |
| | 31, 30 | `blocks_routes`, `chases` | 4a g3 | cleared by the minjo's death |
| | 16 | `visible` | 4a g3 | the flower, the seaweed |
| behaviour +0x74 | 15..7 | `placement_value()` (the variant) | 4a g2 | the drums (cap), the robot (controller's number), the bandit (slot), the caveman (flag number) |
| | 24 | `BehaviourFlags::burning` (D-W5-61; added by 5b-1's walker unit) | core | the robot walker's draw |
| | 17 | `BehaviourFlags::in_snapshot`/`set_in_snapshot` (main: the snapshot decides on it; a framework decider's bit keeps its name, D-W5-8) | main | the caveman clears it on defeat, its only use (the beaten caveman leaves the snapshot); no private view |
| presentation +0x78 | 2 | `PresentationFlags::presentation_bit_2` (D-W5-9), read through each kind's private view `suspended` | main | the minjo, the drums, the bandit, the robot walker, the toxic cloud |
| | 5 | `PresentationFlags::overlay_resident` (main's name; D-W5-56: read through a private view) | main | the toxic cloud (placed clouds start visible; skipped by the nearest-cloud search), the robot walker (placed or spawned), each through a private view `placed` |
| territory +0x70 | 16 | `TerritoryFlags::territory_bit_16`/`set_territory_bit_16` (D-W5-9 neutral form; missing on main, `respawn.rs` writes the bit raw) | the shovel unit adds it (D-W5-70) | the nuts clear it on death and when left behind, with `alert` and `blocks_routes` (4a g2's "presence bits"): a private view `set_present(bool)` (P) over the accessor |
| activity +0x7C | 12 | `ActivityFlags::drawn_this_frame` | main | the toxic cloud, the bandit |
| territory +0x70 | 15..10 | the state number | 5-0 | every kind |
| | 31..25, 9..4 | the territory group and volume | 4a g2/g3 | the minjo's death clears the group's top bits |
| | 0 | the actor's sounds are 3D (4a g1) | 4a g1 | – |
| ids +0x6C | 8..0 | `ActorIds::kind_value`/`set_kind_value` (D-W5-9) | main | the biggafoot (a stomp counter), the drums (the block copy, **wraps** to nine bits: Q-5b2-15) |
| actor +0x3C | – | the **partner** (Q-5-5) | 5-0 | the biggafoot and its projectile; the robot's three kinds |
| actor +0x58 | – | `timer` (T25) | 5-0 | every kind |
| actor +0x5F | – | `loop_sound: Option<SourceId>` | 4a g1 | the minjo, the robot walker, the drums |
| marker +0x24 | 15..6 | the marker's kind (`MarkerPacked::set_kind`) | 4a | the minjo (the attack kind while the burst timer runs) |

The `Motion` views (O3, private to each module):

| Module | Slot | View |
|---|---|---|
| minjo | `velocity.y`, `velocity.z`; `anchor` | target speed, full (level) speed; the player's position (chase) or home (return) |
| crystal_baddie | `velocity.y`; `anchor` | target speed; the player's position |
| oil_drum | `target_pitch` (actor) | the target speed (an actor field, not `Motion`; the drums' own view) |
| armoured_caveman | `velocity.x`, `velocity.y` | the flag number and the instance as integers (T26 `word_of`) |
| biggafoot | `velocity`, `vertical` | the stomp wobble; the run-off |
| seaweed_baddy | `target_pitch` (actor) | the turn speed |

### 0.3 Demand of the group (R-up)

| Item | Original | Owner | Planned as | Units |
|---|---|---|---|---|
| D1 | lifecycle bit 19's neutral accessor | on main | `LifecycleFlags::kind_latch_2`/`set_kind_latch_2`; the kinds wrap it in private views | caveman, biggafoot, toxic cloud |
| D2 | `func_800D1254` (`core2/1EA9160.c`, the collectible registry; called every frame with a moving point) | on main (`CollectiblesWorld`) | `CollectiblesWorld::move_collectible(item: CollectibleRef, position: &Vec3)` (the item is `CollectibleRef::new(index, category)`) | robot |
| D3 | `func_8010C3A8` result | on main | `physics::steps::move_actor_scaled(world, actor, &mut Motion, steps, speed_scale) -> MoveResult` | all movers |
| D4 | the contact messages' argument as the other marker | on main | `deferred::word_marker(argument as u32) -> Option<MarkerId>`; a missing marker panics with `.expect` (Q-5b1-14; as main's beehives) | all hooks that read 0x3E/0x3F/0x40 |

The units' other services are existing functions of their owners,
reached through stand-in traits in the declarations (no new demand):

| Trait (declarations) | Items | Owner | Unit |
|---|---|---|---|
| `RobotServices` | `electric_zap(actor, position: &Vec3)` (`subsystems::effects::electric_sparks::electric_zap`, bound `ElectricSparkBounds`; as main's `ElectricFenceServices::electric_zap`) | 4d (on main) | robot |
| `TannoyWorld` (P1-07: the bundle `SoundWorld + CutsceneWorld`) | `tannoy::announce(world)` (on main, D-W5-20; the bundle names `TannoyWorld` as main's `WallCrusherSwitchWorld` does) | on main | robot |
| `WaterWorld` | `enter_water(water: WaterType)`, `leave_water()` (`actors::player::vitals::air`, bound `AirBounds`: services methods) | 4c (on main) | toxic cloud |
| `DeflectWorld` (with `KeepOutMask`) | `physics::deflect::keep_out_of_cylinder(world, centre, y_max, y_min, radius, mask) -> KeepOutMask` | 4d (on main) | still seaweed |

The unnamed bits the units found: behaviour bit 17 (Q-5b2-11, the caveman)
is main's `in_snapshot`; territory bit 16 (Q-5b2-10, the nuts) has no view on
main: the shovel unit adds the neutral accessor (D-W5-70); §0.2.

### 0.4 Messages the group reads (P2-18: the sender's names; P1-01, P1-03)

"Global" is stage F's `Message`; "mod" a module constant (P1-01 rule 2).

| Id | Name | Owner | Notes |
|---|---|---|---|
| 0x01, 0x02 | `POSSESSED`, `RELEASED`, global (catalogue) | 6-3 | territory wake and leave; sender: Bottles' revenge (`ch/evilspirit.c`, wave 6, 6-3); the erratum of 2026-12-19 |
| 0x0A | `biggafoot::messages::PROJECTILE_LANDED` (P), mod | this group (the biggafoot's projectile is the sender) | 0x0A has no global name (P1-03); main keeps 0x0A's other meanings as module constants too (`mumbo_pad::MUMBO_CAST`, `jiggy::bits`' `SHOW_PIECES`) |
| 0x0B | `SHOT_END`, global | 5a-1 | the biggafoot |
| 0x0E | `POD_NODE_REACHED`, global (catalogue) | the pod | the biggafoot |
| 0x0F, 0x90 | `SKELETON_EXPLODED`, `EXPLODED`, global | 4d L5 | the shovel; the crystal, seaweed, bandit, flower, robot |
| 0x1F | `PRE_DRAW`, global | 4a g1 (W4) | 4d L5's `POSE` is not used (P1-03) |
| 0x29, 0x2A | `RESOURCES_ACQUIRED`, `RESOURCES_RELEASED`, global | catalogue | the robot controller |
| 0x2E | `DIALOG_ENDED`, global | catalogue | the biggafoot, the robot controller |
| 0x30 | `DIALOG_CHOICE`, global | 4a g3 (W4) | the caveman's count reply (P1-03; not `COUNT_QUERY`, §10) |
| 0x38 | `ICE_CHUNKS`, global | catalogue | every kind with an ice list; the reply is `set_pointer(Some(ReplyRef::IceChunks(…)))` with the kind's `<Module>Data::ice_chunks: IceChunksRef` (main's walking beehive) |
| 0x3D | `AFTER_LOOP`, global | 4a g2 (W4) | the deferred message's arrival |
| 0x3E, 0x3F, 0x40 | `TOUCHED`, `STRUCK`, `SHOT`, global | 4a g3 (W4) | 5a-1's `TOUCHED`/`HIT` for 0x3F/0x40 rename (P1-03) |
| 0x4D | `FELL_OUT`, global (catalogue) | the steps | the minjo (0x4D is not `Message::DISMISS`, P1-03) |
| 0x52 | `DIALOG_AIM_YOURSELF`, global (catalogue; the dialog camera asks whether the actor aims it itself) | `gc/dialog/camera.c` | the biggafoot, the caveman |
| 0x8E | `nuts_and_bolts::messages::LAUNCHED`, mod | not in main's catalogue: the shovel unit declares it in the receiver's module (P1-03; D-W5-70) | the nuts |
| 0x8F, 0x93, 0x95 | `RESPAWN_STATE`, `REMOVING_ALL`, `ACTIVATED`, global | catalogue | – |
| 0x94 | `LOOK_ANGLES`, global | catalogue | the shovel |
| 0x97 | `ATTACH_POINT`, global (6-3, Q-63-3: Bottles' revenge is the sender; the erratum of 2026-12-19) | **not in main's catalogue**: the first integrated unit of 5b-2 or 5b-3 adds it (D-W5-70) | the drums, the toxic cloud and the flower |

### 0.5 The group's questions

Q-5b2-1 to Q-5b2-6 are in §11 of this plan; the units' own questions
continue the numbers in their plans. REPORT.md lists all.

## 1. Summary

Two small chasers on routes. The **minjo** (the evil Jinjo, ten colours)
fidgets at home, chases the player along its route when it sees them,
and within reach blows a spiky burst at them (particles, a sound, the
marker's attack kind for half a second); it then walks home. Its speed
depends on the level; it explains itself once with a dialog. The
**crystal baddie** idles on its route, notices the player, chases and
rams them, gives up after a while and shatters on its death message.

Both are driven by a player when `player_driven` is set: the stick moves
them, and the minjo bursts as it goes.

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. `m:` rows are the minjo's, `c:`
the crystal's. "Data" is data block 0 (`Minjo`, `CrystalBaddie`).

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chbadjinjo_entrypoint_0`, `chcrystalbaddie_entrypoint_0` | – | – | – | the descriptors (§6.1) |
| C2 | m `func_8080000C`; C3, C4 | the emitter | `bt_render`'s emitter set-up: sprite, velocity range, life, position, scale, spawn box, alpha, flags, fade | – | [D] the colour parameter is not read |
| C3 | m `func_8080010C`; C7 | – | new emitter (ten), C2, the spread around the yaw, emit ten | **Stop:** the spread's two conversions (the first through `i32` to `i16`), after C2 | – |
| C4 | m `func_808001B0`; C7 | – | new emitter (four), C2, the spread, emit four; one draw (one in ten): C15 with the puff sound | **Stop:** as C3. **Draw:** one | – |
| C5 | m `func_80800278`; C6 | `current_level` (4b) | – | – | eleven levels; any other level gives 0 (the minjo stands still) |
| C6 | m `func_80800358`; first update | data, speed, target speed, full speed | replay mode (`SessionWorld::in_replay_mode`): `mark_for_deletion`, nothing more; else `SteerResult::reset`, speed and target 0, home := position, colour := `next_int_in(0, 9)`, full speed := C5 | **Draw:** one (the colour) | – |
| C7 | m `func_808003EC`; C8 states 5 | attack cooldown, burst timer, `timer` | cooldown running: step it by `dt`, nothing more; else cooldown := its period; the player not within the facing angle of the yaw (`yaw_to_player`): nothing; within the burst reach (`noticeable_player_within`): C3 at the position raised by the burst offset, C15 (attack sound), `timer` and burst timer := the burst time, C12(RETURN); else C4 at the raised position and, one frame in eight, C15 (wander sound) | as C3, C4 | – |
| C8 | m `func_8080059C`; update | all | §6.2 | C3's, C4's; **Draw:** state IDLE one each frame, C6.2's give-up draws | all 64 states |
| C9 | m `func_80800C90`; message | §6.3 | §6.3 | – | every message of §6.3 and one other (reply 0) |
| C10 | m `func_80800DF0`; on remove | – | nothing | – | – |
| C11 | m `func_80800DF8`; C12 | colour | the dialog argument of the colour (`MinjoData::colour_dialog_arguments`) | – | colours 0 to 9 (C6's range); an index past the table panics (O5) |
| C12 | m `func_80800E28`; C7, C8, C9 | §6.4 | §6.4 | – | the states 5, 6, 7 and every other (animation only) |
| C13 | m `func_80800F7C`; C8 | `timer`, driven | `timer` > 0: false; driven: the stick's strength (`stick_strength_or_yaw`, options 0) above the wake threshold; else turn frame and the player within the sight distance and `may_chase` and `player_in_territory` | – | – |
| C14 | m `func_80801054`; C8 | – | `has_passed(time)` → C15 | – | – |
| C15 | m `func_80801090`; C4, C7, C9, C12, C14 | `loop_sound` | none: `new_one_shot` at the position, policy 3; then volume, pitch 1.0, the script at the position, play (`bt_audio`) | – | the handle is a `SourceId` |
| C16 | m `func_80801118`; C8 | `loop_sound` | set and no longer playing: release, `None` | – | – |
| C17 | c `func_8080000C`; first update | data, speed, target speed | `SteerResult::reset`, target speed and speed 0 | – | – |
| C18 | c `func_80800054`; update | all | §6.2 | **Draw:** the give-up chance (on a turn frame) | all 64 states |
| C19 | c `func_808002E0`; message | §6.3 | §6.3 | – | – |
| C20 | c `func_80800384`; on remove | – | nothing | – | – |
| C21 | c `func_8080038C`; draw | – | `ModelSettings::set_part_selector(3, 1)`, `set_standard_draw` | – | [D] the C returns no value from an `s32` function; the hook returns nothing |
| C22 | c `func_808003C4`; C18 | state, target speed, speed | `play_animation(state)`; CHASE: target := `next_float_in` (the chase speed range), speed 0 | **Draw:** one on CHASE | every state |
| C23 | c `func_80800424`; C18 | `timer` | `timer` > 0: false; else turn frame and the player within the sight distance and `may_chase` and `player_in_territory` | – | – |
| C24 | c `func_808004B4`; C18 | – | `play_footsteps(actor, None)` | – | – |
| C25 | c `func_808004D4`; C19 (`SHOT`) | `alert` | `kit::joy::rumble(1.0, the rumble time)`; `explode_at` the argument's position, option 4; `alert` cleared | – | [D] the position is read through the argument (D4; the words are the marker's) |
| C26 | c `func_8080052C`; C19 (`EXPLODED`) | the exploder | the exploder (`MessageReplies::pointer`'s `ReplyRef::Marker`, then `ActorArray::of_marker`: both inside `ActorWorld`, called directly, rule 19a); its radius, max bounces, sections 2 and 3, dust; particles at the exploder's centre (four, `ParticleScriptRef`); `play_one_shot` (shatter sound); `set_respawn_state(3)` else `mark_for_deletion` | – | – |

Exceptions: **O7, C3/C4:** the spread's conversions are evaluated in the
argument order of the emitter's call (the porter keeps it; a stop between
them). **O6:** none (no out-parameter is kept: `bt_core::math::angle::yaw_towards_point`
returns its yaw).

## 3. State

| Original | Class | Becomes |
|---|---|---|
| minjo data block 0 (0x28 bytes) | game state | `Minjo { steer, steer_block, home, attack_cooldown, burst_timer, colour }` |
| crystal data block 0 (0x10 bytes) | game state | `CrystalBaddie { steer, steer_block }` |
| the local block | game state | `Motion` with the O3 views of §0.2 |
| `D_80801288`, `D_80800664` (descriptors), the animation tables, the respawn tables `D_808011E0`, `D_80800610` | initialised data | the descriptor's data from the ROM |
| `D_808012D0`, `D_808012DC`, `D_808012E8`, `D_808012F8`, `D_80801308`, `D_80801324` (minjo sounds) | initialised data | `MinjoData::{attack_sound, wander_sound, death_sound, chase_sound, fidget_sound, fidget_unwatched_sound}` |
| `D_80801348` (curve), `D_80801370` (speed duration), `D_8080137C` (footstep times), `D_80801384` (dialog arguments), `D_8080124C` (ice chunks), the two burst offsets | initialised data | `MinjoData::{speed_curve, speed_duration, turn_steps, colour_dialog_arguments, ice_chunks: IceChunksRef, burst_offset, puff_offset}` |
| `D_808006AC`, `D_808006BC`, `D_808006CC` (crystal) | initialised data | `CrystalBaddieData::{notice_sound, shatter_sound, shatter_particle}` |

## 4. Types

Declarations: `workers/p5/g5b2/src/minjo.rs` (modules `minjo`,
`crystal_baddie`; compiled).

- **T1 `Minjo`** (0x28): `steer: SteerResult` (+0), `steer_block:
  SteerBlock` (+0xC), `home: Vec3` (+0x10), `attack_cooldown: f32`
  (+0x1C), `burst_timer: f32` (+0x20), `colour: u8` (+0x24; 0..9), pad.
  `Default` is the zeroed block.
- **T2 `CrystalBaddie`** (0x10): `steer`, `steer_block`.
- **T3 states.** `minjo::state::{IDLE 1, FIDGET 2, FIDGET_UNWATCHED 3,
  TURN 4, CHASE 5, RETURN 6, DEAD 7}`; `crystal_baddie::state::{IDLE 1,
  NOTICE 2, CHASE 3, GIVE_UP 4}`.
- **T4 the O3 views** (private): minjo `target_speed`, `full_speed`;
  crystal `target_speed` (§0.2).
- **T5 data** `MinjoData`, `CrystalBaddieData` (§3). **Constants:**
  minjo `{SIGHT_DISTANCE, BURST_REACH, FACING_ANGLE, TURN_SPEED,
  TURN_TRIGGER_ANGLE, HOME_REACH, STEER_OPTIONS, CHASE_STEPS, DRIVEN_STEPS,
  ATTACK_PERIOD, BURST_TIME, GIVE_UP_CHANCE, FIDGET_CHANCE, WAKE_STICK,
  REST_STICK, MARKER_KIND_ATTACK, MARKER_KIND_CALM, WALK_ANIMATION}`,
  crystal `{SIGHT_DISTANCE, STEER_OPTIONS, CHASE_STEPS, DRIVEN_STEPS,
  COOLDOWN, CHASE_SPEED_MIN/MAX}`.

## 5. Functions (ids F…)

`<W>` is `MinjoWorld` / `CrystalBaddieWorld` (K3). Hooks and helpers are
private. Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chbadjinjo_entrypoint_0` | `minjo::info<W>() -> ActorInfo<W>` (and `entry`) | ported | C1 |
| F2 | `func_8080000C_chbadjinjo` | `minjo::set_up_emitter(emitter: EmitterId, position: &Vec3)` | ported | C2 |
| F3 | `func_8080010C_chbadjinjo` | `minjo::emit_burst(position: &Vec3, yaw: f32)` | ported | C3 |
| F4 | `func_808001B0_chbadjinjo` | `minjo::emit_puff<W>(world, actor, position: &Vec3, yaw: f32)` | ported | C4 |
| F5 | `func_80800278_chbadjinjo` | `minjo::level_speed<W>(world: &W) -> f32` | ported | C5 |
| F6 | `func_80800358_chbadjinjo` | `minjo::first_update` | ported | C6 |
| F7 | `func_808003EC_chbadjinjo` | `minjo::attack_tick` | ported | C7 |
| F8 | `func_8080059C_chbadjinjo` | `minjo::update` | ported | C8 |
| F9 | `func_80800C90_chbadjinjo` | `minjo::on_message<W>(world, actor, message: Message, argument: i32) -> i32` | ported | C9 |
| F10 | `func_80800DF0_chbadjinjo` | `minjo::on_remove` | ported | C10 |
| F11 | `func_80800DF8_chbadjinjo` | `minjo::dialog_argument<W>(world: &W, actor) -> i16` | ported | C11 |
| F12 | `func_80800E28_chbadjinjo` | `minjo::enter_state<W>(world, actor, state: AnimationIndex)` | ported | C12 |
| F13 | `func_80800F7C_chbadjinjo` | `minjo::wants_to_chase<W>(world, actor) -> bool` | ported | C13 |
| F14 | `func_80801054_chbadjinjo` | `minjo::sound_at<W>(world, actor, sound: SoundScriptRef, time: f32)` | ported | C14 |
| F15 | `func_80801090_chbadjinjo` | `minjo::play_voice<W>(world, actor, sound: SoundScriptRef)` | ported | C15 |
| F16 | `func_80801118_chbadjinjo` | `minjo::release_voice` | ported | C16 |
| F17 | – | `minjo::steer_to_anchor` (the steer block of CHASE and RETURN, §6.2) | helper (cut) | C8 |
| F18 | `chcrystalbaddie_entrypoint_0` | `crystal_baddie::info` (and `entry`) | ported | C1 |
| F19 | `func_8080000C_chcrystalbaddie` | `crystal_baddie::first_update` | ported | C17 |
| F20 | `func_80800054_chcrystalbaddie` | `crystal_baddie::update` | ported | C18 |
| F21 | `func_808002E0_chcrystalbaddie` | `crystal_baddie::on_message` | ported | C19 |
| F22 | `func_80800384_chcrystalbaddie` | `crystal_baddie::on_remove` | ported | C20 |
| F23 | `func_8080038C_chcrystalbaddie` | `crystal_baddie::draw<W>(world, actor, list: &mut DisplayList)` | ported | C21 |
| F24 | `func_808003C4_chcrystalbaddie` | `crystal_baddie::enter_state` | ported | C22 |
| F25 | `func_80800424_chcrystalbaddie` | `crystal_baddie::wants_to_chase` | ported | C23 |
| F26 | `func_808004B4_chcrystalbaddie` | `crystal_baddie::footsteps` | ported | C24 |
| F27 | `func_808004D4_chcrystalbaddie` | `crystal_baddie::on_shot<W>(world, actor, argument: i32)` | ported | C25 |
| F28 | `func_8080052C_chcrystalbaddie` | `crystal_baddie::shatter` | ported | C26 |

27 originals: 27 ported, none merged, split, deferred or dropped; one
helper (F17) cut from F8. The hooks take the standard signatures (5-0
§3.4): `fn(&mut W, ActorIndex)` for update, first update and remove.

## 6. The cut

### 6.1 The descriptors

| Kind | update | alt. update | draw | remove | handlers | first update | message | data block 0 |
|---|---|---|---|---|---|---|---|---|
| minjo | F8 | std | `draw_with_message_setup` | F10 | std | F6 | F9 | `Minjo` |
| crystal | F20 | std | F23 | F22 | std | F19 | F21 | `CrystalBaddie` |

Both: the standard spawn; a respawn table (data).

### 6.2 The updates

**Minjo** (F8, 200 lines; cut by state into the `match` with F17).
Suspended: F16 only. The burst timer: running → step it, the marker's
kind := attack; else the calm kind. Step `timer`; the player's position
(a local), the target yaw from the position to it
(`bt_core::math::angle::yaw_towards_point`), the yaw difference; with an animation the speed scale from
the speed curve (`curve_lookup::evaluate`) at the animation's timer,
else 1.0. Then the states:

- IDLE: a draw below the fidget chance → `play_animation` FIDGET_UNWATCHED
  when the player faces away (`main_player_faces_away_from`), else FIDGET;
  F13 → F12(CHASE).
- FIDGET, FIDGET_UNWATCHED: F14 with their sound; at the end → F12(IDLE).
- TURN: `play_footsteps` (the turn steps); at the end → F12(IDLE); else
  the yaw by ±`TURN_SPEED`·dt against the difference's sign.
- CHASE: the anchor := the player's position. Driven: the stick
  (`stick_strength_or_yaw`, both options) into the target yaw, speed :=
  target speed, `turn_yaw`, `move_actor_scaled(DRIVEN_STEPS, strength ×
  scale)`, stick at rest → F12(IDLE); F7. Not driven: F17; F7; on a turn
  frame and a draw of the give-up chance, the player not within the
  chase distance or not in the territory → F12(RETURN).
- RETURN: F13 → F12(CHASE) (and the state goes on this frame); F17; on a
  turn frame and the give-up draw, home within `HOME_REACH` → F12(IDLE).
- DEAD: stopped → `reset_activity_radius(false)`; `set_respawn_state(2)`
  else `start_fade_out_and_delete`.

After the `match`: the walk animation → `play_footsteps(None)`; not
driven, state below TURN and the difference past the trigger angle →
`play_animation(TURN)`; state below 8 → `push_players_out_of_actor_sphere`;
F16.

**F17** (CHASE and RETURN, the same statements): on a turn frame the
target yaw := `yaw_towards(anchor)`, `steer` (the yaw, the target, the
steer distance, `STEER_OPTIONS`), the block copy; every frame
`turn_after_step(steer's obstacle, the block copy, …)`, speed approached
to the target at the acceleration × dt, `set_duration_by_speed(the speed
duration, speed)`, `move_actor_scaled(CHASE_STEPS, scale)`.

**Crystal** (F20). The player's position into the anchor; step `timer`.
IDLE: driven or F25 → F24(NOTICE). NOTICE: `play_one_shot_at` (the
notice sound, time 0); stopped → F24(CHASE). CHASE: driven: the stick,
speed := target, `turn_yaw`, `move_actor_scaled(DRIVEN_STEPS,
strength)`. Not driven: the steer block (as F17 without
`set_duration_by_speed`, the move `move_actor(CHASE_STEPS)`); the
give-up test as the minjo's (sight distance) → F24(GIVE_UP). Then F26.
GIVE_UP: stopped → F24(IDLE), `timer` := the cooldown.

### 6.3 The message hooks

| Message | Minjo (F9) | Crystal (F21) |
|---|---|---|
| `ACTIVATED` | `acquire_route`; `set_model` with the colour's model | `acquire_route` |
| `SHOT` | F15 (death sound), F12(DEAD) | F27 |
| `EXPLODED` | – (0) | F28 |
| `POSSESSED` (0x01; sender: Bottles' revenge, §0.4) | F12(CHASE) | – (0) |
| `RELEASED` (0x02; sender: Bottles' revenge, §0.4) | `refresh_territory_volume` → F12(RETURN); else `set_respawn_state(1)` else `start_fade_out_and_delete` | not refreshed → `set_respawn_state(1)` |
| `PRE_DRAW` | `standard_pre_draw`, part selector (3, 2) | – (0) |
| `ICE_CHUNKS` | `set_pointer(Some(ReplyRef::IceChunks(MinjoData::ice_chunks)))`; reply its count | – (0) |
| `FELL_OUT` | `set_respawn_state(3)`; refused → reply 0 | – (0) |

Every other message replies 0; the listed ones 1 unless said.

### 6.4 `enter_state` (F12)

`play_animation(state)`; CHASE: unless `progress::replace` of the
first-time flag reports it set before, `start_dialog` (the minjo's
dialog, options 3, at the position, F11's argument); F15 (chase sound);
target speed := full speed. RETURN: the anchor := home; target speed
halved. DEAD: the territory group's two top bits and `blocks_routes`,
`chases` cleared, `set_collidable(false)`, `reset_activity_radius(true)`.
Other states: the animation only.

## 7. Idioms

- The C's `(s16)(s32)` spread is `truncate_to_i32(…) as i16` (wraps by
  `as`); the second bound `truncate_to_i32`. Order kept (O7).
- The voice handle `loop_sound: Option<SourceId>`; the C's "handle 0"
  is `None`.
- The steer block's copy is `SteerBlock`, not `i32`.
- `progress::replace(flag, true)` returns the old value: the dialog runs
  when it was clear.

## 8. Names

| Original | Name |
|---|---|
| "bad jinjo" | **minjo** (the mapping's module) |
| data +0x10, +0x1C, +0x20, +0x24 | **home**, **attack cooldown**, **burst timer**, **colour** |
| local +0x2C, +0x30 | **target speed**, **full speed** (O3 views) |
| states | T3 (FIDGET_UNWATCHED: chosen when the player faces away) |
| marker +0x24's kind values | `MARKER_KIND_ATTACK`, `MARKER_KIND_CALM` |
| `Broad51CrystalFlags::alerted` (decomp) | `player_driven` (bit 29; the decomp's name is wrong) |
| `CrystS::flag` (decomp) | `alert` (bit 24; private view over `lifecycle_bit_24`) |

## 9. For the specification and the adapter

- **State:** data block 0, `Motion`, `timer`, `loop_sound`, the marker's
  kind field, lifecycle 29/24/31/30, presentation 2.
- **Cases:** every state, driven and not; the burst timer on and off;
  the cooldown on the bound; every level for C5 (with one unknown); the
  first-time flag set and clear; `RELEASED` with each of the three
  outcomes; `FELL_OUT` refused.
- **Draws:** C4, C6, C8 IDLE, the give-up draws, C22. The adapter's
  random stub orders them.
- **Stops (O9):** C3, C4 (a yaw that does not convert).
- **Stubs:** the route kit, the sense, the animation, the audio handle;
  `move_actor_scaled`'s result is unread.

## 10. Considered and rejected

- **A group-wide "route chaser" helper** for the steer block: the kinds
  differ in the yaw's source, options, speeds, move word, where the
  block copy lives and whether the duration follows the speed; a shared
  function would take seven parameters and hide the differences. The
  minjo's two sites become F17 (a cut of F8).
- **One table of level speeds for the minjo and the beehive** (the
  mapping's note): the beehive is 5a-3's; its table differs. Not shared.
- **`enum` for the states:** values of the state number.
- **`COUNT_QUERY` for 0x30** (the planner's provisional name): the
  number is 4a g3's `DIALOG_CHOICE`, a wave-4 sender's name (P1-03).
- **One global name for 0x0A and 0x97** (the planner's `Message`
  constants): module constants by P1-01 (0x0A has ten meanings; 0x97
  has no common sender shown).

## 11. Open questions

- **Q-5b2-1. Provisional message names** for 0x0A, 0x0E (the biggafoot
  and its pod), 0x30 (the caveman's count query), 0x8E (the nuts'
  launch), 0x97 (the drums' and the toxic cloud's offset reply). The
  sender is outside the group or unknown; planned with the names of
  §0.4.
  **Answered (2026-12-12, P1-03):** 0x0A is the module constant
  `biggafoot::messages::PROJECTILE_LANDED` (P), 0x0E the global
  `POD_NODE_REACHED` (P), 0x30 is 4a g3's `DIALOG_CHOICE` (against the
  planner: `COUNT_QUERY` to §10), 0x8E stays `LAUNCHED`, and 0x97 is the
  module constant `oil_drum::messages::OFFSET_QUERY` (P) until one sender
  is shown (§0.4).
- **Q-5b2-2. Conflicting names** for 0x3F/0x40 (4a g3 `STRUCK`/`SHOT`;
  5a-1 `TOUCHED`/`HIT`) and 0x1F (4a g1 `PRE_DRAW`; 4d L5 `POSE`).
  Planned with 4a's names (the owner of the dispatch).
  **Answered (2026-12-12, P1-03):** as planned: 4a g3's `TOUCHED`,
  `STRUCK`, `SHOT` and 4a g1's `PRE_DRAW` (wave-4 senders' names), 5a-1's
  rows rename.
- **Q-5b2-3. Lifecycle bit 19** (D1): three kinds use it for three
  purposes; it needs 5-0's neutral accessor like bit 20's `kind_latch`.
  **Answered (2026-12-12, P1-17):** stage F's neutral accessor
  `kind_latch_2()`/`set_kind_latch_2(bool)` in 4a's flag table (wave-4
  change, part A's work item); the caveman, the biggafoot and the toxic
  cloud wrap it in their private views (§0.2, §0.3 D1).
- **Q-5b2-4. Presentation bit 5** (with Q-5b1-5): the toxic cloud and the
  robot read it as "placed, not spawned"; 5b-1 named it
  `leash_from_placement`, 4a "overlay residency". Planned as 5b-1's
  view; the name follows the answer.
  **Answered (2026-12-12, P1-18):** decided in the 4a plan check with
  Q-5b1-5: stage F keeps the bit's value and names a neutral view; the
  robot walker and the toxic cloud wrap it in a private view `placed`.
- **Q-5b2-5. Message argument as the other marker** (D4; Q-g3-12 (a),
  Q-5b1-14): the crystal's C25 reads the position through it.
  **Settled (2026-12-12, P3-08):** covered by W4: Q-g3-12 (the marker
  argument's conversion pair in `messages.rs`) and Q-5b1-14 (a missing
  marker panics).
- **Q-5b2-6. The minjo's colour parameter** of C2 is unread (the
  emitter has no tint); the porter confirms with the assembly that the
  third argument is dropped.
  **Answered (2026-12-12, P2-10):** as planned [D]: the porter reads the
  assembly in `oracle_build/us`; an argument the callee does not declare
  is dropped, so F2 has no colour parameter.

## 12. Checks

- [x] All 27 functions read in full; each once in §5.
- [x] Stops C3, C4; draws C4, C6, C8, C18, C22; the rest "none".
- [x] O3, O5, O7, O9 cited; the descriptors' slots read from the C.
- [x] F8 (200 lines) cut by state with F17; no other function over 80
      lines.
- [x] Declarations compile (scratch crate).
- [ ] Not checked: the assembly at C2 (the unread parameter) and C21
      (no return value); the decomp's flag names (§8) against the bit
      layout beyond the struct definitions.
