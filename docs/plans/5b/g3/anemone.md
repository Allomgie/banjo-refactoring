# Plan: `actors::enemies::{anemone, octopus}` (from `ch/anemone.c`, `ch/octopus.c`; decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `WOKEN` → `Message::POSSESSED` (1); `LEFT_BEHIND` → `Message::RELEASED` (2); `OFFSET_QUERY` → `Message::ATTACH_POINT` (0x97) (the message constants only; a state-change reason `WOKEN` stays). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-3 (2026-12-22):** the callees, messages, flag accessors, bounds and module paths are aligned with main (the checkout of 2026-12-22); the record of every change (old → new), the items main lacks (M1–M6) and the questions PC-5b3-1 to PC-5b3-5 (answered provisionally by D-W5-62 to D-W5-64, 2026-12-22) is `claude-workspace/wave5/coord/plancheck/PC_5b-3.md`. The plan's own questions keep their history: where an Answered line names a (P) item that main now has under another name, main's name in the plan's tables wins. Bounds follow rule 19a as `anemone.md` §0.1 states it; the shared `lob` helper is `actors::enemies::gargoyle::lob`.

> **PROGRESS NOTE (group planner 5b-3; a resumed run starts here)**
>
> - **State (2026-11-21, done).** All eight unit plans are written with
>   compiled declarations; §0 (the group's shared part) is written; the
>   group report is the last section of this file.
> - **The cut into units** (188 functions, 7,088 lines by the mapping's sums):
>
> | Unit (plan) | Rust modules | From | Functions |
> |---|---|---|---:|
> | `anemone.md` (this plan) | `enemies::anemone`, `enemies::octopus` | `ch/anemone.c`, `ch/octopus.c` | 19 |
> | `electric_eel.md` | `enemies::electric_eel`, `enemies::pufferfish` | `ch/eel.c`, `ch/pufferfish.c` | 23 |
> | `piranha.md` | `enemies::piranha` | `ch/piranha.c` | 22 |
> | `chompa.md` | `enemies::chompa`, `enemies::quicksand_baddy` | `ch/lakemonster.c` (Chompa's part), `ch/quicksandbaddy.c` | 29 |
> | `eyeball_plant.md` | `enemies::eyeball_plant` | `ch/fantasy/eyeball.c` | 20 |
> | `gargoyle.md` | `enemies::gargoyle`, `enemies::stone_dart_gun` (with `::dart`) | `ch/lava/gargoyle.c`, `ch/stonedartgunhead.c` | 24 |
> | `lava_hand.md` | `enemies::lava_hand`, `enemies::wall_snake` | `ch/lava/hand.c`, `ch/wallsnakebaddy.c` | 18 |
> | `boxing_glove.md` | `enemies::boxing_glove`, `enemies::stomping_plains_foot`, `enemies::tnt_box` | `ch/boxingglove.c`, `ch/dino/foot.c`, `ch/tnt/box.c` | 33 |
>
> - **C read in full so far:** `anemone.c`, `octopus.c`, `boxingglove.c`,
>   `dino/foot.c`, `tnt/box.c`, `lava/hand.c`, `wallsnakebaddy.c`,
>   `eel.c`, `pufferfish.c`, `piranha.c`, `lava/gargoyle.c`,
>   `stonedartgunhead.c`, `lakemonster.c` (whole), `quicksandbaddy.c`,
>   `fantasy/eyeball.c`.
> - **Plans written (with compiled declarations):** `anemone.md` §0–§12
>   (`src/anemone.rs`, `src/group.rs`), `lava_hand.md` (`src/lava_hand.rs`),
>   `boxing_glove.md` (`src/traps.rs`), `electric_eel.md`
>   (`src/swimmers.rs`), `piranha.md` (`src/piranha.rs`), `gargoyle.md`
>   (`src/gargoyle.rs`), `chompa.md` (`src/chompa.rs`),
>   `eyeball_plant.md` (`src/eyeball_plant.rs`). Questions: Q-5b3-1 to -4
>   in §0.5, Q-5b3-5 to -12 in the unit plans.
> - **Next:** nothing in scope.
> - **Documents read in full:** the three briefs; `STAGE_F_RECORD.md`; 5-0's
>   `INTERFACE.md`; 4a's `INTERFACE.md` (with §15, §16); 5b-2's `minjo.md`
>   (§0 whole), `oil_drum.md` and `REPORT.md`; 5b-1's `walker.md` §0.
> - **Tools** (`workers/p5/g5b3/tools`, run as `wsl.exe -d ubuntu -- bash -l
>   workers/p5/g5b3/tools/run.sh <cmd>`, output in `tools/out.txt`): `tus.py -v`
>   (mapping entries), `rd2.py <tu…>` (C for reading into `tools/rd.txt`),
>   `callees.py` (`out/callees.txt`), `sigs.py`, `sigs2.py`, `sig.py
>   <name…>` (signature rows per callee), `ported.sh <alias…>` (the
>   snapshot's item), `defn.sh <file> <name…>` (a core definition),
>   `check.sh` (cargo check).
> - **Answers applied (2026-12-12):** the catalog's answers
>   (`wave5/QUESTIONS_W5.md`) for all twelve ids Q-5b3-1..12, in this plan
>   and the unit plans, and where they touch the group P1-02 (0x49),
>   P1-11's spawn guard, P1-24 (the collectibles' names) and P4-09
>   (messages 1 and 2); the scratch crate follows. **Open:** nothing of
>   the group's own; waiting on others: the owners' names for the (P)
>   demands (4a, 4b, 4c, 5a-5: P2-17, P2-24, P2-26), stage F's neutral
>   accessors (P1-17) and messages 1 and 2 (P4-09: 6-3).

## 0. For the whole group (read with every plan of 5b-3)

### 0.1 The pattern

The group is 5-0's family of the **stationary, aquatic and trap
enemies**: fifteen modules (K2), five of them with a child kind that
only their parent spawns (the lava hand's flame, the TNT box's stick,
the gargoyle's fireball, the dart gun's dart, the eyeball plant's
seed), and the piranha's three descriptors. Each module is one kind
after 5-0's K2, with private hooks named by the original's aliases.
There is **no library**, with one small exception (`lob`, below,
Q-5b3-4).

- **The local block** (+0x18, 0x20 bytes): a kind that never moves
  keeps an own struct (R-local: `AnemoneLocal`, `LavaHandLocal`,
  `DartGunLocal`, `ChompaLocal`, `QuicksandLocal`, `EyeballLocal`, …);
  a kind that moves, through the move steps or by itself, keeps
  `Motion` (R-motion: the eel, the pufferfish, the piranha's school, the
  fireball, the dart, the seed) with **private O3 views** over the slots
  it uses for its own values (listed in each plan's §3).
- **Data blocks** are typed `KindState` structs per kind (the piranha's
  school, the eel's body, Chompa's block 0 as `Option`, the quicksand's
  landing points, the plant's jiggy link `TrackedActor`).
- **States** are `AnimationIndex` constants (`state::…`); a `match` on
  the state number ends with `_ => {}` (all 64 values).
- **Driven** is lifecycle bit 29 (`kit::joy`): `button_frames` and the
  driver's stick (the controller in lifecycle 28..27) where a kind has a
  driven branch (the gargoyle, the dart gun, the lava hand, the wall
  snake, the eel, the pufferfish).
- **Descriptors** (§6.1 of each plan): 5-0's slots with the standard
  values of 5b-2's §0.1 (spawn `construct_from_argument`, alternative
  update `follow_path`, handlers `damageable_handlers`, draw
  `set_standard_draw` or `draw_with_message_setup`).
- **Spawns** of children and projectiles are not checked by the C, which
  writes through the result: the port panics on `None` with a unique
  message per site ("<kind>: <child> spawn failed"), a guard never hit
  (P1-11's answer to Q-5b2-12: the spawn returns null only for a kind
  without a getter or a constructor that returns null, and the standard
  constructor never does; `P1-11_CHECKS.md` §1). Each unit adds one
  DEVIATIONS row for its spawn sites; the porter confirms that the
  child's descriptor names the standard constructor. **Contact
  messages'** argument is the other marker (`argument_marker`, D4 of
  5b-2).
- **Messages** are `Message` constants with the senders' names (P2-18,
  §0.4); a number with more than one meaning is a module constant of the
  defining module (P1-01); "reply 1" is handled, the `default` arm
  replies 0.
- **Bounds** (rule 19a, 5-0 §3.5's Amendment (2026-12-20); plan check
  5b-3): every module declares a narrow `<Kind>Services: ActorWorld`
  (`+ ContentWorld` where it reads its data) and the bundle
  `<Kind>World` with a blanket impl, in its own module. A callee whose
  port item's bound fits inside `ActorWorld` is called directly; any
  other callee is a services method with the port item's exact name and
  signature (an existing trait's name wins, e.g. `LightServices`,
  `DeflectWorld`). There is no group base trait: its only home would be
  `actors::enemies` itself, which the placement rule forbids (the
  former `StationaryWorld` and `workers/p5/g5b3/src/group.rs` go).
- **Data** (K6): `<Kind>Data` in `Content::enemies` (the group's part:
  `Enemies` in the crate's `lib.rs`); code literals are named constants.
- **`lob`** (Q-5b3-4): the lobbed shot that the gargoyle's fireball and
  the eyeball plant's seed share, `actors::enemies::gargoyle::lob` (below
  its first user by the standing placement rule; P2-03's
  `actors::enemies::lob` is not a mapped module: PC-5b3-1, D-W5-64):
  `launch(world, projectile, target, &LobArc)` (flight time from the
  distance, 4c's `predicted_anchor_position`, the distance again, the
  arc's height by `remap_clamped`, the velocity from the angles) and
  `step(&mut Motion, flight_time, gravity, dt) -> Vec3` (on the arc
  while within the flight time, then falling). The projectile's
  `Motion` views: `anchor` the arc's start, `speed` the time flown,
  `velocity`, `vertical` the arc's height; its timer is the flight time.
  `LobArc { speed, near, far, low, high }` per shooter.
  **As ported (2026-12-23, D-W5-102):** `step(&mut Motion, position:
  &Vec3, flight_time, gravity, dt) -> Vec3`: after the flight time the
  original moves the actor's own position, not the anchor. The services
  trait is `lob::LobServices` (`main_player`,
  `predicted_anchor_position`), in place of `AimWorld`.

### 0.2 Flag views and fields this group names or needs (R-bit, L1)

| Where | Bits | View | Owner | Readers / writers in the group |
|---|---|---|---|---|
| lifecycle +0x64 | 29; 28..27 | `LifecycleFlags::player_driven`; `LifecycleFlags::controller` (the driver's) | on main | the driven kinds (§0.1); the dart gun reads the controller |
| | 25 | `LifecycleFlags::lifecycle_bit_25`, `set_lifecycle_bit_25` (D-W5-9 form; not on main yet: 5b-1's flyer unit adds it, `PC_5b-1.md` M5) | 5b-1 U3 | the eel sets it |
| | 24 | `LifecycleFlags::lifecycle_bit_24`, `set_lifecycle_bit_24` (each kind's private view `alert`, as 5b-1's walker) | on main (PS-1) | the gargoyle, the dart gun, the lava hand (first updates) |
| | 20 | `LifecycleFlags::kind_latch` (D-W5-8; private views) | on main | the glove `has_risen`, the foot `intro_running`, the snake `burst_pending`, the eel `swimming`, the piranha `passive`, the quicksand `target_known`, the plant `holds_jiggy` |
| | 19 | `LifecycleFlags::kind_latch_2` (D-W5-8; private views) | on main | the snake `smoking`, the eel `bright`, Chompa `left_step`, the quicksand `spat_to_point`, the plant `camera_held` |
| | 16 | `LifecycleFlags::visible` | on main | the lava hand, the piranha, Chompa, the quicksand |
| presentation +0x78 | 2 | `PresentationFlags::presentation_bit_2` (each kind's private view `suspended`, as 5b-1's walker) | on main (PS-1) | the gargoyle, the eyeball plant (and others, per plan) |
| | 15..14 | `PresentationFlags::shadow_mode` | on main | the lava hand |
| | 23..20 | `PresentationFlags::kind_index`, `set_kind_index` (D-W5-9) | on main | the quicksand's relocation tries |
| behaviour +0x74 | 15..7 | the **variant** (`BehaviourFlags::placement_value`, 5-0 N22) | on main | the eyeball plant (holder 50, successor order) |
| | 30 | `BehaviourFlags::talk_latched`, `set_talk_latched` (D-W5-8; private views) | on main | Chompa `talking`, the quicksand `relocating` |
| | 5 | `BehaviourFlags::marker_fixed` | on main | the plant clears the jiggy's |
| activity +0x7C | 31..16 | `ActivityFlags::radius` | on main | the lava hand and its flame |
| | 12 | `ActivityFlags::drawn_this_frame` | on main | the snake, the flame, Chompa, the plant |
| components +0x94 | 16 | `ComponentFlags::set_has_draw_offset` (main's setter of bit 16; the same bit is `shadow_at_spawn`; the draw is its one reader; D-W5-64) | on main | the TNT box sets it |
| ids +0x6C | 8..0 | `ActorIds::kind_value`, `set_kind_value` (nine bits, **wraps**) | on main | the anemone's and octopus's last hit part |
| actor +0x14 | – | `collision_filter` | 4a g2 | the fireball keeps its light there: an O3 view over `collision_filter` on the fireball only (P2-08 (a); Q-5b3-3) |
| actor +0x3C | – | the partner (Q-5-5) | 5-0 | the lava hand and its flames |
| actor +0x58, +0x5F, +0x9B | – | `timer` (T25), `loop_sound`, the alpha | 5-0, 4a g1 | every kind; the plant's alpha |
| marker +0x18 | 4..1 (of the halfword) | `Marker::contact_kind` (D-W5-9; private view `struck_part`, 4b g2 N8) | on main | the dart gun |
| marker +0x24 | 31..22 | `MarkerPacked::kind` (0 a player) | on main | the dart |
| marker +0x28 | 13 | `MarkerPacked::marker_bit_13`, `set_marker_bit_13` (private view `aiming`) | on main | the dart gun `aiming` |

### 0.3 Demand of the group (R-up)

| Item | Original | Owner | Planned as | Units |
|---|---|---|---|---|
| G1 | the kinds' custom-hit tables by reference | 4a g3 (T7 registry) | `CustomHitsRef` values for the anemone and the octopus, one per kind, in `bt_game_content::handlers`: `ANEMONE` = `CustomHitsRef` 2, `OCTOPUS` = `CustomHitsRef` 3 (D-W5-62; main has only `MODEL` = 1) (P2-24); the kinds' `custom_hits()` give the tables (Q-5b3-2) | anemone |
| G2 | components bit 16's setter | 4a's flag table (P1-17; wave-4 change) | on main: `ComponentFlags::set_has_draw_offset` (Q-5b3-7's (P) `set_component_option_16` goes; D-W5-64) | boxing_glove (TNT box) |
| G3 | lifecycle bit 25's setter | 4a's flag table (P1-17; wave-4 change) | `LifecycleFlags::set_lifecycle_bit_25` (D-W5-9 form), added by 5b-1's flyer unit (`PC_5b-1.md` M5); Q-5b3-8's (P) `set_lifecycle_option_25` goes | electric_eel |
| G4 | `_gccubesearch_entrypoint_13`, `_gspropctrl_entrypoint_12` | 4d L7, 4a g2 | on main: `world::spatial::prop_search::nearest_prop_position_by_id_flat(world, id, reference) -> Option<Vec3>` (P2-31's `nearest_prop_position_xz`) and `NodeParameter::high()`, `low()` (Q-5b3-10) | gargoyle (dart gun) |
| G5 | `func_800B2768`, `func_800AE080` | `bt_assets` / `bt_render` model owners (4a g1) | `func_800B2768` on main: `ModelWorld::model_section(model, Section::AtOffset40)` (P2-24's `morph_of`); `func_800AE080` has no port item on main: a services method `bone_list(id) -> BoneListRef` as `ChunkIceEnv` names it (rule 19a; D-W5-64) (Q-5b3-11) | chompa |
| G6 | `func_800D10D4`, `func_800F6720` | 5a-5, 4c | on main: `CollectiblesWorld::spawn_collectible_now(item: CollectibleRef, position, mode, parent) -> Option<MarkerId>`; `func_800F6720` is `player::api::state::in_first_person_family(world, player)` (P2-17's `player_watchable`) (Q-5b3-12) | eyeball_plant |
| G7 | `func_800E3AA4` (ported: `bt_render::camera::current::yaw_relative_to`) | 4b-3 (camera) | `yaw_relative_to(view, angle) -> i32` as a services method of the dart gun with the port item's name and signature (rule 19a; the plan's `CameraYawWorld::camera_relative_yaw`) | gargoyle (dart gun) |
| G8 | marker +0x28 bit 13 | 5-0 | on main: `MarkerPacked::marker_bit_13` (Q-5a2-8) | gargoyle (dart gun) |
| D1 | lifecycle bit 19 | 4a's flag table (P1-17) | on main: `LifecycleFlags::kind_latch_2` (D-W5-8) | five kinds (§0.2) |

The units' other services are existing items of their owners, reached
through stand-in traits in the declarations (no new demand): 4d L9's
`keep_out_of_sphere`/`_cylinder` (`DeflectWorld`), 4a's light list
(main's `subsystems::effects::lights::LightServices`, the existing trait of its calls), 4a g1's `expression`, 4b's move steps
(`PhysicsWorld`), `ProgressWorld`, `MusicWorld`, 4a g2's deferred calls
(`DeferredWorld`), 4c's main-player API (`api_main_player.md`'s names),
4d's warp, pod camera, director and intro text, `kit::talk`, `kit::link`
(`TrackedActor`), `kit::find`.

### 0.4 Messages the group reads (P2-18: the senders' names; P1-01, P1-03)

| Id | Name | Owner | Readers |
|---|---|---|---|
| 0x01, 0x02 | `Message::POSSESSED`, `Message::RELEASED` (Q-63-1) | on main | the gargoyle, the lava hand, the pufferfish; sender: Bottles' revenge (`ch/evilspirit.c`, wave 6, 6-3); names settled with 6-3 (P4-09) |
| 0x0B | `SHOT_END` | 5a-1 | (named in the shared table; see the plans) |
| 0x0F | `SKELETON_EXPLODED` | 4d L5 | the gargoyle, the plant, the seed |
| 0x1C | `Message::VISIBILITY_QUERY` (global; P1-03 accepts it; **missing** in the catalogue: the octopus's unit adds it in numeric order, D-W5-35; `PC_5b-3.md` M2) | this group | the octopus (Q-5b3-1) |
| 0x1F | `PRE_DRAW` (Q-5b2-2) | 4a g1 | the octopus, Chompa, the plant, the seed |
| 0x29, 0x2A | `RESOURCES_ACQUIRED`, `RESOURCES_RELEASED` | 4a | the octopus |
| 0x2E | `DIALOG_ENDED` | 4a g3 | Chompa, the plant |
| 0x32 | `PLAYER_NOTICE` | 4a g3 | Chompa (the drone walk's arrival) |
| 0x38 | `ICE_CHUNKS` | on main | the plant (replies 7) |
| 0x3D | `AFTER_LOOP` | 4a g2 | every shooter and spawner |
| 0x3E, 0x3F, 0x40 | `TOUCHED`, `STRUCK`, `SHOT` | 4a g3 (Q-5b2-2) | most kinds |
| 0x49 | `MAP_LOADED` (P1-02: 4a g2 N47's name, sent after the automatic spawns with the cutscene id as argument; not `CUTSCENE_STEP`) | 4a g2 (W4) | Chompa |
| 0x8F, 0x95 | `RESPAWN_STATE`, `ACTIVATED` | existing | – |
| 0x97 | `Message::ATTACH_POINT` (global, Q-63-3; **missing** in the catalogue: the first porter who needs it adds it, `PC_5b-3.md` M1) | its first user | the gargoyle, the lava hand, the wall snake, the eel |
| 0x9C | `Message::POSE` (main's catalogue name for P1-03's `POSE_BONES`) | on main | the anemone (Q-5b3-1) |

### 0.5 The group's questions

- **Q-5b3-1 (against 5-0's message table, P2-18). Two message ids have
  no sender's name:** 0x1C (the octopus answers 2 while idle, else 1)
  and 0x9C (the anemone poses its head bones before a draw). The
  senders are outside the group's TUs. Recommendation: the senders'
  owners name them; planned as `VISIBILITY_QUERY` and `POSE_BONES`
  (provisional).
  **Answered (2026-12-12, P1-03):** both accepted as global names in
  stage F's `Message` (one meaning each), no longer provisional; the
  senders' owners may adopt them (P2-18).
- **Q-5b3-2 (demand against 4a g3's `kit::custom_hits`, T7). The
  anemone and the octopus register their own hit tests:** `ACTIVATED`
  stores the address of a table of the overlay in the marker (+0x0C).
  Recommendation: 4a g3's registry gets one `CustomHitsRef` per kind
  that has a table (here `ANEMONE`, `OCTOPUS`), answered by the kinds'
  `custom_hits()`; planned so.
  **Answered (2026-12-12, P2-24):** as planned: `CustomHitsRef` per kind
  goes into 4a g3's block as (P) (wave-4 change, part A's work item); 4a's
  names win where its plan has them.
- **Q-5b3-3 (against 4a g2's `collision_filter`, +0x14). The fireball
  keeps its point light's id in the collision filter word.** Every
  other reader passes the word as a cast's filter; the fireball's own
  ray uses a literal filter, so no cast of the group reads the light as
  a filter, but the word is what the oracle compares. Options: (a) an O3
  view over `collision_filter` on the fireball only (the C's storage);
  (b) a field of the fireball's own (the word would differ).
  Recommendation (a), planned so.
  **Answered (2026-12-12, P2-08):** (a) as planned: an O3 view over the
  owner's `collision_filter` on the fireball only; 4a keeps its name.
- **Q-5b3-4 (against 5-0's R-lib). The `lob` helper (§0.1)** is a small
  shared module of two functions without state, used by two kinds in
  two units (the gargoyle's fireball, the eyeball plant's seed): the
  same calls in the same order, only the constants differ. 5-0 plans
  the libraries. Options: (a) `actors::enemies::lob` as planned; (b) a
  copy in each module. Recommendation (a).
  **Answered (2026-12-12, P2-03):** (a) `actors::enemies::lob` as
  planned (R-lib: a shared order of calls, two stateless functions, two
  kinds).
- **PC-5b3-1 (plan check 5b-3). Where `lob` lives:** P2-03's
  `actors::enemies::lob` is not a mapped module and fails
  `check_mapping tree`; the standing placement rule (author, 2026-12-19)
  puts shared code below a mapped kind. Applied as
  `actors::enemies::gargoyle::lob`, created by the gargoyle unit.
  **Answered (provisional, D-W5-64, 2026-12-22):** as applied:
  `actors::enemies::gargoyle::lob` (`gargoyle/lob.rs`), created by the
  gargoyle unit; the eyeball plant imports it.

The units' own questions continue the numbers: Q-5b3-5 (anemone), -6
(lava_hand), -7 (boxing_glove), -8 (electric_eel), -9 (piranha), -10
(gargoyle), -11 (chompa), -12 (eyeball_plant).

## 1. Summary

Two underwater kinds that stay where they are placed and answer hits
with their own hit test (`kit::custom_hits`).

- An **anemone** (actor 0x35F) turns its head towards a noticeable player
  within range, else sways its head at random. It keeps players, the
  camera, eggs and projectiles out of a cylinder and a sphere around it
  (4d L9's `keep_out_of_*`). Struck on its head part it closes (no
  longer collidable), stays closed six seconds (a further strike restarts
  the six) and opens again.
- An **octopus** (actor 0x35E) shot on its body part, or pinged by the
  sub's sonar (querier mode 5), fades its tint into the water colour,
  stays hidden eight seconds (a further shot restarts the eight) and
  fades back. Its face is an `expression` (4a group 1) in data block 1.

Two K2 modules, one per kind; the TUs share nothing but the pattern of
the hit test, which differs in each step (§10).

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. `a:` rows are the anemone's,
`o:` the octopus's.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chanemone_entrypoint_0`, `choctopus_entrypoint_0` | – | – | – | the descriptors (§6.1) |
| C2 | a `func_8080000C`; update | state, timer, collidable | C5; the keep-out mask (§6.2); `keep_out_of_cylinder` and `keep_out_of_sphere` (not CLOSED), else the small sphere; `update_loop_sound_in_range(…, OPEN, Some(range))`; the states (§6.2) | C5's | all 64 states |
| C3 | a `func_80800260`; first update | scale, `target_yaw`, `target_pitch`, local | `set_scale(half)`; the head angles and targets 0; sway timer := `next_float_in`; section := `section_of`; `probe_section_floor(section, false)` (result unread) | **Draw:** one | – |
| C4 | a `func_808002E8`; message | – | §6.3 | – | default reply 0 |
| C5 | a `func_808003A8`; C2 | `target_yaw`, `target_pitch`, local head angles, sway timer | §6.2 (the head) | **Draw:** three when the sway timer runs out | the aim point adds the scale to the height (**quirk, kept**: the C adds, it does not multiply) |
| C6 | a `func_808005A0`; C4 (`STRUCK`) | state, timer | the last hit part is the head (part 1): OPEN or OPENING → `play_one_shot` (struck), `play_animation(CLOSING)`, `kit::util::reset_activity_radius(true)`, `set_collidable(false)`; CLOSED → timer := the closed time | – | the argument is unread (not ported) |
| C7 | a `func_80800648`; the collision's custom hit test | ids 8..0 (the last hit part) | §6.4 | – | **a `HitTestHook<W>`** (4a g3 T8) |
| C8 | a `chanemone_entrypoint_1`; the custom-hits lookup | – | – | – | the kind's `CustomHits<W>` (only the hit test set) |
| C9 | o `func_8080000C`; first update | scale, local | `set_scale(scale × 0.8)`; section := `section_of` | – | – |
| C10 | o `func_80800054`; update | state, timer, duration | expression in block 1 → `expression` update (marker, 0); `follow_section(section, options 2)`; `update_loop_sound_in_range(…, IDLE, Some(range))`; the states (§6.2) | – | all 64 states |
| C11 | o `func_80800210`; on remove | – | C18 | – | **merged into C18** (the hook passes its register argument through: [D]) |
| C12 | o `func_80800230`; C13 (`PRE_DRAW`) | state, timer, placement value | `standard_pre_draw`; the fade (§6.2); `lerp_int_rgb(variant colour, water colour, fade / 255)`; `set_env_colour(rgb, 255)` | – | **the fade's conversion to an integer** (truncation of the remap); variants 50..53 (others index outside the table: **panic**, O9) |
| C13 | o `func_80800348`; message | – | §6.3 | – | default reply 0 |
| C14 | o `func_80800428`; C13 (`SHOT`) | state, timer, ids 8..0 | §6.3 | – | the argument is unread (not ported) |
| C15 | o `func_80800540`; the collision's custom hit test | ids 8..0 | §6.4 | – | **a `HitTestHook<W>`**; the mapping marks it `asm_review` (the porter checks the C against the assembly) |
| C16 | o `choctopus_entrypoint_1`; the custom-hits lookup | – | – | – | as C8 |
| C17 | o `func_80800790`; C13 (`RESOURCES_ACQUIRED`) | data block 1 | no expression yet → `expression` create (block 1, the face model), then its two settings | – | – |
| C18 | o `func_808007E4`; C11, C13 (`RESOURCES_RELEASED`) | data block 1 | an expression → `expression` release (block 1) | – | – |

Exceptions: none of O6, O7, O9 except C12's table index (O9: the variant
outside 50..53 panics; the original reads beyond the table).

## 3. State

| Original | Class | Becomes |
|---|---|---|
| anemone local words 4..7 (+0x28..+0x34) | game state | `AnemoneLocal { head_yaw, head_pitch, section, sway_timer }` (R-local) |
| anemone `target_yaw`, `target_pitch` (actor +0x54, +0x50) | game state | the head's target angles (O3 views `head_target_yaw`, `head_target_pitch`) |
| octopus local word 6 (+0x30) | game state | `OctopusLocal { section }` (R-local) |
| octopus data block 1 | game state | 4a group 1's expression state |
| ids 8..0 (both) | game state | the last hit part (a private view over 5-0's nine-bit accessor; **wraps**: the hit test stores its `i32` result in nine bits) |
| `D_808008D8_chanemone`, `D_808008F4_choctopus` | initialised data | the descriptors |
| the anemone's four sounds, its custom-hits table | initialised data | `AnemoneData::{loop_sound, closing_sound, opening_sound, struck_sound}`; the table is code (C8) |
| the octopus's loop sound, two one-shots, colours, the duration end (`D_808008D4`) | initialised data | `OctopusData::{loop_sound, reappear_sound, ping_sound, variant_colours: [IntRgb; 4], water_colour, slow_duration}` |

## 4. Types

Declarations: `workers/p5/g5b3/src/anemone.rs` (compiled).

- **T1 `AnemoneLocal`** (local block, R-local): `head_yaw: f32`,
  `head_pitch: f32`, `section: i32`, `sway_timer: f32`; words 0..3 are
  unused (the struct names only what the kind uses; the adapter maps
  the four words). `Default` zero (R-zero).
- **T2 `OctopusLocal`**: `section: i32`.
- **T3 states.** `anemone::state::{OPEN 1, CLOSING 2, CLOSED 3,
  OPENING 4}`; `octopus::state::{IDLE 1, FADING_OUT 2, HIDDEN 3,
  FADING_IN 4}`.
- **T4 constants:** `ANEMONE_ID`, `OCTOPUS_ID`; `HEAD_PART` (1, the
  part the hit tests store); the head's limits (±60 yaw, ±50 pitch),
  turn factors, sight range (1500, compared squared), sway period range;
  the keep-out sizes (cylinder, sphere, small sphere, by the scale); the
  closed time (6), the hidden time (8), the fade times (1.25, 3.75);
  `BONE_POSE_BONE` (the overridden bone, 0x64).
- The hit-test filters stay `u32` words of 4b's `sphere_hits_model`
  (4b's type); the direction bits are named constants of each module
  (`FILTER_FRONT`, `FILTER_SIDE`, …; p, from the code's use).

## 5. Functions (ids F…)

`<W>` is `AnemoneWorld`, `OctopusWorld` (K3). Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chanemone_entrypoint_0` | `anemone::info` (and `entry`) | ported | C1 |
| F2 | `func_8080000C_chanemone` | `anemone::update` | ported | C2 |
| F3 | `func_80800260_chanemone` | `anemone::first_update` | ported | C3 |
| F4 | `func_808002E8_chanemone` | `anemone::on_message` | ported | C4 |
| F5 | `func_808003A8_chanemone` | `anemone::aim_head` | ported | C5 |
| F6 | `func_808005A0_chanemone` | `anemone::struck` | ported | C6 |
| F7 | `func_80800648_chanemone` | `anemone::hit_test<W>(world, marker: MarkerId, centre: &Vec3, radius: f32, hit_point: &mut Vec3, filter: u32) -> i32` | ported | C7 |
| F8 | `chanemone_entrypoint_1` | `anemone::custom_hits<W>() -> CustomHits<W>` | ported | C8 |
| F9 | `choctopus_entrypoint_0` | `octopus::info` (and `entry`) | ported | C1 |
| F10 | `func_8080000C_choctopus` | `octopus::first_update` | ported | C9 |
| F11 | `func_80800054_choctopus` | `octopus::update` | ported | C10 |
| F12 | `func_80800210_choctopus` | – (the descriptor's on-remove slot is F18) | merged into F18 | C11 |
| F13 | `func_80800230_choctopus` | `octopus::tint_for_draw` | ported | C12 |
| F14 | `func_80800348_choctopus` | `octopus::on_message` | ported | C13 |
| F15 | `func_80800428_choctopus` | `octopus::shot` | ported | C14 |
| F16 | `func_80800540_choctopus` | `octopus::hit_test` (as F7) | ported (C checked against the assembly) | C15 |
| F17 | `choctopus_entrypoint_1` | `octopus::custom_hits<W>() -> CustomHits<W>` | ported | C16 |
| F18 | `func_808007E4_choctopus` | `octopus::release_expression` (also the on-remove hook) | ported | C18 |
| F19 | `func_80800790_choctopus` | `octopus::acquire_expression` | ported | C17 |
| F20 | – | `octopus::fade<W>(world, actor) -> i32` (the fade 0..255 by state, used by F13) | helper (cut) | C12 |

19 originals: 18 ported, 1 merged (F12 into F18); one helper cut.

## 6. The cut

### 6.1 The descriptors

| Kind | update | alt. | draw | remove | handlers | first update | message | data |
|---|---|---|---|---|---|---|---|---|
| anemone (0x35F) | F2 | std | `set_standard_draw` | – | std | F3 | F4 | – (local only) |
| octopus (0x35E) | F11 | std | `draw_with_message_setup` | F18 | std | F10 | F14 | block 1: the expression |

### 6.2 The updates

**Anemone** (F2). F5 first. The keep-out mask: `CAMERA`; a present
player: not OPEN → the full mask (players, camera, eggs, projectiles);
the main player in a breathing transformation (`has_transformation_in`)
→ also `PLAYERS`. Not CLOSED: `keep_out_of_cylinder` then
`keep_out_of_sphere`; CLOSED: the small sphere. The loop sound while
OPEN. The states:

- OPEN: nothing.
- CLOSING: `play_one_shot_at(closing, 0.2)`; stopped → CLOSED, timer :=
  the closed time.
- CLOSED: `step_timer(timer)` ran out → OPENING.
- OPENING: `play_one_shot_at(opening, 0.6)`; stopped → OPEN,
  `kit::util::reset_activity_radius(false)`, `set_collidable(true)`.

**The head** (F5). A present player: the aim point (position raised by
scale + 200, pushed forward by the scale × 300 along the yaw); the
player within the sight range of it → the target yaw (the yaw to the
player less the actor's) and the target pitch (the negated pitch,
`pitch_and_yaw_between_points`); out of range, when the sway timer runs
out: random targets within the limits and a new period. No player: both
targets 0. Then each target normalised (`normalize_degrees_signed`),
clamped to its limit, and the head angle turned towards it
(`turn_towards_damped`, the frame's time scaling the two speeds).

**Octopus** (F11). The expression's update, `follow_section`, the loop
sound while IDLE. The states:

- IDLE: nothing.
- FADING_OUT: `set_duration` by the timer (`remap_clamped` from the
  long duration to `slow_duration`); the timer ran out → HIDDEN, timer
  := the hidden time.
- HIDDEN: ran out → `play_one_shot` (reappear), FADING_IN, duration
  the long one, timer := the fade-in time.
- FADING_IN: `set_duration` by the timer (back to the long one); ran
  out → IDLE, expression face 0, `kit::util::reset_activity_radius(false)`.

**The fade** (F20, for F13): FADING_OUT from 255 to 0 as the timer
runs down, HIDDEN 255, FADING_IN from 0 to 255, else 0; the remap
truncated to an integer.

### 6.3 The message hooks

| Message | Anemone (F4) | Octopus (F14) |
|---|---|---|
| `STRUCK` (0x3F) | F6 | – (0) |
| `SHOT` (0x40) | – (0) | F15 |
| `PRE_DRAW` (0x1F) | – (0) | F13 |
| `RESOURCES_ACQUIRED`, `_RELEASED` (0x29, 0x2A) | – (0) | F19, F18 |
| `VISIBILITY_QUERY` (0x1C) | – (0) | reply 2 when IDLE, else 1 |
| `ACTIVATED` (0x95) | `use_custom_hits(the anemone's ref)` | `use_custom_hits(the octopus's ref)` |
| `Message::POSE` (0x9C) | `bone_overrides_of(marker, 1)`; some → `add_bone_override(the bone, weight 1, rotation (head pitch, head yaw, 0))` | – (0) |

Every handled message replies 1 except the query.

**F15 (shot).** The last hit part is the body part, or the querier is in
mode 5 (`CollisionQuerier::PING`, p; `PC_5b-3.md` M6): IDLE → `play_animation(FADING_OUT)`,
`kit::util::reset_activity_radius(true)`, timer := the fade-out time, expression
face 2, `play_one_shot` (reappear), and when not pinged also
`play_one_shot` (ping sound); HIDDEN → timer := the hidden time.

### 6.4 The hit tests

Both: the actor of the marker; by the querier's mode (4b
`CollisionQuerier`):

- **mode 2** (`CollisionQuerier::MODE_2`, P2-26's `QUERIER_MODE_2` as an associated constant beside main's `CollisionQuerier::PLAYER`; `PC_5b-3.md` M6): a point-in-sphere test, not stored. Anemone: the marker's
  centre offset (`short_to_float`) plus the position, radius the model
  metric (+0x68) × 0.8 × scale + the radius. Octopus: `sphere_centre`'s
  centre, radius its value × 0.8 + the radius.
- **mode 5** (octopus): the same sphere test, stored as below.
  Anemone: `sphere_hits_model` with the filter 30.
- **otherwise** `hit_volumes_of` (none → 0) and `sphere_hits_model`
  with a filter from the direction of the point. Anemone: the
  normalised difference of the yaw to the point and the actor's yaw by
  quadrant (four filter words). Octopus: front, side, left and right
  bits by ±35 and 90 degrees, and the far bits when the point is beyond
  800 × scale (squared, on the ground plane).

A nonzero result is stored as the last hit part (ids 8..0, wraps). The
octopus first returns 0 when `misses_bounding_sphere(point, radius)`.

## 7. Idioms

- The head angles live in the local block, their targets in the actor's
  `target_yaw`/`target_pitch` (private O3 views); the C reads the same
  words as floats and as an `int` register (`POSE`): one typed
  field each.
- The hit-test hooks are `HitTestHook<W>` items in the kinds' own
  `CustomHits<W>`; `ACTIVATED` registers them by `CustomHitsRef`
  (`ANEMONE` 2, `OCTOPUS` 3: D-W5-62; §0.3 G1).
- The octopus's `play_animation` call passes a third argument the callee
  ignores (dropped).

## 8. Names

| Original | Name |
|---|---|
| actor 0x35F, 0x35E | **anemone**, **octopus** |
| ids 8..0 as the hit test writes them | **last hit part** |
| the octopus's colour lerp target | **water colour** |
| querier mode 5 | `CollisionQuerier::PING` (`PC_5b-3.md` M6; p: 4b lists mode 5 among the actor askers; the octopus's comment and sound tie it to the sub's sonar) |

## 9. For the specification and the adapter

- **State:** the local words 4..7 (anemone), 6 (octopus); `target_yaw`,
  `target_pitch`; ids 8..0; block 1 (the expression); scale; collidable
  bit.
- **Cases:** every state of both; strikes and shots in each state; a hit
  test in modes 2, 5 and others, at each quadrant and beyond the far
  distance; a result above 511 (the wrap); the octopus variant 50..53.
- **Draws:** C3, C5.
- **Assembly:** F16 (asm review), F12's register pass-through.

## 10. Considered and rejected

- **One shared hit test for both kinds:** every branch differs (the
  sphere's source, the filter rule, the mode-5 handling, the
  bounding-sphere early-out); a shared function would take five
  switches.
- **A shared "camouflage" state machine:** only the octopus has it.
- **Keeping the anemone's head angles in `Motion`:** the kind never
  moves; R-local.

## 11. Open questions

(The group's questions Q-5b3-1 to Q-5b3-4 are in §0.5; this unit's own:)

- **Q-5b3-5. Querier mode 2** (both hit tests): 4b names modes 1 and
  3 to 7, not 2. Planned as a numbered constant `QUERIER_MODE_2`; 4b
  names it (a sphere-only query).
  **Answered (2026-12-12, P2-26):** as planned: the querier mode goes
  into 4b's block as (P) `QUERIER_MODE_2` (wave-4 change, part A's work
  item); 4b's name wins when it gives one.
- **PC-5b3-2 (plan check 5b-3). The `CustomHitsRef` places** of the
  anemone and the octopus: main's `kit::custom_hits` has only
  `CustomHitsRef::MODEL` (1); P2-24 left the numbers open.
  **Answered (provisional, D-W5-62, 2026-12-22):** `CustomHitsRef` 2
  for the anemone (`ANEMONE`), 3 for the octopus (`OCTOPUS`), constants
  in `bt_game_content::handlers`; the allocation list is in BRIEF_RULES.

## 12. Checks

- [x] All 19 functions read in full (F16 from the C; its asm review is
      the porter's); each once in §5.
- [x] Draws C3, C5; no stops.
- [x] No function over 60 lines; F2's states and the keep-out part
      fit one function each.
- [x] Declarations compile (scratch crate).
- [ ] Not checked: F16 against the assembly; the filter bit names (p).

## Group report

Group 5b-3 (stationary, aquatic and trap enemies), planner run of
2026-11-21. **State: done.** Eight units, 188 functions, every one
planned; declarations compile in `workers/p5/g5b3` (`tools/check.sh`,
clean).

### Per unit

| Unit (plan) | Planned | Merged | Split | Deferred | Dropped | O6/O7/O9 exceptions (rule) | Own questions | Compiled | Not checked |
|---|---:|---:|---:|---:|---:|---|---|---|---|
| `claude-workspace/wave5/plans/5b-3/anemone.md` | 19 | 1 (F12 into F18) | 0 | 0 | 0 | O9 at C12: a variant outside 50..53 panics at the table index | Q-5b3-5: querier mode 2 has no 4b name | yes (`src/anemone.rs`, `src/group.rs`) | F16 against the asm; the filter bit names |
| `.../5b-3/lava_hand.md` | 18 | 1 | 0 | 0 | 0 | none (C6's index 12 reproduced, P1-11) | Q-5b3-6: the flame bone draw reads one past its 12-bone table | yes (`src/lava_hand.rs`) | [D] C5, C11; the flame's second model branch |
| `.../5b-3/boxing_glove.md` | 33 | 0 | 0 | 0 | 0 | O6 at C20: a result the C never reads is not returned | Q-5b3-7: components bit 16 has no setter (4a g1) | yes (`src/traps.rs`) | the F34 merge (p); the foot curve table; the `func_800F0064` reading |
| `.../5b-3/electric_eel.md` | 23 | 0 | 0 | 0 | 0 | none | Q-5b3-8: lifecycle bit 25 has no setter (4a g2) | yes (`src/swimmers.rs`) | F7, F23, C9 against the asm; states 10..12 |
| `.../5b-3/piranha.md` | 22 | 0 | 0 | 0 | 0 | O6 at C13: the acceleration out-parameter is scratch; O9 at C6: a count of 0 wraps | Q-5b3-9: the fish model may be none (draw skipped) | yes (`src/piranha.rs`) | C8's draw order; the floor ray's end |
| `.../5b-3/gargoyle.md` | 24 | 0 (the mapping's merge with `light/fader.c` not taken) | 0 | 0 | 0 | O9 at C11: a null base prop | Q-5b3-10: two prop helpers have no owner's item (4d L7, 4a g2); uses Q-5b3-3, -4 | yes (`src/gargoyle.rs`) | the constructor clearing the local; the filter word's readers; the asm review's "tilt" for the spin |
| `.../5b-3/chompa.md` | 29 | 0 | 0 | 0 | 0 | O9 at C9 and C14: absent data block 0 (§6.4) | Q-5b3-11: morph and bone-matrix callees have no item (4a g1) | yes (`src/chompa.rs`) | lifecycle 16 gating the draw; the by-slot names `func_800F6E00`, `func_800F56AC` |
| `.../5b-3/eyeball_plant.md` | 20 | 0 | 0 | 0 | 0 | O9 at C3: a fade through an absent link in TAKE_OVER/HAND_OVER | Q-5b3-12: `spawn_collectible_now` (5a-5 F9, D6) and a 4c by-slot test have no name; uses Q-5b3-4 | yes (`src/eyeball_plant.rs`) | F16's register (no return in range, [D]); the jingle's refusal |

"Planned" counts the functions of the unit (a merged function is
counted and named in its plan's §5). O7: no exception in the group.

### For the group

- **Shared types** (`workers/p5/g5b3/src/group.rs`, §0): the base
  bundle `StationaryWorld` and the `bundle!`/`hooks!` macros; the
  message names of §0.4; `SoundDesc`; `querier_mode`;
  `CustomHitsRef`/`CustomHits`/`HitTestHook` (Q-5b3-2);
  `KeepOutMask`/`DeflectWorld`; the stand-in service traits
  (`LightingWorld`, `ProgressWorld`, `MusicWorld`, `DeferredWorld`,
  `KindLatch2` for 5b-2's D1, `kind_latch_2` per P1-17; the neutral
  accessors of P1-17 for components 16 and lifecycle 25); the shared `lob` module (`AimWorld`,
  `LobArc`, `launch`, `step`; Q-5b3-4). `local.rs` and `stand_ins.rs`
  are copies of 5b-2's crate.
- **Questions against interface plans:** Q-5b3-1 (5-0 message table),
  Q-5b3-2 (4a g3 custom hits), Q-5b3-3 (4a g2 `collision_filter`),
  Q-5b3-4 (5-0 R-lib), Q-5b3-7 (4a g1), Q-5b3-8 (4a g2), Q-5b3-10
  (4d L7, 4a g2), Q-5b3-11 (4a g1 model/skeleton owners), Q-5b3-12
  (5a-5, 4c). Q-5b3-5 (4b querier mode) is a naming question to 4b;
  Q-5b3-6 and -9 are porter checks inside the unit.
- **The cut** (TU lines by `tools/tus.py`; `lakemonster.c` is shared
  with 5d-4, which owns its platform):

| Unit | Rust modules | TUs (lines) | Functions |
|---|---|---|---:|
| anemone | `enemies::anemone`, `enemies::octopus` | `ch/anemone.c` 272, `ch/octopus.c` 292 = 564 | 19 |
| electric_eel | `enemies::electric_eel`, `enemies::pufferfish` | `ch/eel.c` 717, `ch/pufferfish.c` 480 = 1,197 | 23 |
| piranha | `enemies::piranha` | `ch/piranha.c` 768 | 22 |
| chompa | `enemies::chompa`, `enemies::quicksand_baddy` | `ch/lakemonster.c` 1,059 (whole TU, with 5d-4's platform), `ch/quicksandbaddy.c` 560 = 1,619 | 29 |
| eyeball_plant | `enemies::eyeball_plant` (with `::seed`) | `ch/fantasy/eyeball.c` 849 | 20 |
| gargoyle | `enemies::gargoyle` (with `::fireball`), `enemies::stone_dart_gun` (with `::dart`) | `ch/lava/gargoyle.c` 434, `ch/stonedartgunhead.c` 482 = 916 | 24 |
| lava_hand | `enemies::lava_hand` (with `::flame`), `enemies::wall_snake` | `ch/lava/hand.c` 500, `ch/wallsnakebaddy.c` 238 = 738 | 18 |
| boxing_glove | `enemies::boxing_glove`, `enemies::stomping_plains_foot`, `enemies::tnt_box` (with `::stick`) | `ch/boxingglove.c` 288, `ch/dino/foot.c` 267, `ch/tnt/box.c` 312 = 867 | 33 |
| **Total** | 15 modules, 5 child kinds | 7,518 by the TU files; 7,088 by the mapping's sums | **188** |

- **Plan paths:** `claude-workspace/wave5/plans/5b-3/{anemone,
  lava_hand, boxing_glove, electric_eel, piranha, gargoyle, chompa,
  eyeball_plant}.md`; §0 and this report in `anemone.md`.
- **§3 documents read in full:** the three briefs (`group_5b_3.md`,
  `group_b3_common.md`, `planner_brief.md` below its first `---`);
  `STAGE_F_RECORD.md`; 5-0's `INTERFACE.md`; 4a's `INTERFACE.md` (with
  §15–§17); 5b-2's `minjo.md` §0, `oil_drum.md` and `REPORT.md`; 5b-1's
  `walker.md` §0. Read in part: 4c's `api_main_player.md` (the names
  used). Read by their headings and the sections the plans cite only:
  `REVIEW_CRITERIA.md`, `PORTING_GUIDE.md`, `ARCHITECTURE.md`,
  `VERIFICATION.md`.
- **Not done:** nothing in scope. No function was checked against the
  assembly beyond the [D] items named in the plans; the "not checked"
  column lists what the porter confirms. Deferred by the brief: other
  wave-5 groups, registry rows (Q-5-7), wave-4 modules, 5d-4's platform
  part of `lakemonster.c`.
