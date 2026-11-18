# Interface plan: wave 4d, the leaves of `bt_game_core` (decomp `dd255b2`)

> **PROGRESS NOTE (keep current; a resumed run starts here)**
>
> - **State (2026-11-16):** complete as a first version; all sections
>   written. The declarations of §4 and §5.2 and the pattern of §5.3
>   compile in the scratch crate (`workers/p4d/scratch`, `cargo check`
>   clean against the snapshot `af49620`, with the 4b and 4c planners'
>   declarations copied in as stand-ins). Twelve open questions, Q-4d-1 to
>   Q-4d-12; Q-4d-1 (a leaf and its root), Q-4d-2 (the libraries' records)
>   and Q-4d-3 (the getter and its oracle test) decide the form of every
>   group plan and should be answered first; Q-4d-12 decides when the
>   state and transformation planners can start.
> - **This file is assembled, do not edit it by hand:** the hand-written
>   parts are `workers/p4d/scratch/plan/*.md`; the code of §4 and §5 is
>   the scratch crate's `src/*.rs` as compiled, and the lists of §3.2,
>   §3.3, §5.2.2, §5.2.4, §5.4 and §5.5 are generated (`python3 assemble.py` in the scratch
>   directory, after `cargo check` and `python3 check.py`). A change to a
>   signature is made in `src/*.rs`, checked, and the file is assembled
>   again. The author's answers go into a part of their own
>   (`plan/99_answers.md`), which the assembly keeps.
> - **Read in full:** `porter/briefs/interface_4d.md`,
>   `porter/planner_brief.md`; of 4c's interface plan §1 to §4, §5.1,
>   §5.2.2, §5.2.3, §5.3, §6 to §8, §10, §11 and the answers; of 4b's §1
>   to §3, §5.1 to §5.3 and §13; of 4a's §4.6 and §13 to §15; stage F's
>   §3 and §8 to §11; ARCHITECTURE §4.1, §4.2, §4.12, §4.13 and D-27;
>   `inputs/modules_4d.txt`; the scratch declarations of 4b (`types.rs`,
>   the trait lists) and 4c (`types.rs`, `player.rs`, `traits.rs`,
>   `pattern.rs`). **Not read:** the method tables of 4c §5.2.1, §5.4.1
>   and §5.4.2 beyond what the pattern needed; 4b §4 and §5.4; the 4a
>   group plans.
> - **Read of the mapping:** every target of the 4d modules (module, TU,
>   functions; `g4d.py`), the TUs' `lines`. **Not read:** the entries'
>   `summary`, `rust_notes`, `open_questions`, `asm_review` (the group
>   planners read them); the comments the decompilation keeps above its
>   functions were read with the bodies.
> - **Read of the C:** §12 has the list. In short: in full the TUs
>   `bs/turn.c`, `bs/drone.c`, `bs/rest.c`, `ba/sudie.c`, `ba/bee.c`,
>   `bs/bee.c`, `ba/buzz.c`, `ba/mum.c`, `ba/pulse.c`, `ba/van.c`,
>   `ba/washer.c`, `ba/wandglow.c`, `ba/statemem.c`, `ba/dronemem.c`,
>   `core2/1EE27C0.c`; every one of the 335 shared functions (§5.4), the
>   short ones in full, the long ones by their first 300 to 600
>   characters; about twenty of their callees. Not read: about 4,000 of
>   the 4,465 functions of 4d.
> - **Scripts in `workers/p4d/scratch/`** (reusable; they read p4c's
>   `out/fnindex.tsv` and the mapping, and write only below this
>   directory): `g4d.py` (`mods`, `parts`, `parts2`, `in`, `out`, `who`,
>   `xtu`: the 4d modules, their TU parts with the TU's lines apportioned,
>   the call graph), `groups.py` (`sizes`, `shared`, `w5`, `calls`: the
>   cut and what crosses it; the cut itself is its `RULES`),
>   `classify.py` (the shared functions by who calls them: A another 4d
>   group, B the core, C the leaf's own root only, S the session or a
>   lower crate only), `rd.py`, `fn.py`, `cf.py` (compact bodies),
>   `names.py`, `sim.py` and `pairs.py` (near copies), `stg.py` (the
>   states per group), `inner.py` (calls between the roots inside a
>   group), `upcalls.py`, `upw5.py` (what 4d calls outside itself),
>   `ported.py` (the port's item for an original), `check.py` (every
>   shared function is named), `assemble.py`, `setup_standins.sh`.
> - **Answers applied (2026-11-18):** the catalog's "4d interface plan"
>   entries P2-102 to P2-124, with P2-09, P2-34, P2-139, P3-10, P3-12,
>   P3-15, P3-16, P3-17, P4-13 and P4-27: §3.3, T6 to T8, T13 to T18
>   (T17's doors, T18's renames), T19 to T22, F3 to F6, F8, F9, F12 to
>   F17, `PlayerStatesWorld`'s E25, E28 and stand rows, §5.3 (the trait
>   sessions, case 9, the bee's reset), §7's rows and §10. Round 2
>   (2026-11-18): the requests of the other plan editors (P1-03's
>   `StateTables` in §4.1, P1-09's `rumble` in the 4c stand-in, P1-10,
>   P1-11 and P3-02 in F2, 4b-3's names for F3's first-person methods,
>   the homing record's size in §4.4); the edits are in the scratch's
>   sources (the owners' types as stand-ins in `src/owners.rs`, not
>   assembled) and this file is assembled again, the generated lists with
>   it. Open: none of these entries; Q-4d-1 to Q-4d-12 keep their
>   "Assumed" lines (not in the catalog).
> - **Next:** the author's answers to Q-4d-1 to Q-4d-12; the check of the
>   cut against 4c's group plans when they exist (§3.5); then the
>   seventeen group planners, each with this plan as fixed input.

## 1. Summary

Wave 4d ports the leaves of the game core: 4,465 functions in 116
modules of the mapping's depth 4 (the player's states, the eleven
transformations, one hazard, and 103 leaves of the 4b modules), about
96,600 lines of C. This plan cuts them into **seventeen groups** (§3)
and fixes what more than one group touches, what 4a to 4c already call
in these modules, and what wave 5 receives:

- **The cut** (§3): five groups of player states (S1 to S5), three of
  transformations (T1 to T3), nine of leaves (L1 to L9), each between
  about 4,200 and 7,200 lines of C. Families that are near copies of each
  other are in one group, so that one planner decides their shape.
- **The state family's pattern** (§4.1): a state is up to three hook
  functions and a getter that is a `match` over the script; a family that
  shares a set-up has a session (`enter_…_session`, `leave_…_session`,
  tested with the class); the state's own words are named views of the
  scratch; the family's memory is a variant of `StateMemory`; the hooks
  of all states are reached through one function,
  `player::states::state_hook`, that the concrete `World` forwards
  `StateTableWorld::state_hook` to.
- **The transformation's pattern** (§4.2): its blocks in `Player<W>` are
  plain structs with block methods; what its states and the core call in
  it is a block method, a player method or a method of
  `TransformationsWorld`, by 4c's four levels.
- **R-leaf and R-object** (§5.1): a leaf of a 4b module belongs to its
  root: it keeps its globals in a field of the root's state struct and
  names the root's state trait; everything else reaches it through the
  root's service trait. A library whose record a caller holds (a
  zoombox, an option menu, a spline follower, a spell's sparkles, a
  projectile's homing, the footstep sounds) declares a plain struct with
  methods; its functions that need the world take the record beside the
  world.
- **24 shared types** (T1 to T24; §4): the ten blocks of the
  transformations, `StateMemory` with its four layouts and `DroneMemory`,
  eight records of the libraries and `HitMatch`.
- **Seventeen traits with 228 methods** (§5.2): `PlayerStatesWorld` (42)
  and `TransformationsWorld` (16), which are 4d's, and the 4d part of
  fifteen traits of 4a and 4b; beside them 72 object methods, 5 block
  methods and 3 player methods that are called directly.
- **335 shared functions** (§5.4): 305 named here, 25 named by 4b's
  plan, 5 steps of the player's lifecycle; 14 rows are [D]. 169 further
  functions that only the leaf's own root, the session or a lower crate
  calls are listed and left to R-up (§5.5).
- **Near copies** (§6): four pairs become one parameterised module
  each; six pairs are a question (Q-4d-6).
- **What 4d calls outside itself** (§5.2.4): where the name of each
  kind of callee comes from; 43 functions of 4b roots and the session
  and 20 of wave 5 that no earlier plan names are listed.
- **The vocabulary** (§8): getter, session, scratch view, state memory,
  mode (of the drone), leaf, root, library, record, pod, zoombox, option
  menu, hit match.

The shape in one paragraph: a state is a set of hook functions over
`&mut W` and the player's slot, found by the state machine through one
`match`; it reads and writes the player's blocks through their owners'
methods, keeps its own words in the scratch and its family's memory, and
reaches every other family, every module of the player's core and every
subsystem through a service trait, which the oracle stubs. A leaf is a
part of its 4b module: its state is a field of the module's state, its
functions are the module's functions, and the module's service trait is
the only way in from outside.

## 2. What is fixed before this plan

- **Stage F, 4a, 4b and 4c** (`plans/4a/INTERFACE.md` with §13 to §15,
  `plans/4b/INTERFACE.md` with §13, `plans/4c/INTERFACE.md` with the
  author's answers): the framework's types and `ActorWorld`; the rules
  R-up, R-bit, R-flag-type, R-lower, R-kinds, R-generic, R-field, R-order
  (4a), R-reach, R-component, R-hook (4b), R-player, R-lifecycle,
  R-facade, R-outside (4c); the state-struct and state-trait pattern of
  4b §3.1; `Player<W>` with its 86 blocks, `Players<W>` and
  `PlayersState`; the state machine's shape (4c §6) with what a state may
  call (4c §6.4); the service traits of 4a to 4c and their methods; the
  patterns of 4a §5.3, 4b §5.3 and 4c §5.3. They hold for 4d unless this
  plan says otherwise (§5.2.3 lists where).
- **The author's decisions** F4 (this plan cuts 4d's groups; §3) and
  Q-4c-6 and Q-4c-8 (the family's memory is an enum declared by 4d; the
  state table's hooks are behind `StateTableWorld::state_hook`).
- **The demand of the earlier plans:** 4c §6.5 (the hooks, the
  `PlayerStatesWorld` methods, the types of `StateMemory`, `DroneMemory`
  and the transformations' blocks), 4c §5.2.2 (`CombatWorld`,
  `EffectsWorld`, `PlayerStatesWorld`, the three new methods in 4b's
  traits), 4b §5.2.1 (the leaves behind `SpatialWorld`, `ManagerWorld`,
  `CutsceneWorld`, `UiWorld`, `PhysicsWorld`, `PathWorld`,
  `CameraWorld`), 4a §15 (`CombatWorld::apply_hit`, the actor's `health`
  at +0x5C).
- **Not in 4d:** the roots of the 4b modules and the player's core (4a
  to 4c, planned); `world::environments`, the actor kinds, the minigames
  and `bt_game::session` (wave 5 and later: callers that reach 4d
  through the traits; a method they need and this plan does not list is
  added by R-up).

## 3. The cut into groups (F4) — fixed (the groups); the units inside a group are the group planner's

Made from the state table (4c §6.5, `states.py`), the mapping's modules,
the call graph across the 4d modules (`groups.py`) and the near copies
(§6). The cut is `RULES` in `workers/p4d/scratch/groups.py`.

### 3.1 The seventeen groups

Lines are the mapping's lines of each TU, apportioned to a TU's parts by
the length of their functions (the measure of `inputs/modules_4d.txt`).
The index of functions finds 4,454 of the mapping's 4,465 (it misses
eleven definitions with unusual headers; the mapping stays the authority
for the function lists).

| Group | Content | States | Functions | Lines of C |
|---|---|---|---|---|
| **S1** | the pair on the ground and the states every family wraps: `stand`, `walk`, `turn`, `jump`, `twirl`, `ow`, `rebound`, `splat`, `die` (with `ba/sudie`), `choke_die`, `crash_out`, `rest`, `ledge_hang`, `climb`; the drone state `bs/drone` and its twelve modes; `player::states`' root with `state_hook` | 35 | 316 | 5,975 |
| **S2** | the pair's moves: `beak_barge`, `beak_buster`, `bill_drill`, `breegull_bash`, `claw_swipe`, `feathery_flap`, `flap_flip`, `rat_a_tat_rap`, `shock_jump`, `wonderwing`, `talon_trot`, `carry`, `throw`, `ride`, `talk`, `silo_wait`, `jiggy_dance`, `timeout`, `split_up`; and the crouch cluster of the pair and of Kazooie: `crouch`, `egg_ass`, `egg_head`, `flamethrower`, `kazooie::crouch`, `kazooie::egg_fire`, `kazooie::flamethrower` | 60 | 340 | 6,644 |
| **S3** | air and water: `fly`, `kazooie::fly`, `kazooie::glide`, `swim`, the fifteen modules of `swim_underwater`, `banjo::swim`, `kazooie::swim`, `transformations::mumbo::states::swim`, `wading_boots`, `kazooie::wading_boots` | 75 | 368 | 5,781 |
| **S4** | Banjo alone and Kazooie alone: `banjo::{flip, pack_whack, sack_pack, shack_pack, snooze_pack}`, `taxi_pack`, `kazooie` (the common part) and `kazooie::{claw_clamber_boots, die, feathery_flap, hatch, idle, jump, leg_spring, ow, springy_step_shoes, talon_torpedo, walk, wing_whack}` | 64 | 347 | 6,085 |
| **S5** | the first person: `first_person` and its five parts (`aim`, `camera`, `combat`, `movement`, `viewmodel`), one TU | 20 | 302 | 6,032 |
| **T1** | `detonator`, `van`, `washing_machine`, `snowball` (blocks, states, the coin, the laundry) | 49 | 329 | 5,092 |
| **T2** | `mumbo` without his swim (block, wand glow, heal spell, states), `clockwork_kazooie`, `bee` (blocks, states, the stinger) | 37 | 273 | 4,493 |
| **T3** | `trex` (both sizes), `submarine` (block, states, torpedo, sonar ping), `golden_goliath`, `stony` | 51 | 335 | 5,250 |
| **L1** | the camera's leaves: `camera::{modes (24 parts), node_db, player_camera, pod, start, deflect, wibble}` | – | 392 | 7,166 |
| **L2** | the cutscene's leaves: `cutscene::{director, intro (7 parts), intro_sync, credits, anim_seq, anim_sequence, sequence_tables}` | – | 143 | 6,235 |
| **L3** | the dialog's leaves: `dialog::{exec, zoombox, zoombox_data, camera, state, first_time}` | – | 138 | 4,912 |
| **L4** | menus and saves: `ui::{option_menu, pause_menu, infobar, intro_text, screen_adjust, screen_draw}`, `progress::{save_data, save_slots, save_store, save_checksum, global_settings, fixups, world_unlocks}`, `cheats::{code_chamber, menu}` | – | 305 | 6,846 |
| **L5** | the effects' leaves: the nineteen modules of `effects::…` | – | 268 | 6,375 |
| **L6** | the mesh effects: the fourteen modules of `world::mesh_fx::…` | – | 160 | 4,476 |
| **L7** | the world's data: `world::scene::{map_model, map_sections, sky, lens_flare, props}`, `world::spatial::{cube_grid, prop_search, map_sections, zone_bounds, water}`, `world::manager::{level, lifecycle, map_load, map_state_store, map_table}` | – | 163 | 5,179 |
| **L8** | paths and travel: `paths::{find, loader, node_events, script, spline_follower, timed_spline}`, `world::transit::{chuffy, entrances, goto, map_exits, restart}`, `world::triggers::player_control_zone`, `world::props::floater` | – | 167 | 6,611 |
| **L9** | hits and pushes: `combat` (the six functions of `core2/1EE27C0.c`), `combat::{hit_table, freeze, homing}`, `physics::{bounce, deflect, water_current}`, `actors::hazards::gas_fog` | – | 108 | 4,235 |
| | **all** | 391 | 4,454 | 97,387 |

Why these boundaries:

- **A state belongs to the TU of its getter** (4c §6.5), a TU to its
  mapping module; a group is a set of modules. No TU is split between
  groups except where the mapping splits it (`bs/firstp.c`, `bs/wim.c`,
  `bs/mum.c`, `bs/washer.c` are each in one group all the same).
- **The class that holds most of the pair's families is too large for
  one group**; it is cut by who is played (the pair in S1 and S2, the two alone in S4) and by medium
  (S3). The classes with a session of their own stay whole, with one
  exception: Mumbo's class has his swim in S3, because `bs/mum/swim.c`
  and `bs/kaz/paddle.c` are near copies (§6); the swim reaches Mumbo's
  session through two service methods (§5.2).
- **The shared states** (`bs/drone` with its modes, `bs/rest`,
  `ba/sudie`) are in S1 together with the pair's basic states that the
  others hand over to; every other state group and every transformation
  calls them through `PlayerStatesWorld` (§5.2).
- **The crouch cluster** is in S2: `crouch` decides the next move for
  the egg states of the pair, `kazooie::crouch` for Kazooie's, and the
  six egg and flamethrower TUs are near copies in pairs (§6).
- **The first person** is one TU of 6,032 lines with one memory of 0x2A8
  bytes; it is its own group. Its callers in 4c (seven modules) and its
  calls into the clockwork Kazooie (T2) and the first-person camera (L1)
  are in §5.2.
- **A leaf group is the leaves of one 4b module** where they fill a
  group (L1, L2, L3, L5, L6). The others are put together for size, by
  what they call (`inner.py`): the cheats' menu is an option menu (21
  callees of `ui` in `cheats`) and the menus read the settings (L4);
  `subsystems::combat` calls the bounce (L9); the world's lifecycle
  calls the cube grid and the map sections the scene (L7). The leaves of
  `paths`, `transit`, `triggers` and `props` call nothing of each other;
  L8 is a group of size only, and its planner may plan the four parts
  one after the other.
- **`subsystems::minigame`**, which the brief names among the leaves, is
  not in `inputs/modules_4d.txt`; it is wave 5's.

### 3.2 The groups' modules and TU parts

Generated (`module` (`TU` functions/lines)):

- **S1** (28 TU parts, 316 functions, 5975 lines): `states::choke_die` (`bs/chokedie.c` 4/87), `states::climb` (`bs/climb.c` 19/306), `states::crash_out` (`bs/crashout.c` 6/119), `states::die` (`ba/sudie.c` 13/155), `states::die` (`bs/die.c` 13/302), `states::drone` (`bs/drone.c` 5/243), `states::drone::bitten` (`bs/drone/bitten.c` 13/235), `states::drone::bubbled` (`bs/drone/bubbled.c` 9/120), `states::drone::fall_die` (`bs/drone/falldie.c` 5/102), `states::drone::fired` (`bs/drone/fired.c` 4/57), `states::drone::goto` (`bs/drone/goto.c` 12/198), `states::drone::jump` (`bs/drone/jump.c` 5/76), `states::drone::look` (`bs/drone/look.c` 5/81), `states::drone::slide` (`bs/drone/slide.c` 7/142), `states::drone::suck_under` (`bs/drone/suckunder.c` 5/74), `states::drone::transform` (`bs/drone/xform.c` 21/481), `states::drone::vanish` (`bs/drone/vanish.c` 9/164), `states::drone::wait_clockwork_kazooie` (`bs/drone/waitbabykaz.c` 4/66), `states::jump` (`bs/jump.c` 22/542), `states::ledge_hang` (`bs/ledge.c` 40/590), `states::ow` (`bs/ow.c` 4/51), `states::rebound` (`bs/rebound.c` 4/54), `states::rest` (`bs/rest.c` 28/350), `states::splat` (`bs/splat.c` 5/95), `states::stand` (`bs/stand.c` 17/449), `states::turn` (`bs/turn.c` 4/101), `states::twirl` (`bs/twirl.c` 4/93), `states::walk` (`bs/walk.c` 29/642).
- **S2** (27 TU parts, 340 functions, 6644 lines): `states::beak_barge` (`bs/bbarge.c` 5/192), `states::beak_buster` (`bs/bbuster.c` 5/220), `states::bill_drill` (`bs/bbilldrill.c` 14/337), `states::breegull_bash` (`bs/breegullbash.c` 8/137), `states::carry` (`bs/carry.c` 25/294), `states::claw_swipe` (`bs/claw.c` 4/113), `states::crouch` (`bs/crouch.c` 11/304), `states::egg_ass` (`bs/beggass.c` 4/89), `states::egg_head` (`bs/begghead.c` 4/92), `states::feathery_flap` (`bs/bflap.c` 10/227), `states::flamethrower` (`bs/bkflamethrower.c` 6/168), `states::flap_flip` (`bs/bflip.c` 6/197), `states::jiggy_dance` (`bs/jig.c` 12/199), `states::kazooie::crouch` (`bs/kaz/crouch.c` 10/218), `states::kazooie::egg_fire` (`bs/kaz/eggass.c` 4/82), `states::kazooie::egg_fire` (`bs/kaz/egghead.c` 4/88), `states::kazooie::flamethrower` (`bs/kaz/flamethrower.c` 6/120), `states::rat_a_tat_rap` (`bs/bpeck.c` 5/172), `states::ride` (`bs/ride.c` 24/363), `states::shock_jump` (`bs/hock.c` 8/267), `states::silo_wait` (`bs/silowait.c` 5/63), `states::split_up` (`bs/splitup.c` 21/270), `states::talk` (`bs/talk.c` 5/71), `states::talon_trot` (`bs/btrot.c` 83/1546), `states::throw` (`bs/throw.c` 5/125), `states::timeout` (`bs/timeout.c` 8/116), `states::wonderwing` (`bs/bwhirl.c` 38/574).
- **S3** (25 TU parts, 368 functions, 5781 lines): `states::banjo::swim` (`bs/ban/swim.c` 22/378), `states::fly` (`bs/bfly.c` 52/909), `states::kazooie::fly` (`bs/kaz/fly.c` 51/815), `states::kazooie::glide` (`bs/kaz/glide.c` 24/324), `states::kazooie::swim` (`bs/kaz/paddle.c` 28/330), `states::kazooie::wading_boots` (`bs/kaz/stilt.c` 38/547), `states::swim` (`bs/swim.c` 22/395), `states::swim_underwater` (`bs/wim.c` 4/64), `states::swim_underwater::bounce` (`bs/wim.c` 4/35), `states::swim_underwater::dive` (`bs/wim.c` 4/87), `states::swim_underwater::drone` (`bs/wim.c` 4/32), `states::swim_underwater::drown` (`bs/wim.c` 4/89), `states::swim_underwater::fast` (`bs/wim.c` 4/104), `states::swim_underwater::glide` (`bs/wim.c` 4/78), `states::swim_underwater::hurt` (`bs/wim.c` 4/64), `states::swim_underwater::idle` (`bs/wim.c` 3/74), `states::swim_underwater::locked` (`bs/wim.c` 4/41), `states::swim_underwater::paddle` (`bs/wim.c` 4/97), `states::swim_underwater::plunge` (`bs/wim.c` 4/83), `states::swim_underwater::pose` (`bs/wim.c` 4/35), `states::swim_underwater::spin` (`bs/wim.c` 4/30), `states::swim_underwater::split_up` (`bs/wim.c` 5/62), `states::swim_underwater::wait` (`bs/wim.c` 5/72), `states::wading_boots` (`bs/blongleg.c` 42/702), `transformations::mumbo::states::swim` (`bs/mum/swim.c` 24/333).
- **S4** (19 TU parts, 347 functions, 6085 lines): `states::banjo::flip` (`bs/ban/bflip.c` 6/159), `states::banjo::pack_whack` (`bs/ban/packwhack.c` 6/153), `states::banjo::sack_pack` (`bs/ban/sack.c` 62/944), `states::banjo::shack_pack` (`bs/ban/shack.c` 34/440), `states::banjo::snooze_pack` (`bs/ban/snooze.c` 27/358), `states::kazooie` (`bs/kaz.c` 5/60), `states::kazooie::claw_clamber_boots` (`bs/kaz/shoessuckspline.c` 11/150), `states::kazooie::die` (`bs/kaz/die.c` 5/127), `states::kazooie::feathery_flap` (`bs/kaz/spring.c` 6/131), `states::kazooie::hatch` (`bs/kaz/hatch.c` 7/146), `states::kazooie::idle` (`bs/kaz/still.c` 20/320), `states::kazooie::jump` (`bs/kaz/jump.c` 17/384), `states::kazooie::leg_spring` (`bs/kaz/shock.c` 9/225), `states::kazooie::ow` (`bs/kaz/ow.c` 8/105), `states::kazooie::springy_step_shoes` (`bs/kaz/shoesspringjump.c` 5/81), `states::kazooie::talon_torpedo` (`bs/kaz/torpedo.c` 48/692), `states::kazooie::walk` (`bs/kaz/move.c` 16/380), `states::kazooie::wing_whack` (`bs/kaz/wingwhack.c` 9/232), `states::taxi_pack` (`bs/taxi.c` 46/998).
- **S5** (6 TU parts, 302 functions, 6032 lines): `states::first_person` (`bs/firstp.c` 122/2189), `states::first_person::aim` (`bs/firstp.c` 44/908), `states::first_person::camera` (`bs/firstp.c` 15/251), `states::first_person::combat` (`bs/firstp.c` 35/841), `states::first_person::movement` (`bs/firstp.c` 30/759), `states::first_person::viewmodel` (`bs/firstp.c` 56/1083).
- **T1** (23 TU parts, 329 functions, 5092 lines): `transformations::detonator` (`ba/pulse.c` 5/67), `transformations::detonator::states` (`bs/tnt.c` 71/1093), `transformations::detonator::states` (`bs/tntswim.c` 24/327), `transformations::snowball` (`ba/snowll.c` 22/489), `transformations::snowball` (`bs/snowball.c` 44/530), `transformations::van::coin` (`ch/fair/coin.c` 3/70), `transformations::van::component` (`ba/van.c` 9/94), `transformations::van::states` (`bs/van.c` 53/899), `transformations::van::states` (`bs/vanswim.c` 24/314), `transformations::washing_machine::component` (`ba/washer.c` 10/101), `transformations::washing_machine::laundry` (`ch/laundry.c` 7/161), `transformations::washing_machine::states` (`bs/washer.c` 8/136), `transformations::washing_machine::states::bounce` (`bs/washer.c` 4/39), `transformations::washing_machine::states::die` (`bs/washer.c` 5/99), `transformations::washing_machine::states::drone` (`bs/washer.c` 4/48), `transformations::washing_machine::states::fall` (`bs/washer.c` 4/82), `transformations::washing_machine::states::idle` (`bs/washer.c` 4/49), `transformations::washing_machine::states::jump` (`bs/washer.c` 4/121), `transformations::washing_machine::states::rest` (`bs/washer.c` 4/30), `transformations::washing_machine::states::shoot` (`bs/washer.c` 4/57), `transformations::washing_machine::states::spin` (`bs/washer.c` 4/35), `transformations::washing_machine::states::walk` (`bs/washer.c` 7/94), `transformations::washing_machine::states::wash_worker` (`bs/washer.c` 5/159).
- **T2** (25 TU parts, 273 functions, 4493 lines): `transformations::bee` (`ba/bee.c` 10/125), `transformations::bee` (`ba/buzz.c` 8/87), `transformations::bee::states` (`bs/bee.c` 3/57), `transformations::bee::states::fly` (`bs/beefly.c` 26/462), `transformations::bee::states::ground` (`bs/beemain.c` 40/642), `transformations::bee::stinger` (`ch/stinger.c` 10/283), `transformations::clockwork_kazooie` (`ba/bykaz.c` 15/148), `transformations::clockwork_kazooie::states` (`bs/babykaz.c` 47/787), `transformations::mumbo` (`ba/mum.c` 8/96), `transformations::mumbo::spells::heal` (`ch/mumbo/healspell.c` 7/257), `transformations::mumbo::states::cast_spell` (`bs/mum/cast.c` 6/150), `transformations::mumbo::states::common` (`bs/mum.c` 5/108), `transformations::mumbo::states::die` (`bs/mum.c` 6/93), `transformations::mumbo::states::drone` (`bs/mum.c` 4/21), `transformations::mumbo::states::fall` (`bs/mum.c` 4/61), `transformations::mumbo::states::idle` (`bs/mum/still.c` 11/146), `transformations::mumbo::states::jump` (`bs/mum.c` 6/134), `transformations::mumbo::states::ow` (`bs/mum.c` 8/69), `transformations::mumbo::states::rest` (`bs/mum.c` 4/28), `transformations::mumbo::states::somersault` (`bs/mum.c` 4/45), `transformations::mumbo::states::splat` (`bs/mum/splat.c` 4/66), `transformations::mumbo::states::walk` (`bs/mum/move.c` 11/183), `transformations::mumbo::states::wand_attack` (`bs/mum/attack.c` 10/206), `transformations::mumbo::wand_glow` (`ba/wandglow.c` 8/81), `transformations::mumbo::wand_glow` (`ch/wandglow.c` 8/158).
- **T3** (9 TU parts, 335 functions, 5250 lines): `transformations::golden_goliath` (`bs/statue.c` 50/756), `transformations::golden_goliath` (`ch/gold/statue.c` 8/276), `transformations::stony` (`bs/stonehead.c` 53/809), `transformations::submarine::component` (`ba/sub.c` 24/402), `transformations::submarine::sonar_ping` (`ch/ping.c` 4/133), `transformations::submarine::states` (`bs/sub.c` 50/741), `transformations::submarine::torpedo` (`ch/torpedo.c` 9/300), `transformations::trex::states` (`bs/trexlarge.c` 72/916), `transformations::trex::states` (`bs/trexsmall.c` 65/917).
- **L1** (36 TU parts, 392 functions, 7166 lines): `camera::deflect` (`nc/ba/deflect.c` 2/82), `camera::modes::bee` (`nc/ba/bee.c` 4/68), `camera::modes::climb` (`nc/ba/climb.c` 6/85), `camera::modes::death` (`nc/ba/die.c` 7/83), `camera::modes::dive` (`nc/ba/dive.c` 6/69), `camera::modes::dolly` (`nc/ba/dolly.c` 5/106), `camera::modes::first_person` (`nc/ba/1p.c` 19/302), `camera::modes::fixed_pos_rot` (`nc/fixposrot.c` 15/124), `camera::modes::fixed_position` (`nc/ba/fixpos.c` 6/99), `camera::modes::fly` (`nc/ba/fly.c` 7/96), `camera::modes::glide` (`nc/ba/glide.c` 4/76), `camera::modes::jiggy_jig` (`nc/ba/jig.c` 6/81), `camera::modes::ledge` (`nc/ba/ledge.c` 5/70), `camera::modes::pan` (`nc/ba/pan.c` 7/91), `camera::modes::pivot` (`nc/ba/pivot.c` 5/91), `camera::modes::spiral` (`nc/ba/spiral.c` 8/97), `camera::modes::spline` (`nc/ba/spline.c` 14/317), `camera::modes::string` (`nc/ba/string.c` 7/124), `camera::modes::submarine` (`nc/ba/sub.c` 3/93), `camera::modes::suck` (`nc/ba/suck.c` 7/88), `camera::modes::swim` (`nc/ba/swim.c` 4/112), `camera::modes::talon_torpedo` (`nc/ba/kaztorp.c` 3/84), `camera::modes::target` (`nc/ba/target.c` 8/96), `camera::modes::waypoint` (`ch/camwaypoint.c` 3/71), `camera::modes::waypoint` (`nc/ba/waypoint.c` 4/107), `camera::node_db` (`ca/dbfunc.c` 53/731), `camera::node_db` (`ca/dbio.c` 2/114), `camera::node_db` (`ca/dbmgrDll.c` 8/225), `camera::player_camera` (`pl/camera.c` 16/198), `camera::pod` (`ca/pod.c` 23/272), `camera::pod` (`nc/pod.c` 41/679), `camera::pod::dialog` (`nc/pod/dialog.c` 40/1188), `camera::pod::fixed` (`nc/pod/fixpos.c` 10/182), `camera::pod::node_cam` (`nc/pod/ucam.c` 29/760), `camera::start` (`nc/start.c` 1/32), `camera::wibble` (`ch/camerawibble.c` 4/73).
- **L2** (15 TU parts, 143 functions, 6235 lines): `cutscene::anim_seq` (`an/seq.c` 12/148), `cutscene::anim_sequence` (`ch/anim.c` 10/134), `cutscene::credits` (`ch/credits.c` 22/659), `cutscene::credits::chompas_lunch` (`ch/ompaslun.c` 7/159), `cutscene::director` (`gl/cutDll.c` 28/358), `cutscene::intro::anim_cues` (`in/antab.c` 8/1423), `cutscene::intro::camera` (`ch/intro/cam.c` 5/277), `cutscene::intro::character` (`ch/intro/char.c` 23/1783), `cutscene::intro::cue_drivers` (`in/drv_audio.c` 3/387), `cutscene::intro::cue_drivers` (`in/drv_fx.c` 2/270), `cutscene::intro::cue_drivers` (`in/drv_lights.c` 1/62), `cutscene::intro::ticker` (`ch/intro/ticker.c` 11/338), `cutscene::intro_sync` (`gl/introsyncDll.c` 9/180), `cutscene::sequence_tables` (`seq/dat.c` 1/38), `cutscene::sequence_tables` (`seq/define.c` 1/19).
- **L3** (6 TU parts, 138 functions, 4912 lines): `dialog::camera` (`gc/dialog/camera.c` 19/326), `dialog::exec` (`gc/dialog/exec.c` 31/1582), `dialog::first_time` (`su/dialog.c` 2/50), `dialog::state` (`gc/dialog/Dll.c` 1/124), `dialog::zoombox` (`gc/zoombox.c` 78/2133), `dialog::zoombox_data` (`gc/zoomboxdata.c` 7/697).
- **L4** (21 TU parts, 305 functions, 6846 lines): `cheats::code_chamber` (`ch/coderoombits.c` 16/692), `cheats::menu` (`ch/eatomenu.c` 14/314), `progress::fixups` (`gc/gamefix.c` 5/59), `progress::global_settings` (`gl/obaldata.c` 6/91), `progress::global_settings` (`gl/obalsettings.c` 15/241), `progress::save_checksum` (`gl/crc.c` 3/51), `progress::save_data` (`gl/gamedata.c` 14/260), `progress::save_slots` (`gl/savegame.c` 18/324), `progress::save_store` (`gl/gamestore.c` 12/131), `progress::world_unlocks` (`su/jiggy.c` 12/149), `ui::infobar` (`sc/infobar.c` 31/512), `ui::infobar::counter_text` (`sc/custom.c` 14/266), `ui::infobar::counter_text` (`sc/custom_big.c` 8/129), `ui::infobar::icon_row` (`ch/honeyb.c` 1/47), `ui::infobar::icon_row` (`sc/custom_banjo.c` 4/148), `ui::intro_text` (`ch/intro/text.c` 9/281), `ui::intro_text` (`gc/introtext.c` 5/114), `ui::option_menu` (`gc/newoption.c` 65/1813), `ui::pause_menu` (`gc/newpause.c` 43/1044), `ui::screen_adjust` (`ch/screenadjust.c` 5/100), `ui::screen_draw` (`fx/dialog.c` 5/81).
- **L5** (32 TU parts, 268 functions, 6375 lines): `effects::ambient_sounder` (`ch/sounder.c` 4/65), `effects::appear_fx` (`ch/appearfx.c` 10/293), `effects::egg_effects` (`fx/egg.c` 14/175), `effects::electric_sparks` (`ch/electricfence.c` 2/85), `effects::exploder` (`ch/exploder.c` 31/923), `effects::exploder::skeleton` (`ch/skeletonexplode.c` 20/522), `effects::fire` (`ch/fire/fx.c` 15/615), `effects::fire` (`ch/flamer.c` 12/414), `effects::fire::static_torch` (`ch/statictor.c` 7/110), `effects::floor_bubbles` (`ch/floorbubbles.c` 4/104), `effects::floor_smoke` (`ch/hot/floorsmoke.c` 5/139), `effects::footsteps` (`fx/step.c` 23/364), `effects::generic_presets` (`fx/genlist.c` 4/44), `effects::lights::demon` (`ch/light/demon.c` 6/113), `effects::lights::fader` (`ch/light/fader.c` 5/202), `effects::lights::halo` (`ch/light/halo.c` 6/183), `effects::mumbo_magic` (`ch/jujubagfx.c` 8/166), `effects::mumbo_magic` (`fx/mumbo.c` 1/24), `effects::mumbo_magic` (`su/mumbofx.c` 32/620), `effects::rain_ripples` (`ch/rainripples.c` 4/103), `effects::smoke_puff` (`fx/dlsmoke.c` 1/18), `effects::sparkle` (`ch/sparkle.c` 2/71), `effects::sparkle` (`fx/sparkle.c` 4/90), `effects::sparkle` (`fx/spgold.c` 3/37), `effects::sparkle` (`fx/twinkle.c` 3/48), `effects::water::air_bubbles` (`fx/airbub.c` 2/32), `effects::water::ripple` (`fx/ripple.c` 7/105), `effects::water::splash` (`fx/splash.c` 3/49), `effects::water::splash_25d` (`fx/splash25d.c` 2/47), `effects::water_drips` (`ch/drips.c` 6/155), `effects::waterfall` (`ch/waterfall/fx.c` 5/139), `effects::weather` (`ch/weather.c` 17/320).
- **L6** (25 TU parts, 160 functions, 4476 lines): `world::mesh_fx::bounce` (`id/bounce.c` 11/496), `world::mesh_fx::flame` (`id/flame.c` 6/210), `world::mesh_fx::flash` (`id/flash.c` 4/57), `world::mesh_fx::flash` (`id/flasha.c` 6/119), `world::mesh_fx::flash` (`id/flashbaddie.c` 4/56), `world::mesh_fx::furnace_fire` (`ch/boiler/id.c` 21/401), `world::mesh_fx::glow` (`id/glow.c` 4/53), `world::mesh_fx::glow` (`id/glowa.c` 6/72), `world::mesh_fx::gold_hoard` (`ch/idgoldhorde.c` 4/110), `world::mesh_fx::light` (`id/light.c` 4/57), `world::mesh_fx::registry` (`id/world.c` 7/167), `world::mesh_fx::registry` (`id/worldmake.c` 9/328), `world::mesh_fx::scroll` (`id/scroll.c` 4/63), `world::mesh_fx::twinkle` (`id/twinkle.c` 8/239), `world::mesh_fx::twinkle` (`id/twinklea.c` 4/56), `world::mesh_fx::twinkle` (`id/twinklecolour.c` 7/233), `world::mesh_fx::vp` (`vp/module.c` 7/376), `world::mesh_fx::vp::flicker` (`vp/flicker.c` 4/89), `world::mesh_fx::vp::glow` (`vp/glow.c` 4/94), `world::mesh_fx::vp::light` (`vp/light.c` 8/395), `world::mesh_fx::vp::scroll` (`vp/scroll.c` 4/122), `world::mesh_fx::vp::wibble` (`vp/wibble.c` 7/197), `world::mesh_fx::water` (`id/water.c` 5/114), `world::mesh_fx::wave` (`id/wave.c` 4/126), `world::mesh_fx::wibble` (`id/wibble.c` 8/246).
- **L7** (17 TU parts, 163 functions, 5179 lines): `world::manager::level` (`gc/level.c` 8/169), `world::manager::lifecycle` (`gs/worldDll.c` 4/180), `world::manager::map_load` (`gc/sectionDll.c` 2/69), `world::manager::map_state_store` (`co/sectionstor.c` 5/106), `world::manager::map_table` (`gc/sectionDll.c` 5/95), `world::scene::lens_flare` (`ch/lensflare.c` 5/276), `world::scene::map_model` (`gc/mapDll.c` 12/694), `world::scene::map_sections` (`gc/mapsects.c` 32/1030), `world::scene::props` (`gs/propprop.c` 6/183), `world::scene::sky` (`gc/skyDll.c` 5/312), `world::spatial::cube_grid` (`gc/cubeDll.c` 12/287), `world::spatial::map_sections` (`gc/mapsects.c` 10/424), `world::spatial::prop_search` (`gc/cubesearch.c` 21/446), `world::spatial::prop_search` (`gs/propmarker.c` 3/102), `world::spatial::water` (`gc/water.c` 1/33), `world::spatial::zone_bounds` (`gc/boundDll.c` 31/671), `world::spatial::zone_bounds` (`gs/propsDll.c` 1/101).
- **L8** (16 TU parts, 167 functions, 6611 lines): `paths::find` (`gl/spline/find.c` 5/126), `paths::loader` (`gl/spline/Dll.c` 5/451), `paths::node_events` (`gl/spline/node.c` 2/351), `paths::script` (`gl/spline/cs.c` 6/569), `paths::script` (`gl/spline/funcs.c` 2/150), `paths::spline_follower` (`su/spline.c` 25/458), `paths::timed_spline` (`su/splinet.c` 29/546), `world::props::floater` (`ch/floater.c` 3/102), `world::transit::chuffy` (`ch/uffy.c` 4/155), `world::transit::chuffy` (`ch/uffycont.c` 16/470), `world::transit::chuffy::timetable` (`ch/timetable.c` 11/310), `world::transit::entrances` (`ge/markersDll.c` 1/1397), `world::transit::goto` (`gc/goto.c` 20/258), `world::transit::map_exits` (`gc/sectionskip.c` 8/568), `world::transit::restart` (`su/restart.c` 1/54), `world::triggers::player_control_zone` (`ch/banjoctrl.c` 29/647).
- **L9** (10 TU parts, 108 functions, 4235 lines): `actors::hazards::gas_fog` (`ch/fog.c` 6/315), `combat` (`core2/1EE27C0.c` 6/252), `combat::freeze` (`ch/freezy.c` 11/259), `combat::freeze` (`ch/newfreezy.c` 18/706), `combat::freeze` (`su/freezy.c` 8/120), `combat::hit_table` (`gl/hittableDll.c` 13/1153), `combat::homing` (`su/missilehome.c` 9/145), `physics::bounce` (`ch/bounce.c` 15/602), `physics::deflect` (`su/deflect.c` 14/440), `physics::water_current` (`ch/banjocurrent.c` 8/243).

### 3.3 What a group shares with which other group

The number of functions of the column's group that functions of the
row's group call (generated from the call graph; a name in a table of
initialised data counts as a call). Every one of them is in §5.4.

| calls \ into | S1 | S2 | S3 | S4 | S5 | T1 | T2 | T3 | L1 | L2 | L3 | L4 | L5 | L6 | L7 | L8 | L9 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **S1** | – |  |  |  |  |  |  |  | 3 |  |  |  |  |  |  | 1 |  |
| **S2** | 11 | – |  | 4 |  |  |  |  | 1 |  | 1 |  | 2 |  |  |  |  |
| **S3** | 10 |  | – | 3 |  |  | 2 |  | 3 |  |  |  |  |  |  |  |  |
| **S4** | 11 |  |  | – |  |  |  |  | 1 |  |  |  |  |  |  |  |  |
| **S5** | 8 |  |  |  | – |  | 10 |  | 6 | 1 |  |  |  |  |  |  |  |
| **T1** | 14 |  |  |  |  | – |  |  |  |  |  |  | 1 |  |  |  | 1 |
| **T2** | 15 |  |  |  |  |  | – |  | 4 | 1 |  |  | 19 |  |  |  | 6 |
| **T3** | 16 |  |  |  |  |  |  | – | 2 | 1 |  |  | 17 |  |  |  | 8 |
| **L1** |  |  |  |  | 1 |  |  |  | – | 3 |  |  |  |  | 3 | 35 |  |
| **L2** |  |  |  |  |  |  |  |  | 4 | – |  | 1 | 1 |  | 1 | 1 |  |
| **L3** |  |  |  |  |  |  |  |  | 11 | 1 | – | 5 |  |  |  |  |  |
| **L4** |  |  |  |  |  |  |  |  | 7 | 3 | 25 | – |  |  | 1 | 1 |  |
| **L5** |  |  |  |  |  |  |  |  |  |  |  |  | – |  |  |  |  |
| **L6** |  |  |  |  |  |  |  |  |  |  |  |  | 1 | – |  |  |  |
| **L7** |  |  |  |  |  |  |  |  | 1 | 3 |  | 1 |  | 6 | – | 2 | 3 |
| **L8** |  |  |  |  |  |  |  |  | 1 | 7 |  | 15 |  |  | 8 | – |  |
| **L9** |  |  |  |  |  |  |  |  |  |  |  |  | 2 |  | 2 |  | – |

In words, what this plan fixes for each pair that shares something:

| Groups | What they share | Fixed in |
|---|---|---|
| S1 with S2 to S5, T1 to T3 | the drone state's four hooks, the rest state's five helpers, the death helpers of `ba/sudie`, the hard landing, the walk's speed step | `PlayerStatesWorld` (§5.2) |
| S4 with S2, S3 | the common entry and exit of Kazooie's states, her walk's speed step, her jump and stand decisions | `PlayerStatesWorld` |
| S3 with T2 | Mumbo's session (his swim is S3's) | `TransformationsWorld` |
| S5 with T2 | the clockwork Kazooie: its session, its fuse, its detonation | `TransformationsWorld`, `ClockworkEggFuse` (T1 of §4.2) |
| S3, S5, S1, T1 | the family's memory | `StateMemory` (T11), one variant per owner |
| the states and transformations with L1 | the death camera's height, the dive and fly cameras' hooks, the first-person camera | `CameraWorld` |
| T2, T3 with L1, L2, L5, L9 | the pod's node camera, the cutscene's start, the spell's sparkles, the projectiles' homing | `CameraWorld`, `CutsceneWorld`, `MagicEffect` (T21), `Homing` (T22) |
| S2, T1, T3 with L5 | the smoke puff, the sparkle, the air bubbles, the light fader | `EffectsWorld` |
| L3 with L4 | the zoombox (the menus hold zoomboxes), the dialog's pictures | `Zoombox` (T17), `DialogWorld`, `UiWorld` |
| L3, L4 with L1 | the pod as the dialog's camera | `CameraWorld` |
| L1 with L8 | the spline followers of the pod's node camera (P4-13), the path at a point, the look-at of a warp | `SplineFollower`, `TimedSpline` (T19, T20), `PathWorld`, `CameraWorld` |
| L8 with L2, L4, L7 | the cutscene's director (the path scripts drive it), the option menu and intro text (Chuffy's controls), the prop search and the map's level | `CutsceneWorld`, `OptionMenu` (T18), `UiWorld`, `GridWorld`, `ManagerWorld` |
| L7 with L1, L2, L4, L6, L8, L9 | the world's lifecycle and the map model call the leaves' init, load and free functions: the camera nodes' loader, the cutscene's two steps and the intro's speed, the settings' save, the mesh and vertex effects, the warp lock, the bounce's and the hit table's init | the leaves' root traits (§5.2) |
| L9 with L5, L7 | fire on an actor, a twinkle; the nearest prop | `EffectsWorld`, `GridWorld` |
| L6 with L5 | the sparkle | `EffectsWorld` |

### 3.4 Layers

Under R-reach (4b) and R-player (4c) no unit depends on the porting of
another: a call into another unit is a stub. Three dependencies remain,
and they are the only layers of 4d:

1. **4d-0, the declarations** (one unit, before every group; Q-4d-5):
   the shells of the shared types of §4 (the ten blocks, `StateMemory`
   with its variants' structs, `DroneMemory`, the records T17 to T24) and
   the trait methods of §5.2, in their modules, as this plan's scratch
   crate has them. An owner then completes its type (R-field) without
   another group waiting for it.
2. **Every unit of every group**, in parallel.
3. **`player::states::state_hook`** (S1's last unit): the `match` over
   the 391 states names every family's getter, so it is written when the
   getters exist; until then the concrete `World` answers
   `StateTableWorld::state_hook` from the families ported so far.

A parameterised module that stands for two near copies (§6) is one unit.

### 3.5 What rests on 4c's group plans

4c's group plans do not exist yet. These parts of the cut and of this
plan are checked against them:

- **The ten rows of the state table without a getter** (row 0, the
  terminator, eight between): if a 4c group finds a getter for one in a
  4c module, its state is 4c's and `state_hook` gets an arm that names
  it.
- **The boundary between S5 and `player::abilities::first_person`,
  `eggs::aim`** (4c group 6): seven 4c modules call ten functions of
  `bs/firstp.c` (§5.2, the first person's methods). If group 6 plans a
  part of the first person's state into its blocks, S5's memory layout
  (T14) and those methods change.
- **The lifecycle's steps** (4c §3.4): `_bababykaz_entrypoint_1`, `_2`,
  `_bamum_entrypoint_1` to `_3` are steps that T2 ports; a change of
  `LifecycleStep` by group 2 changes nothing in the cut.
- **The methods of the blocks** (4c §5.4.1) that 4d's states call: this
  plan names none of them again. A method that a 4c group renames or
  moves to a trait changes the bounds of 4d's states, not the cut.
- **`ba/statemem`, `ba/dronemem`** (4c group 3): if group 3 keeps their
  four functions as entry points with a size argument, the families call
  them with the variant instead (§4.3); the enum does not change.
- **Further calls of 4c into the states** that its groups find are added
  to `PlayerStatesWorld` or `TransformationsWorld` by R-up; they do not
  move a state between groups.
- **The sizes:** a group whose 4c callers turn out to pull a family into
  4c (none found) would shrink; S2 (6,644 lines) and L1 (7,166) are the
  two closest to the upper bound and would be the first to split: S2 at
  the crouch cluster (1,161 lines), L1 at `camera::pod` (3,081 lines).

## 4. Patterns and types (ids T…)

All declarations of this section are in `workers/p4d/scratch/src/`
(`blocks.rs`, `memory.rs`, `objects.rs`; compiled, embedded below as
compiled). "Owner" is the group whose unit declares and ports the item;
the other groups, 4a to 4c and wave 5 use it and may not declare a
second one.

### 4.1 The state family's pattern — fixed

What the original keeps (from `bs/turn.c`, `bs/rest.c`, `bs/bee.c`,
`bs/drone.c`, read in full, and the getters of every family's TU):

- **A state is a getter and up to four functions.** The getter takes a
  script number and hands out an entry of a table of four function
  addresses in the TU's data: exit, enter, update, interrupt, in this
  order. An entry may be NULL, a function of the family, a function of
  another family (the drone's interrupt hook) or one of 4c's three
  default answers (`func_80099B94`, `func_8009AB78`, `func_80099AA8`).
- **A family that shares a set-up has a session:** one function that
  every enter hook of the family calls first and that does its work
  unless the previous state is of the family's class, one that every
  exit hook calls last unless the next state is of the class, sometimes
  one that every update hook calls (`bsbee_entrypoint_1`, `_0`, `_2`;
  the class tests are 4c's `func_8009E77C` and `func_8009E74C`).
- **A state keeps its own words in the seven scratch words of the
  player** (+0x15C to +0x177: the turn state's frame counter and its
  speed at entry) and a family keeps a larger record in the memory it
  allocates at the session's start (§4.3).
- **A family wraps a shared state** by calling the shared state's hook
  functions from its own hooks (the drone state, the rest state) and
  adding its session around them.

In Rust (compiled in `pattern.rs`, cases 1 to 4; §5.3):

| Part | Form | Fixed |
|---|---|---|
| a hook | `pub fn <state>_<script><W: <Family>Bounds>(world: &mut W, player: PlayerSlot)`, the signature of `StateHook<W>`; `<script>` is `enter`, `update`, `exit`, `interrupt` | the signature, the suffixes |
| the getter | `pub fn <state>_hook<W: <Family>Bounds>(script: StateScript) -> Option<StateHook<W>>`: a `match` over the four scripts that names the functions (R-hook: the table of the TU's data is this `match`, not copied data); a NULL entry is `None`. It is a ported function with the getter's `doc(alias)` | the name's form, the signature |
| an entry that is another module's function | a thin hook of the family that calls the service method (`world.drone_interrupt(player)`, `world.answer_interrupt(player)`), so that every arm names a function of the family's module and the bounds stay the family's. The thin hook has no original; it is documented as "the table's entry `<original>`" | the form |
| the bounds | one bundle per family, `<Family>Bounds`: a trait with a blanket implementation over `PlayersState` and the service traits the family calls (4a group 1's form; 4c §6.4), private to the family's module tree | the name's form |
| the session | `pub fn enter_<family>_session`, `leave_<family>_session`, `update_<family>_session`, each with the hook's signature; the class test is 4c's `StateMachine::previous_is` / `next_is` with the class constant group 3 of 4c declares; a session over a state trait (the trot's, the claw clamber's, the carry's) uses 4c-3's `previous_has` / `next_has` with `StateTraits` (P2-119) | the names' form |
| the state's own words | named views of `StateScratch` in the family's module: `fn <state>_<word>(scratch: &StateScratch) -> T` and `fn <state>_<word>_mut(scratch: &mut StateScratch) -> &mut T` [O3: the words stay raw, a change of state leaves them]. A word that a second family or the core reads is a method of `PlayerStatesWorld` (`jump_scratch_word`) | the form |
| the family's memory | a variant of `StateMemory` (§4.3), made by the session's start, dropped by its end | §4.3 |
| a wrapped shared state | the family's hooks call `PlayerStatesWorld::drone_enter`, `drone_update`, `drone_exit`, `drone_interrupt`, or `enter_rest`, `update_rest`, `leave_rest`, `state_after_rest`, and add the session; never a borrow of the shared state's data | the methods (§5.2) |
| the end of a hook | at most one `StateMachineWorld::set_state` with the next state or `NONE`, as the original's single call at the end; a decision function that hands back the next state (`crouch_next_state`, `stand_next_state`) returns `PlayerStateId` | 4c §6.4 |
| the module | one module per mapping module (`player::states::turn`, `transformations::bee::states::ground`); where the mapping gives a TU's states a module each (`swim_underwater::…`, `mumbo::states::…`, `washing_machine::states::…`), the group planner may plan them as one unit | – |

**`player::states::state_hook`** (group S1, the last unit; case 4):

```
pub fn state_hook<W: AllStateBounds>(state: PlayerStateId, script: StateScript) -> Option<StateHook<W>>
```

One arm per row of the state table that has a getter (391), in the
table's order, each calling the state's getter with the script; a row
without a getter and any other id answer `None`. It is the getter column
of `D_80117F30` as code (4c §6.1): which row names which getter is taken
from `core2/1E76360.c`, the ids are the constants of 4c's group 3. The
concrete `World` forwards `StateTableWorld::state_hook` to it;
`AllStateBounds` is the bundle of every family's bundle and is named
nowhere else.

**The drone's modes** (`bs/drone.c` and the twelve mode TUs, all S1's):
the table of sixteen entries (a mode and four functions) is an enum's
conversion from 4c's `DroneMode` to the mode's hooks (R-hook), in
`player::states::drone`; the four entry points look the wanted mode up
(`Drone`'s method of 4c) and call its hook; a mode the table lacks is
entry 0, as in the original. The modes are not states: they have no row
and no getter.

**The families' ROM tables** (P1-03): the initialised tables of the
state overlays (S1's stand, sparkle, ledge and climb tables, S3's tread
animations, S4's `SoloStateTables`, S5's `FirstPersonTables`) are one
block, `StateTables` (S1's `drone.md` T11), owned by the root
`actors::player::states`, loaded by `bt_game`'s loader from the ROM and
read through `StateTablesWorld`, one field per family (S4's `solo` (P)).
No family keeps a table of its own, and 4c-1's `Players` holds none.

### 4.2 The transformation's pattern and its blocks — fixed (T1 to T10)

A transformation is up to three things in the mapping: one or two blocks
of the player (`ba/…`), its states (`bs/…`) and actors it spawns
(`ch/…`: the stinger, the torpedo, the laundry, the coin, the wand glow,
the heal spell, the golden statue). In Rust:

| Part | Form |
|---|---|
| the block | a plain struct, the field of `Player<W>` that 4c §3.2 names; declared in the transformation's module, completed by its owner. Its size function is dropped (D-20) |
| a function of the block that touches only the block | a **block method** (level 1 of R-player): `BeeForm::set_sting`. A block's update that needs the frame time takes it as a value (`BeeForm::update(frame_time)`), so that it stays a method |
| a function that touches other blocks of the player and nothing else | a **player method** (level 2), in an `impl<W> Player<W>` block of the transformation's module: `lock_clockwork_input`, `unlock_clockwork_input`, `request_clockwork_detonation` |
| a function that needs the world (a sound, a particle, a deferred spawn, the map's options) | a **world function** `fn name<W: …>(world: &mut W, player: PlayerSlot, …)`; another group or the core calls it as a method of `TransformationsWorld` (§5.2) |
| a function a deferred call or an actor calls back with the slot (`_babee_entrypoint_1`, `_bawasher_entrypoint_6`, `_bawandglow_entrypoint_2`, `_bawandglow_entrypoint_1`) | a world function with the hook's signature of the queue or the actor (R-hook; 4a's `DeferredCalls`), stored as a `fn` value |
| the block's init, free and update that the lifecycle's lists call | steps (4c §3.4): `_bababykaz_entrypoint_2` and `_bamum_entrypoint_2` in the init, `_bababykaz_entrypoint_1` and `_bamum_entrypoint_1` in the free, `_bamum_entrypoint_3` in the update. The other eight blocks are set up by their family's session |
| the states | as §4.1; the family's class is the transformation's |
| the actors | actor kinds in stage F's form (`ActorInfo<W>`), planned by the transformation's group as 4c's group 6 plans the eggs |

The ten blocks. The fields are the owner's to name; what is listed was
found in the headers and the block's TU, and a `unknown_<offset>` is a
placeholder (L1). Only `ClockworkEggFuse` and `SnowballForm` are read
outside their group.

| Id | Field of `Player<W>`: type | Original (offset, bytes) | Owner | Used by |
|---|---|---|---|---|
| T1 | `egg_fuse: ClockworkEggFuse` | `BaBabyKaz` (+0x10, 8) | T2 | S5 (`detonation`, `launcher`, `whole_seconds_left`), 4c group 1 (`set_launcher`), the lifecycle |
| T2 | `bee: BeeForm` | `BaBee` (+0x1C, 0x20) | T2 | – |
| T3 | `buzz: BeeBuzz` | `BaBuzz` (+0x34, 0x18) | T2 | – |
| T4 | `mumbo: MumboForm` | +0xD0, 8 | T2 | the lifecycle |
| T5 | `pulse: DetonatorPulse` | +0xE8, 0xC | T1 | – |
| T6 | `snowball: SnowballForm` | +0x110, 0x30 | T1 | 4c groups 1, 2, 5 (`TransformationsWorld::snowball_scale`) |
| T7 | `submarine: SubmarineForm` | +0x130, 0x6C | T3 | – |
| T8 | `van: VanForm` | `BaVan` (+0x144, 0x18) | T1 | – |
| T9 | `wand_glow: WandGlow` | `BaWandGlow` (+0x148, 0x14) | T2 | – |
| T10 | `washer: WasherForm` | `BaWasher` (+0x14C, 0x34) | T1 | – |

Catalogue entries (`mapping/types.toml`): each block gets its Rust type
with the origin `PlayerState +<offset>` and the alias of the original's
struct where the header names one; the owner writes the fragment.

```rust
//! §4.2 of the interface plan 4d: the ten blocks of `Player<W>` that the
//! transformations own (4c §3.2, the rows marked 4d). The type names are 4c's.
//! A field named `unknown_<offset>` is a placeholder its owner names (L1).

use bt_core::math::vec3::Vec3;
use bt_audio::sfx::SourceId;
use bt_game_core::actors::framework::markers::MarkerId;
use crate::owners::TorpedoBurst; // T3's type (P2-124)

/// T1. +0x10, `BaBabyKaz` (8 bytes, `ba/bykaz.c`): the clockwork Kazooie egg.
/// Owner: group T2. Read by S5 (first person) and by 4c through the methods below.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClockworkEggFuse {
    /// +0x00: stored by `_bababykaz_entrypoint_10` (the low byte of its `int`), handed out by entry point 4 [O1: a number, not a flag].
    pub unknown_00: u8,
    /// +0x01: stored by `_bababykaz_entrypoint_7` (0 or 1 from every caller found), handed out by entry point 3 as a number [O1].
    pub unknown_01: u8,
    /// +0x04: the seconds left on the fuse.
    pub seconds_left: f32,
}

impl ClockworkEggFuse {
    /// `_bababykaz_entrypoint_3`. The byte +0x01 as it is.
    pub fn detonation(&self) -> i32 { todo!() }
    /// `_bababykaz_entrypoint_4`. The byte +0x00 as it is.
    pub fn launcher(&self) -> i32 { todo!() }
    /// `_bababykaz_entrypoint_7`. Stores the low byte of `value` at +0x01.
    pub fn set_detonation(&mut self, value: i32) { todo!() }
    /// `_bababykaz_entrypoint_10`. Stores the low byte of `value` at +0x00.
    pub fn set_launcher(&mut self, value: i32) { todo!() }
    /// `_bababykaz_entrypoint_12`. The seconds left, truncated to an integer [stop point: the conversion].
    pub fn whole_seconds_left(&self) -> i32 { todo!() }
}

/// One entry of the bee's sting settings (0xC bytes of `BaBee`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StingSettings {
    pub speed: f32,    // +0x00
    pub cooldown: f32, // +0x04
    pub range: f32,    // +0x08
}

/// T2. +0x1C, `BaBee` (0x20 bytes, `ba/bee.c`): the bee's sting. Owner: group T2; no other user.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BeeForm {
    /// +0x00: a stack of two settings; `index` is the one in force.
    pub settings: [StingSettings; 2],
    /// +0x18: the seconds until the next sting.
    pub cooldown: f32,
    /// +0x1C: entry points 5 and 6 count it down and up without a test (wraps as the original's byte).
    pub index: u8,
}

/// T3. +0x34, `BaBuzz` (0x18 bytes, `ba/buzz.c`): the bee's wing sound. Owner: group T2; no other user.
#[derive(Clone, Debug, PartialEq)]
pub struct BeeBuzz {
    /// +0x00: the sound source (`bt_audio::sfx`'s id; 0 is none, as the lower crate has it).
    pub source: SourceId,
    pub pitch: f32,         // +0x04
    pub volume: i32,        // +0x08
    pub target_pitch: f32,  // +0x0C
    pub target_volume: i32, // +0x10
    pub time: f32,          // +0x14
}

/// T4. +0xD0 (8 bytes, `ba/mum.c`): Mumbo's wand sparkles. Owner: group T2; no other user.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MumboForm {
    pub unknown_00: u32, // +0x00: no access found in `ba/mum.c`
    /// +0x04: 0.0 is off (the test of the update).
    pub intensity: f32,
}

/// T5. +0xE8 (0xC bytes, `ba/pulse.c`): the detonator's pulse. Owner: group T1; no other user.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DetonatorPulse {
    /// +0x00 [O1: a `bool`; the three writers store 0 or 1 and the one reader tests it].
    pub descending: bool,
    pub period: f32, // +0x04
    pub value: f32,  // +0x08
}

/// T6. +0x110 (0x30 bytes, `ba/snowll.c`): the snowball. Owner: group T1 (the fields are
/// T1's names, P2-122). 4c reads `scale` (through `TransformationsWorld::snowball_scale`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SnowballForm {
    pub rolled_distance: f32, // +0x00
    pub melt_timer: f32,      // +0x04
    pub roll_angle: f32,      // +0x08
    pub roll_speed: f32,      // +0x0C
    pub settle_speed: f32,    // +0x10
    pub roll_state: u8,       // +0x14 (T1's `RollState` byte)
    pub size_time: f32,       // +0x18
    /// +0x1C: the size factor (`_basnowball_entrypoint_4`).
    pub scale: f32,
    pub from_scale: f32,      // +0x20
    pub to_scale: f32,        // +0x24
    pub size_mode: u8,        // +0x28 (T1's `SizeMode` byte)
    pub boost_requested: bool,// +0x2C [O1]
    pub boost_mode: u8,       // +0x2D (T1's `BoostMode` byte)
}

/// T7. +0x130 (0x6C bytes, `ba/sub.c`): the submarine. Owner: group T3; no other user.
/// The fields are T3's §4 (P2-124).
#[derive(Clone, Debug, PartialEq)]
pub struct SubmarineForm {
    pub boost_speed: f32,       // +0x00
    pub boost_left: f32,        // +0x04
    pub boost_duration: f32,    // +0x08
    pub engine_source: SourceId,// +0x0C
    pub engine_pitch: f32,      // +0x10
    pub fin_angle: f32,         // +0x14
    pub fin_target: f32,        // +0x18
    pub ping_cooldown: f32,     // +0x1C
    pub propeller_angle: f32,   // +0x20
    pub propeller_speed: f32,   // +0x24
    pub torpedo_count: i32,     // +0x28
    /// +0x2C: the torpedoes alive [O4].
    pub torpedoes: [Option<MarkerId>; 10],
    pub burst_timer: f32,       // +0x54
    pub queue_window: f32,      // +0x58
    pub shots_left: u8,         // +0x5C
    pub burst_state: TorpedoBurst, // +0x5D (T3's type)
    pub queued: u8,             // +0x5E
    pub burst_size: u8,         // +0x5F
    pub burst_delay: f32,       // +0x60
    pub shot_interval: f32,     // +0x64
    pub torpedo_speed: f32,     // +0x68
}

/// T8. +0x144, `BaVan` (0x18 bytes, `ba/van.c`): the van's wheels and engine. Owner: group T1; no other user.
#[derive(Clone, Debug, PartialEq)]
pub struct VanForm {
    pub steer: f32,          // +0x00
    pub target_steer: f32,   // +0x04
    pub wheel_angle: f32,    // +0x08
    pub wheel_speed: f32,    // +0x0C
    /// +0x10: the engine's sound source [O4: 0 is none] (P2-122).
    pub engine_source: Option<SourceId>,
    pub engine_pitch: f32,   // +0x14
}

/// T9. +0x148, `BaWandGlow` (0x14 bytes, `ba/wandglow.c`): the glow at Mumbo's wand. Owner: group T2; no other user.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WandGlow {
    pub position: Vec3, // +0x00
    /// +0x0C: the glow actor [O4: one test, NULL; O14: the marker, not a pointer].
    pub glow: Option<MarkerId>,
    /// +0x10 [O1: a `bool`; the writers store 0 or 1, the one reader tests it].
    pub wanted: bool,
}

/// T10. +0x14C, `BaWasher` (0x34 bytes, `ba/washer.c`): the washing machine. Owner: group T1; no other user.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WasherForm {
    pub lean: f32,        // +0x00
    pub target_lean: f32, // +0x04
    pub foot_angle: f32,  // +0x08
    pub foot_speed: f32,  // +0x0C
    /// +0x10, +0x1C, +0x28: the three vectors of the shot that waits for its deferred spawn.
    pub shot_from: Vec3,
    pub shot_to: Vec3,
    pub shot_velocity: Vec3,
}
```

**Moved (P4-27):** T1 declares five of these blocks in its unit
modules (`DetonatorPulse`, `VanForm`, `VanMemory`, `WasherForm`,
`SnowballForm`). The interface's crate re-exports them from there, or
drops its own declarations when the units are ported; a block is never
declared twice.

`WandGlow::glow` is planned as a marker; the original keeps what
`_chwandglow_entrypoint_0` returns, and T2 confirms whether that is the
glow's marker or its actor (then the field is the actor's marker all the
same: O14).

### 4.3 The family's memory and the drone's — fixed (T11 to T16)

The original (`ba/statemem.c`, `ba/dronemem.c`; 4c group 3 ports the
eight functions): a pointer in the player's header (+0x188, +0x18C)
that a family sets to a heap block of a size it chooses and clears when
it frees the block. Five places allocate a state memory and one a drone
memory:

| Allocated by | Bytes | Freed by | Variant | Owner |
|---|---|---|---|---|
| `bs/bfly.c`, the flight's session start | 0x20 | its session's end | `StateMemory::Flight` | S3 |
| `bs/kaz/fly.c`, the same for Kazooie | 0x20 | its session's end | `StateMemory::Flight` | S3 |
| `bs/drone/vanish.c`, the vanish mode's enter | 0x1C | the mode's exit | `StateMemory::Vanish` | S1 |
| `bs/firstp.c`, the first person's session start | 0x2A8 | its session's end | `StateMemory::FirstPerson` | S5 |
| `bs/van.c`, the van's session start | 0x14 | its session's end | `StateMemory::Van` | T1 |
| `bs/drone/xform.c`, the transform mode's enter | 0x34 | the mode's exit | `DroneMemory` | S1 |

- **`StateMemory` is an enum with four variants** (Q-4c-6), declared in
  `actors/player/states/memory.rs` with the four structs' shells (unit
  4d-0); each struct is completed by its owner. The two flight families
  share a variant: same size, both S3's; S3 confirms that the layouts
  agree or raises a question.
- **`DroneMemory` is a struct**, not an enum: one mode allocates one.
- **Allocation is an assignment**, `player.state_memory =
  Some(StateMemory::Flight(FlightMemory::default()))`, freeing is `=
  None`; the size argument disappears (D-20). 4c's `ba/statemem` and
  `ba/dronemem` functions keep their entry points for the oracle; a
  family does not call them (§3.5).
- **A reader takes the family's view** (`StateMemory::flight_mut`),
  which panics on another variant, where the original would read the
  block as its own layout. Every reader found runs inside the session
  that made the block; the specifications of functions that read a
  memory give the player the family's variant (Q-4d-7, an O5 narrowing).
- **The variants hold no pointer.** The emitters of the vanish and the
  transform mode are particle emitters of `bt_render::particles`, held
  as the port's `EmitterId` (O14); the sound sources of `BeeBuzz` and
  `VanForm` are `bt_audio::sfx`'s `SourceId`.
- A family that finds it needs a memory this table lacks raises a
  question against this section; it does not add a variant on its own.

```rust
//! §4.3 of the interface plan 4d: the state family's memory (+0x188 of the
//! player, `ba/statemem`) and the drone's (+0x18C, `ba/dronemem`). 4c holds
//! them as `Option<StateMemory>` and `Option<DroneMemory>` (Q-4c-6).

use crate::c4::types::PlayerSlot;
use bt_core::math::vec3::Vec3;
use bt_render::particles::manager::EmitterId;
use bt_game_core::actors::framework::markers::MarkerId;
use crate::owners::VanishPhase; // S1's type (P2-118)

/// T11. What a state family keeps in the block it allocates (`_bastatemem_entrypoint_0`)
/// [O2: closed; five allocations in the whole game, four layouts]. One variant per layout;
/// the variant's struct is its owner's.
#[derive(Clone, Debug, PartialEq)]
pub enum StateMemory {
    /// 0x20 bytes: `bs/bfly.c` and `bs/kaz/fly.c` (class 9). Owner: group S3.
    Flight(FlightMemory),
    /// 0x1C bytes: the drone mode `bs/drone/vanish.c`. Owner: group S1.
    Vanish(VanishMemory),
    /// 0x2A8 bytes: `bs/firstp.c` (class 5). Owner: group S5. Boxed for its size.
    FirstPerson(Box<FirstPersonMemory>),
    /// 0x14 bytes: `bs/van.c` (class 13). Owner: group T1.
    Van(VanMemory),
}

impl StateMemory {
    /// The family's view. Each panics on another variant: the original reads the
    /// block as its own layout whatever it holds [A: every reader runs inside the
    /// session that allocated the block; the owner states the evidence].
    pub fn flight(&self) -> &FlightMemory { todo!() }
    pub fn flight_mut(&mut self) -> &mut FlightMemory { todo!() }
    pub fn vanish(&self) -> &VanishMemory { todo!() }
    pub fn vanish_mut(&mut self) -> &mut VanishMemory { todo!() }
    pub fn first_person(&self) -> &FirstPersonMemory { todo!() }
    pub fn first_person_mut(&mut self) -> &mut FirstPersonMemory { todo!() }
    pub fn van(&self) -> &VanMemory { todo!() }
    pub fn van_mut(&mut self) -> &mut VanMemory { todo!() }
}

/// T12. The flight families' memory (0x20 bytes). The fields are group S3's (`fly.md` T1);
/// +0x1D to +0x1F are padding (O10).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlightMemory {
    /// +0x00: two views (O3), the beak bomb's cooldown and the recovery hover's time.
    pub countdown: f32,
    pub dive_start: Vec3,     // +0x04
    pub dive_direction: Vec3, // +0x10
    pub flap_queued: u8,      // +0x1C (O1: writers store 0 and 1)
}

/// T13. The vanish mode's memory (0x1C bytes). The fields are group S1's names (P2-118);
/// +0x14 is touched by nobody and has no field (O10).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VanishMemory {
    /// +0x00, +0x04: two particle emitters (`func_800B53A4`'s result).
    pub emitters: [Option<EmitterId>; 2],
    pub sparkle_time: f32,      // +0x08
    pub sparkle_speed: f32,     // +0x0C
    pub sparkle_countdown: f32, // +0x10
    pub phase: VanishPhase,     // +0x18 (S1's type)
}

/// T14. The first person's memory (0x2A8 bytes). The fields are group S5's; other groups
/// read none of them. Found so far: the link between a player and its clockwork Kazooie
/// at +0x64 and +0x68 (P2-120), the movement's mode at +0x19C.
#[derive(Clone, Debug, PartialEq)]
pub struct FirstPersonMemory {
    pub unknown_000: [u8; 0x64],
    pub clockwork_child: PlayerSlot, // +0x64 (`_bsfirstp_entrypoint_28`)
    pub clockwork_owner: PlayerSlot, // +0x68
    pub unknown_06c: [u8; 0x130],
    pub movement_mode: i32,       // +0x19C
    pub unknown_1a0: [u8; 0x108],
}

/// T15. The van's memory (0x14 bytes). The fields are group T1's names (P2-122).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VanMemory {
    /// +0x00: the coin box that asked [O4, O14].
    pub coin_box: Option<MarkerId>,
    pub target: Vec3,    // +0x04
    pub coins_left: i32, // +0x10
}

/// T16. The drone's memory (0x34 bytes): only the mode `bs/drone/xform.c` (the change of
/// transformation) allocates one, so it is a struct, not an enum. Owner: group S1.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DroneMemory {
    /// +0x00, +0x04: two particle emitters.
    pub emitters: [Option<EmitterId>; 2],
    pub spiral_time: f32,     // +0x08
    pub spiral_speed: f32,    // +0x0C (P2-118)
    pub spiral_countdown: f32,// +0x10
    pub sparkle_size: f32,    // +0x14 (P2-118)
    pub spiral_radius: f32,   // +0x18
    pub spiral_active: bool,  // +0x1C [O1] (P2-118)
    pub elapsed: f32,         // +0x20
    pub scale: f32,           // +0x24
    pub wobble: f32,          // +0x28
    pub start_height: f32,    // +0x2C
    pub target_transformation: u8, // +0x30 (`func_800A33F8`'s result; P2-118)
    /// +0x31: the transformation when the mode began (`func_800A3274`).
    pub from_transformation: u8,
    pub phase: i8,            // +0x32: the phase that runs (P2-118; S1 types it)
}
```

### 4.4 The libraries' records — fixed (T17 to T24: names, owners, the methods listed)

Eight records of 4d's libraries are held or passed by a second group,
the core or wave 5 (R-object, §5.1). The record's fields are its
owner's; fixed here are the type's name, who holds it, and the methods
another 4d group or the core calls (wave 5's further calls are added by
R-up).

| Id | Type | Original | Owner | Held by | Rule |
|---|---|---|---|---|---|
| T17 | `Zoombox` | the 0x1F8 bytes `_gczoombox_entrypoint_5` allocates | L3 | the dialog (4b), `OptionMenu` and the pause menu (L4), the session, kinds | O4 for the holder's `Option`; the option bits by R-bit |
| T18 | `OptionMenu` | the 0x260 bytes of `gc/newoption.c` in an extra data block of an actor | L4 | Chuffy's controls (L8), the cheats' menu (L4), the session, kinds | Q-4d-2 for where the record lives |
| T19 | `SplineFollower` | the block of `su/spline.c` (0x8C bytes and channels) | L8 | the camera's spline mode (L1), kinds | D-20: the channels are owned `Vec`s, the offsets go |
| T20 | `TimedSpline` | the block of `su/splinet.c` (0x5C bytes and keys) | L8 | the camera's spline mode (L1), kinds | as T19 |
| T21 | `MagicEffect` | the block of `su/mumbofx.c` (0x64 bytes and sparkles of 0x2C) in an extra data block of an actor | L5 | the heal spell (T2), the golden statue and the stony's spells (T3), kinds | Q-4d-2 |
| T22 | `Homing` | the 0x14 bytes of `su/missilehome.c` (P2-117) inside a projectile's state | L9 | the stinger (T2), the torpedo (T3), the eggs (4c group 6) | 4a §4.6: embedded in the kind's state; O1 for the two switches |
| T23 | `StepSounds<W>` | the 0x28 bytes `_fxstep_entrypoint_1` allocates | L5 | the player's `Footsteps` block (4c group 5) | R-hook: two functions of the holder; the block becomes `Footsteps<W>` (§5.2.3) |
| T24 | `HitMatch(pub i32)` | the result of `_glhittableDll_entrypoint_4` | L9 | 4c groups 4 and 6, `subsystems::combat`, kinds | O4: two sentinels with different meanings, so a typed id |

Further records that only their own group and its root use
(`VertexEffects` of `vp/module.c`, held by the scene's map model; the
cutscene director's block; the save slots) are declared by their group;
`VertexEffects` is named in `MeshFxWorld` (§5.2) because the holder is
L7.

Types that exist and are used, not declared again (grepped the crates,
the 4a to 4c plans and their scratch crates): `PlayerSlot`,
`PlayerStateId`, `StateClass`, `StateScript`, `StateHook<W>`,
`StateScratch`, `TransformationId`, `PlayerFlagId`, `DroneMode`,
`InterruptId` (4c); `MapId`, `LevelId`, `GameFlag`, `CameraRef`,
`NodePropRef`, `CubeRef`, `ModelSectionRef`, `DialogId`, `SurfaceFlags`,
`TriangleHit`, `DialogHooks<W>` (4b); `ActorIndex`, `MarkerId`,
`Message`, `HandlersRef`, `KindRef`, `MarkerHandlers<W>` (stage F and
4a §15); `Vec3`, `IntVec3`, `ShortVec3`, `Rng` (`bt_core::math`);
`bt_assets::level::stream::Reader` (the map file's reader);
`bt_render::gfx::display_list::DisplayList`. `mapping/types.toml` was
grepped for `Zoombox`, `OptionMenu`, `Spline`, `Homing`, `StateMemory`
and the blocks' names: 4c's names for the blocks are taken; the others
get their entries in the owners' fragments.

```rust
//! §4.4 of the interface plan 4d: the records of 4d's libraries that a second
//! group, the core or wave 5 holds or passes (R-object), with the methods a
//! second 4d group or the core calls. Fields are the owner's unless listed.
//! `(P)`: a name that rests on an offset or a caller; the owner renames it (L1).

use crate::c4::types::PlayerSlot;
use bt_core::math::vec3::Vec3;
// The owners' types the answers name (L3, L4, L5, L8, 4a, the asset cache).
use crate::owners::{AssetData, IntRgb, KeyFlags, Portrait, TintStrength, TrackedActor, ZoomboxStatus};

// ------------------------------------------------------------------ T17: Zoombox

/// T17. A dialog box with a portrait (`gc/zoombox.c`, 0x1F8 bytes on the heap).
/// Owner: group L3. Held by: the dialog (4b), the option menu and the pause menu
/// (L4), the game select (session), kinds of wave 5. The holder owns it as
/// `Option<Box<Zoombox>>` [O4: every entry point tests the pointer for NULL once].
#[derive(Clone, Debug, PartialEq)]
pub struct Zoombox { pub _fields_of_the_owner: () }

impl Zoombox {
    /// `_gczoombox_entrypoint_3`. The box's status (L3's `ZoomboxStatus`, P3-15).
    pub fn status(&self) -> ZoomboxStatus { todo!() }
    /// `_gczoombox_entrypoint_9`. Asks the box to slide in (bit 0x01 of the option byte +0x177; P3-15).
    pub fn request_slide_in(&mut self) { todo!() }
    /// `_gczoombox_entrypoint_11`. Asks the box to open (bit 0x02 of the option byte +0x177; P3-15).
    pub fn request_open(&mut self) { todo!() }
    /// `_gczoombox_entrypoint_8`. Gives the box one string to show; `false` if strings are set already (bit 0x04) or `text` is none.
    pub fn set_string(&mut self, text: Option<TextRef>) -> bool { todo!() }
    /// `_gczoombox_entrypoint_20`. Sets the wait and the scroll speed, the rate (the reciprocal of `duration`), the open duration and two input switches (L3's names, P3-15).
    pub fn configure(&mut self, duration: f32, wait_frames: i32, scroll_speed: i32, open_duration: f32, accepts_input: bool, menu_input: bool) { todo!() }
    /// `_gczoombox_entrypoint_21`. Lights the box or not (bit 0x04 of the byte +0x1E5; P3-15).
    pub fn set_lit(&mut self, on: bool) { todo!() }
    /// `_gczoombox_entrypoint_23`. Switches the box's sounds (bit 0x08 of the byte +0x1E6; P3-15).
    pub fn set_sounds(&mut self, on: bool) { todo!() }
    /// `_gczoombox_entrypoint_44`. Makes the box translucent or not (bit 0x20 of the byte +0x1E7; P3-15).
    pub fn set_translucent(&mut self, on: bool) { todo!() }
    /// `_gczoombox_entrypoint_26`. Places the box: the horizontal position (mirrored for a box on the right), the scale, the open extent and the font (L3's names, P3-15).
    pub fn place(&mut self, x: i32, scale: f32, open_extent: f32, medium_font: bool) { todo!() }
    /// `_gczoombox_entrypoint_28`. Stores the alpha (+0x1BC).
    pub fn set_alpha(&mut self, alpha: i16) { todo!() }
    /// `_gczoombox_entrypoint_29`. The alpha. (The original answers 0xFF for no box; the holder does.)
    pub fn alpha(&self) -> i16 { todo!() }
    /// `_gczoombox_entrypoint_41`. Sets the rate to the reciprocal of `duration` [stop point: none; a division by 0.0 gives infinity].
    pub fn set_duration(&mut self, duration: f32) { todo!() }
    /// `_gczoombox_entrypoint_40`. Puts the control code for "highlighted" at the start of the text lines, or takes it away.
    pub fn set_highlighted(&mut self, on: bool) { todo!() }
    /// `_gczoombox_entrypoint_32`. Clears the text and the option bits of an open box; `false` for a closed one (was `DialogWorld::clear_zoombox`; P3-15).
    pub fn clear(&mut self) -> bool { todo!() }
    /// `_gczoombox_entrypoint_38`. Stores the box's height (+0x1B0) and applies it (was `DialogWorld::set_zoombox_word_1b0`; P3-15).
    pub fn set_y(&mut self, y: i32) { todo!() }
    /// `_gczoombox_entrypoint_42`. Stores the open duration (was `DialogWorld::set_zoombox_value`; P3-15).
    pub fn set_open_duration(&mut self, duration: f32) { todo!() }
}

/// A string of the game's text tables as a zoombox takes it (the original's `char *`
/// into a loaded text asset or a holder's text buffer) [O14]: the shared block and the
/// offset of the first byte (L3's form, P2-107). Equal when the block is the same and the
/// offset too (the original's pointer comparison).
#[derive(Clone, Debug)]
pub struct TextRef {
    pub block: AssetData,
    pub offset: usize,
}

// --------------------------------------------------------------- T18: OptionMenu

/// T18. A menu of options, each a zoombox (`gc/newoption.c`, 0x260 bytes in an extra
/// data block of the actor that shows it). Owner: group L4. Held by: Chuffy's
/// controls (L8), the game select (session), kinds of wave 5.
#[derive(Clone, Debug, PartialEq)]
pub struct OptionMenu { pub _fields_of_the_owner: () }

impl OptionMenu {
    /// `_gcnewoption_entrypoint_8`. Stores the number of options shown (+0x02, as it comes; P2-109).
    pub fn set_visible_count(&mut self, count: i16) { todo!() }
    /// `_gcnewoption_entrypoint_9`. Stores the number of options (+0x04, as it comes; P2-109).
    pub fn set_option_count(&mut self, count: i16) { todo!() }
    /// `_gcnewoption_entrypoint_10`. Stores the low three bits of the byte +0x1C (P: the mode).
    pub fn set_mode(&mut self, mode: u32) { todo!() }
    /// `_gcnewoption_entrypoint_11`. Starts the menu: the state (+0x00) becomes 1.
    pub fn start(&mut self) { todo!() }
    /// `_gcnewoption_entrypoint_12`. Stores an option's text (+0xEC, a halfword per option; P2-109).
    pub fn set_option_text(&mut self, index: usize, text: i16) { todo!() }
    /// `_gcnewoption_entrypoint_14`. Stores the title's text cycle: the text, the first and the last, and the period (+0x26 to +0x30; P2-109).
    pub fn set_title_cycle(&mut self, text: i16, first: i16, last: i16, period: f32) { todo!() }
    /// `_gcnewoption_entrypoint_31`. Stores an option's portrait (+0x1DC, a halfword per option; P2-109).
    pub fn set_option_portrait(&mut self, index: usize, portrait: Portrait) { todo!() }
    /// `_gcnewoption_entrypoint_40`. Stores the option boxes' layout: position, spacing, scale and open extent (P3-16; not `set_colours`).
    pub fn set_box_layout(&mut self, x: i32, y: i32, spacing: i32, scale: f32, open_extent: f32) { todo!() }
    /// `_gcnewoption_entrypoint_42`. Stores the delay before the menu opens (+0x18; P2-109).
    pub fn set_open_delay(&mut self, delay: f32) { todo!() }
}

// ------------------------------------------------------- T19, T20: spline followers

/// T19. A follower of a spline with its own key data (`su/spline.c`: a header of 0x8C
/// bytes and the channels behind it). Owner: group L8. Held by: the pod's node camera
/// (L1, P4-13), kinds of wave 5. The channels are owned `Vec`s; the offsets disappear.
#[derive(Clone, Debug, PartialEq)]
pub struct SplineFollower { pub _fields_of_the_owner: () }

impl SplineFollower {
    /// `_suspline_entrypoint_19`, `_18`. A follower for `count` points with the given numbers of vector and scalar channels, the path's and the speed's channel (entry point 18 is the size of the block, dropped with it: D-20) (P2-114).
    pub fn new(count: i32, vector_channels: i32, scalar_channels: i32, path_channel: i32, speed_channel: i32) -> SplineFollower { todo!() }
    /// `_suspline_entrypoint_0`. Marks a key as a cut key or not (the bit set +0x7E; P2-114).
    pub fn set_cut_key(&mut self, key: i32, on: bool) { todo!() }
    /// `_suspline_entrypoint_1`. Whether the progress has reached the end (0.99).
    pub fn is_finished(&self) -> bool { todo!() }
    /// `_suspline_entrypoint_2`. Whether `mark` lies between the previous and the current progress (+0x5C, +0x58) (P2-114).
    pub fn passed(&self, mark: f32) -> bool { todo!() }
    /// `_suspline_entrypoint_3`. The sample of vector channel `channel` (every caller passes the record as the array; P2-114) [O6: returned].
    pub fn vector_sample(&self, channel: i32) -> Vec3 { todo!() }
    /// `_suspline_entrypoint_10`. The points of vector channel `channel` (the original hands out the address).
    pub fn vector_channel(&self, channel: i32) -> &[Vec3] { todo!() }
    pub fn vector_channel_mut(&mut self, channel: i32) -> &mut [Vec3] { todo!() }
    /// `_suspline_entrypoint_11`. The keys of scalar channel `channel`.
    pub fn scalar_channel(&self, channel: i32) -> &[f32] { todo!() }
    pub fn scalar_channel_mut(&mut self, channel: i32) -> &mut [f32] { todo!() }
    /// `_suspline_entrypoint_4`. The sampled scalar of a channel (+0x30).
    pub fn scalar(&self, channel: i32) -> f32 { todo!() }
    /// `_suspline_entrypoint_5`. Stores the position (+0x3C).
    pub fn set_position(&mut self, position: &Vec3) { todo!() }
    /// `_suspline_entrypoint_6`. The progress (+0x58).
    pub fn progress(&self) -> f32 { todo!() }
    /// `_suspline_entrypoint_7`. Whether the follower jumped at a cut key (the byte +0x8B as it is; P2-114).
    pub fn cut_jumped(&self) -> u8 { todo!() }
    /// `_suspline_entrypoint_8`. Stores the progress (R-up, wave 5; P2-114).
    pub fn set_progress(&mut self, progress: f32) { todo!() }
    /// `_suspline_entrypoint_9`. Stores the previous progress (+0x5C).
    pub fn set_previous_progress(&mut self, value: f32) { todo!() }
    /// `_suspline_entrypoint_13`. Samples the current scalar channel into the speed (+0x60) and scales it by `frame_time` into the step (+0x64).
    pub fn sample_speed(&mut self, frame_time: f32) { todo!() }
    /// `_suspline_entrypoint_14`. Advances the progress by the step along the spline.
    pub fn advance(&mut self) { todo!() }
    /// `_suspline_entrypoint_15`. The same by `step` (R-up, wave 5; P2-114).
    pub fn advance_by(&mut self, step: f32) { todo!() }
    /// `_suspline_entrypoint_16`. Corrects the speed scale so that the follower moves at a constant speed.
    pub fn correct_speed(&mut self) { todo!() }
    /// `_suspline_entrypoint_17`. Samples every channel at the current progress.
    pub fn sample(&mut self) { todo!() }
}

/// T20. A follower of a spline whose keys have times (`su/splinet.c`: a header of 0x5C
/// bytes). Owner: group L8. Held by: the pod's node camera (L1, P4-13), kinds of wave 5.
#[derive(Clone, Debug, PartialEq)]
pub struct TimedSpline { pub _fields_of_the_owner: () }

impl TimedSpline {
    /// `_susplinet_entrypoint_18` and `_19` without its last step: a track of `count` keys; no flags, no speeds. A holder makes one with `PathWorld::new_timed_spline` (`_19` whole, which also clears the game flag 0x644; P2-114).
    pub fn new(count: i32, vector_channels: i32, scalar_channels: i32) -> TimedSpline { todo!() }
    /// `_susplinet_entrypoint_0`. Sets or clears flag bits of a key (L8's `KeyFlags`; P2-114).
    pub fn set_key_flags(&mut self, key: i32, mask: KeyFlags, on: bool) { todo!() }
    /// `_susplinet_entrypoint_1`. Whether a channel unwraps its angles (the bit set +0x50; P2-114).
    pub fn set_unwraps_channel(&mut self, channel: i32, on: bool) { todo!() }
    /// `_susplinet_entrypoint_3`. The last key's time (R-up; P2-114).
    pub fn length(&self) -> i32 { todo!() }
    /// `_susplinet_entrypoint_6`. The cut byte as it is (R-up, wave 5; P2-114).
    pub fn cut_crossed(&self) -> u8 { todo!() }
    /// `_susplinet_entrypoint_2`. Whether the time has reached the last key.
    pub fn is_finished(&self) -> bool { todo!() }
    /// `_susplinet_entrypoint_5`. Whether `time` lies between the previous and the current time.
    pub fn crossed(&self, time: f32) -> bool { todo!() }
    /// `_susplinet_entrypoint_4`. As `crossed`, with the current time moved on by one frame (`frame_time` times 100).
    pub fn crosses_this_frame(&self, time: f32, frame_time: f32) -> bool { todo!() }
    /// `_susplinet_entrypoint_7`. The sample of vector channel `channel` (every caller passes the record as the array; P2-114) [O6: returned].
    pub fn vector_sample(&self, channel: i32) -> Vec3 { todo!() }
    /// `_susplinet_entrypoint_14`. The points of a vector channel.
    pub fn vector_channel(&self, channel: i32) -> &[Vec3] { todo!() }
    pub fn vector_channel_mut(&mut self, channel: i32) -> &mut [Vec3] { todo!() }
    /// `_susplinet_entrypoint_15`. The keys of a scalar channel.
    pub fn scalar_channel(&self, channel: i32) -> &[f32] { todo!() }
    pub fn scalar_channel_mut(&mut self, channel: i32) -> &mut [f32] { todo!() }
    /// `_susplinet_entrypoint_12`. The key times.
    pub fn key_times_mut(&mut self) -> &mut [i16] { todo!() }
    /// `_susplinet_entrypoint_13`. The key speeds (-1 is none).
    pub fn key_speeds_mut(&mut self) -> &mut [i16] { todo!() }
    /// `_susplinet_entrypoint_8`. The sampled scalar of a channel (+0x24).
    pub fn scalar(&self, channel: i32) -> f32 { todo!() }
    /// `_susplinet_entrypoint_9`. The current time (+0x44).
    pub fn time(&self) -> f32 { todo!() }
    /// `_susplinet_entrypoint_10`. Stores the time; a looping spline wraps by its length (R-up; P2-114).
    pub fn set_time(&mut self, time: f32) { todo!() }
    /// `_susplinet_entrypoint_11`. Stores the float +0x48 (P: the previous time).
    pub fn set_previous_time(&mut self, time: f32) { todo!() }
    /// `_susplinet_entrypoint_17`. Samples the track at its current time.
    pub fn sample(&mut self) { todo!() }
}

// ----------------------------------------------------------------- T21: MagicEffect

/// T21. The sparkles of a Mumbo spell (`su/mumbofx.c`: a header of 0x64 bytes and
/// `count` sparkles of 0x2C bytes, in an extra data block of an actor). Owner: group
/// L5. Held by: the spells of the transformations (T2, T3) and kinds of wave 5.
#[derive(Clone, Debug, PartialEq)]
pub struct MagicEffect { pub _fields_of_the_owner: () }

impl MagicEffect {
    /// `_sumumbofx_entrypoint_3`. Draws every sparkle's period, phase, angle and offset (up to `max_offset`) at random: the number and order of draws are behaviour, so it takes the generator.
    pub fn randomise(&mut self, rng: &mut bt_core::math::rng::Rng, max_offset: f32) { todo!() }
    /// `_sumumbofx_entrypoint_4`. Sets every sparkle and the whole effect to full intensity.
    pub fn fill(&mut self) { todo!() }
    /// `_sumumbofx_entrypoint_10`. The alpha that goes with the intensity, 0 to 255 [stop point: the conversion].
    pub fn alpha(&self) -> i32 { todo!() }
    /// `_sumumbofx_entrypoint_21`. The float +0x10 (P: the time left).
    pub fn time_left(&self) -> f32 { todo!() }
    /// `_sumumbofx_entrypoint_24`. Stores the scale (+0x0C).
    pub fn set_scale(&mut self, scale: f32) { todo!() }
    /// `_sumumbofx_entrypoint_25`. Stores the screen tint: its strength (L5's `TintStrength`) and its integer colour (P2-111).
    pub fn set_tint(&mut self, strength: TintStrength, colour: &IntRgb) { todo!() }
}

// ---------------------------------------------------------------------- T22: Homing

/// T22. The homing of a projectile (`su/missilehome.c`, 0x14 bytes (P2-117) embedded in the
/// projectile's own state; the kit's rule of 4a §4.6). Owner: group L9. Embedded
/// by: the stinger (T2), the torpedo (T3), the eggs (4c group 6).
#[derive(Clone, Debug, PartialEq)]
pub struct Homing {
    /// +0x00: the player whose targets are searched (`_sumissilehome_entrypoint_3` stores its `int`'s low byte; -1 at init).
    pub searcher: u8,
    /// +0x01: the player found (-1 at init).
    pub target_player: u8,
    /// +0x02: the kind of actor that is tracked.
    pub tracked_kind: i16,
    pub turn_rate: f32,    // +0x04
    pub track_actor: u8,   // +0x08 [O1: the enable setter stores its argument]
    pub track_player: u8,  // +0x09 [O1]
    pub turn_mode: u8,     // +0x0A
    /// +0x0C: the tracked actor's link, 4a group 3's `TrackedActor` (8 bytes; P2-117).
    pub link: TrackedActor,
}

impl Homing {
    /// `_sumissilehome_entrypoint_0`. Resets the homing and its link; no world (was `CombatWorld::init_homing`; P2-117).
    pub fn reset(&mut self) { todo!() }
    /// `_sumissilehome_entrypoint_1`. Starts tracking actors of `kind`.
    pub fn track_actors(&mut self, kind: i32) { todo!() }
    /// `_sumissilehome_entrypoint_2`. Limits the turn per frame to `turn_rate` (the turn mode becomes 1).
    pub fn limit_turn(&mut self, turn_rate: f32) { todo!() }
    /// `_sumissilehome_entrypoint_3`. Stores the player whose targets are searched (the low byte, as it comes).
    pub fn set_searcher(&mut self, player: PlayerSlot) { todo!() }
    /// `_sumissilehome_entrypoint_4`. Stores whether players are tracked (the byte as it comes).
    pub fn set_track_player(&mut self, on: i32) { todo!() }
}

// ------------------------------------------------------------------ T23: StepSounds

/// T23. The footstep sounds of one walker (`fx/step.c`, 0x28 bytes on the heap).
/// Owner: group L5. Held by: the player's `Footsteps` block (4c group 5).
/// Generic over the world: it stores two functions of the holder (R-hook).
pub struct StepSounds<W> {
    /// +0x14, +0x18 and +0x1C, +0x20: the two hooks with their arguments (the owner fixes the hooks' parameters).
    pub on_step: Option<(fn(&mut W, i32), i32)>,
    pub on_splash: Option<(fn(&mut W, i32), i32)>,
    pub _fields_of_the_owner: (),
}

impl<W> StepSounds<W> {
    /// `_fxstep_entrypoint_2`. Stores which foot is next (+0x26, as it comes).
    pub fn set_foot(&mut self, foot: u32) { todo!() }
    /// `_fxstep_entrypoint_3`. Stores the switch +0x27 (as it comes) [O1].
    pub fn set_enabled(&mut self, enabled: i32) { todo!() }
    /// `_fxstep_entrypoint_4`. Stores the second hook and its argument (+0x1C, +0x20).
    pub fn set_on_splash(&mut self, hook: Option<fn(&mut W, i32)>, argument: i32) { todo!() }
    /// `_fxstep_entrypoint_7`. Stores the first hook and its argument (+0x14, +0x18).
    pub fn set_on_step(&mut self, hook: Option<fn(&mut W, i32)>, argument: i32) { todo!() }
    /// `_fxstep_entrypoint_5`. Stores the ground's word (+0x00) and the water level (+0x10) (P: `ground`).
    pub fn set_ground(&mut self, ground: i32, water_level: f32) { todo!() }
    /// `_fxstep_entrypoint_6`. Stores the position (+0x04).
    pub fn set_position(&mut self, position: &Vec3) { todo!() }
}

// -------------------------------------------------------------------- T24: HitMatch

/// T24. What the hit table answers for an attacker and a target
/// (`_glhittableDll_entrypoint_4`): the row in the high and the column in the low
/// halfword, or one of two sentinels [O4: two "none" that the callers treat
/// differently, so a typed id, not an `Option`]. Owner: group L9. Used by: the
/// player's collision (4c group 4), the eggs (4c group 6), `subsystems::combat`,
/// kinds of wave 5.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HitMatch(pub i32);

impl HitMatch {
    /// -1: the target's kind has no row. `resolve_hit` answers `false`.
    pub const NO_ROW: HitMatch = HitMatch(-1);
    /// -2: the row has no rule for the attacker. `resolve_hit` answers `true` without a hit.
    pub const NO_RULE: HitMatch = HitMatch(-2);
    /// `_glhittableDll_entrypoint_2`. Whether the match is a cell (neither sentinel).
    pub fn is_cell(self) -> bool { todo!() }
}
```

### 4.5 Placeholders of shared structs (L1) — fixed (who names)

| Struct | Placeholder | Named by |
|---|---|---|
| `ClockworkEggFuse` | `unknown_00`, `unknown_01` and the four methods `launcher`, `detonation`, `set_launcher`, `set_detonation` | T2 (from `bs/babykaz.c` and the egg's actor); S5 and 4c use the new names |
| `SnowballForm`, `SubmarineForm`, `MumboForm` | the `unknown_…` fields | T1, T3, T2 |
| `FlightMemory`, `VanishMemory`, `FirstPersonMemory`, `VanMemory`, `DroneMemory` | the `unknown_…` fields | the variant's owner (§4.3) |
| `Zoombox`, `OptionMenu`, `SplineFollower`, `TimedSpline`, `MagicEffect`, `StepSounds<W>` | every field; the methods marked (P) in §4.4 and §5.2 | the owner (L3, L4, L8, L8, L5, L5), in the plan of the unit that ports the method; the callers' planners use the new name |
| `Homing` | `link`'s type: 4a group 3's `TrackedActor` (P2-117) | L9 |
| `Player<W>` | `unknown_178`, `unknown_190` (4c §4.3) | no use found in the functions read for this plan |
| the trait methods marked (P) in §5.2 | the name or the parameters | the owner of the callee; listed in Q-4d-10 |

## 5. Functions and world traits (ids F…)

### 5.1 How a 4d function is reached — fixed (Q-4d-1, Q-4d-2, Q-4d-4)

4d adds three rules to R-reach (4b) and R-player (4c); they say for
every call what it is, so that two planners write the same form.

**R-states: calls between the states and the transformations.**
`player::states` and `actors::transformations` are code of the player
(4c §5.1): they name `PlayersState`, call block, player and roster
methods directly and reach the player's core modules through their
service traits. For calls among themselves:

| The callee is | Reached by |
|---|---|
| in the same family (the same mapping module, or the family's common part: `states::kazooie` for `states::kazooie::…`, `bee::states` for `bee::states::…`, `mumbo::states::common`) and in the caller's group | a direct call |
| a block or player method of a transformation (levels 1 and 2) | a direct call |
| a world function of another family or of a transformation, in whatever group | a method of `PlayerStatesWorld` (the callee is in `player::states`) or `TransformationsWorld` (the callee is in `actors::transformations`); one stub |
| a state as such | `StateMachineWorld::set_state`, `send_interrupt` (4c §6.4) |

So a family's oracle test runs the family and stubs every other family;
the shared states (drone, rest, the death helpers) are tested once, in
S1. The methods this plan lists are the calls across groups; a call
between two families of one group gets its method from the group's
planner by the same rule (R-up).

**R-leaf: a leaf and its root.** A leaf of a 4b module (`camera::pod`,
`world::spatial::prop_search`, `effects::footsteps`) is a part of that
module:

| What | Form |
|---|---|
| the leaf's globals | a struct of the leaf's own, a `pub` field of the root's state struct (4b §3.1: "a group that finds further globals adds them as fields of its module's struct"), named after the leaf: `Cameras::pod`, `Cutscenes::director`, `Hud::pause_menu`. The leaf's planner declares the struct; the field is added to the root's struct by the root's owner on the leaf planner's word (R-field) |
| the leaf's functions | as 4b §3.1 point 3: a method on the leaf's struct where it touches only that; a free function `fn name<W: <Root>State + …>(world: &mut W, …)` where it calls out. A leaf names the **root's state trait**; there is no state trait per leaf |
| the leaf reads or writes the root's own state | directly, through the root's state trait and the methods of the root's struct (state, as 4c's levels 1 to 3) |
| the leaf calls a world function of its root, or of another leaf of the same root that is another unit | the root's service trait (R-reach: the root is ported earlier and is a stub in the leaf's test) |
| the root calls the leaf | the root's service trait (4b's R-reach, the row "in a leaf of a core module") |
| anything else calls the leaf | the root's service trait (R-up of 4a: the module of the name decides). `GridWorld`, `GeometryWorld` and `ZoneWorld` for `world::spatial` (Q-4b-4) |
| the leaf calls another module | that module's service trait, as any 4b unit |

A hook table of a root that names leaves (the camera's mode table, the
mesh effects' kinds, the drone's modes; 4b §3.4) is the root's enum and
`match`; its arms call the leaf's functions through the root's service
trait, or directly once root and leaf are in one crate and the root's
owner says so. The leaf's planner plans the functions the table names
with the signature the root's plan gives the hook.

**R-object: a library's record.** Where the original hands out a
pointer to a record that the caller keeps and passes back (the eight
records of §4.4):

| What | Form |
|---|---|
| the record | a plain struct declared by the library (the owner); the holder owns the value: a field of its state, of its kind's state (4a §4.6), or `Option<Box<Record>>` where the original allocates and frees it |
| a function that touches only the record | a method on the record, called directly by every holder (`Zoombox::set_alpha`, `SplineFollower::advance`). Not a trait method, not logged: it is state of the holder |
| a function that needs the world | a free function of the library with the record as `&mut Record` beside the world; holders call it as a method of the library's root service trait (`DialogWorld::update_zoombox(&mut self, zoombox: &mut Zoombox)`) |
| the holder's call | the record is taken or copied out of the holder's state, handed over, and stored back (`pattern.rs`, case 6; 4b §3.3, 4a §4.6), since the library may reach the holder through the world |
| the constructor and the free | world functions (`new_zoombox`, `free_zoombox`) where they acquire or release something of the world (a sound source, an asset); else `Record::new` |
| which is which | fixed by where §4.4 and §5.2 put the function. A method of §4.4 that turns out to need the world becomes the service method `<verb>_<record>(&mut self, record: &mut Record, …)` with the same parameters, and the owner raises a question against this plan (it changes the holders' bounds) |

**The handlers' getters of `subsystems::combat`.** `func_80108ED0`,
`func_80108EDC` and `func_80108EE8` hand out three tables of marker
handlers (the three message senders with or without `apply_hit`, and a
fifth sender in the second). They are named in the descriptors of about
a hundred kinds of wave 5 and of the player's marker. In Rust each is a
`MarkerHandlers<W>` value (4a §15, F3) that group L9 declares in
`subsystems::combat` and registers in 4a's handler registry; a kind
names the `HandlersRef`. They are not methods of `CombatWorld` (§5.2.3).

**R-up** holds for everything this plan does not list (§5.5): the first
group that needs a callee adds the method to the trait of the callee's
module, after a grep of this plan, the 4a to 4c plans and the other
groups' plans for the original's name.

### 5.2 The traits — fixed (the methods listed; R-up adds the rest)

Declared in `workers/p4d/scratch/src/traits.rs`; compiled. A service
trait lives in the root file of the module it calls into (Q-4b-2):
`PlayerStatesWorld` in `actors/player/states.rs`, `TransformationsWorld`
in `actors/transformations.rs`. The other fifteen traits exist in the 4a
and 4b plans; the block of each below is **what 4d adds** to it (the
methods a second 4d group or the core calls in the module's leaves).
A method of a 4b trait that already stands for a leaf's function is not
repeated (§5.4 counts 25 of them).

#### 5.2.1 The declarations (as compiled)

```rust
//! §5.2 of the interface plan 4d: the service traits by which a second 4d
//! group, the core (4a to 4c) and wave 5 reach 4d's modules. `PlayerStatesWorld`
//! and `TransformationsWorld` are 4d's own; every other trait here is the trait
//! of a 4b module (or 4a's `CombatWorld`) and lists only the methods 4d adds.
//! No supertrait, no `doc(alias)`; a method takes `&mut self` and is one stub.
//! `[D]`: the owner confirms the result from the assembly. `(P)`: a name or a
//! parameter that rests on an offset or a caller; the owner renames it (L1).

use crate::b4::types::{LevelId, ModelSectionRef, NodePropRef, PathId, VertexBufferRef};
// The group plans' types the answers name (L1, L3, L4, L5, L6, L8; `bt_audio`).
use crate::owners::{ControllerEffect, ExitCondition, FirstPersonState, FootstepSound, IntroPlacement, MapEffectIndex, MapMeshEffectKinds, MeshEffectHost, MeshGroupsRef, OptionEvent, PodCameraKind, PodFlags, PodReply, Portrait, VoiceMode, ZoomboxListener};
use crate::c4::stand_ins::{CameraRef, GameFlag, MapId};
use crate::c4::types::{PlayerSlot, PlayerStateId};
use crate::objects::*;
use bt_assets::level::stream::Reader;
use bt_core::math::vec3::{IntVec3, Vec3};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;
use bt_render::gfx::display_list::DisplayList;
use bt_render::lighting::light_list::LightId;
use bt_render::particles::manager::EmitterId;

/// F1. `actors::player::states`: what another group of states, a transformation or the player's core calls by name.
pub trait PlayerStatesWorld {
    // -- the shared states (group S1)
    /// `_bsdrone_entrypoint_0`. The drone state's enter hook: tells the drone block that the request is taken, then the enter hook of the wanted mode.
    fn drone_enter(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_1`. The drone state's update hook: the update hook of the mode.
    fn drone_update(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_2`. The drone state's exit hook: the exit hook of the mode.
    fn drone_exit(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_3`. The drone state's interrupt hook: the mode's, if it has one.
    fn drone_interrupt(&mut self, player: PlayerSlot);
    /// `_bsdronelook_entrypoint_2`. A first-person pitch held inside the look limits.
    fn clamp_look_pitch(&mut self, pitch: f32) -> f32;
    /// `_bsrest_entrypoint_13`. The state a rest ends in: the drone state while the first person is active, else the transformation's resting state.
    fn state_after_rest(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `_bsrest_entrypoint_14`. The end of a family's rest state: the pitch and roll targets to 0, the first-person look released.
    fn leave_rest(&mut self, player: PlayerSlot);
    /// `_bsrest_entrypoint_16`. The start of a family's rest state: the animation of the control lock in force, the modes, the stop, the turn to the lock's target.
    fn enter_rest(&mut self, player: PlayerSlot);
    /// `_bsrest_entrypoint_18`. As `enter_rest` without the animation.
    fn enter_rest_pose(&mut self, player: PlayerSlot);
    /// `_bsrest_entrypoint_20`. A frame of a family's rest state; `true` once no control lock is in force.
    fn update_rest(&mut self, player: PlayerSlot) -> bool;
    /// `_basudie_entrypoint_0`. Sets the death trigger.
    fn trigger_death(&mut self, player: PlayerSlot);
    /// `_basudie_entrypoint_1`. With no other member of the party left: the message 0x9F to the actors, the party's death byte, the dialog's end.
    fn announce_death(&mut self, player: PlayerSlot);
    /// `_basudie_entrypoint_2`. Starts a death with a knock away from the attacker (the camera's height 30, 3.5 seconds).
    fn start_death(&mut self, player: PlayerSlot, speed: f32, vertical_velocity: f32, gravity: f32);
    /// `_basudie_entrypoint_3`. As `start_death` with the death camera's height given.
    fn start_death_with_camera(&mut self, player: PlayerSlot, speed: f32, vertical_velocity: f32, gravity: f32, camera_height: f32);
    /// `_basudie_entrypoint_5`. A frame of a death: steps timer 9 and triggers the death when it runs out.
    fn update_death(&mut self, player: PlayerSlot);
    /// `_basudie_entrypoint_6`. The end of a death state: the gravity, the camera and the collision back.
    fn leave_death(&mut self, player: PlayerSlot);
    /// `_basudie_entrypoint_9`. Starts a death on the spot, with a camera shake (3.6 seconds).
    fn start_death_in_place(&mut self, player: PlayerSlot, camera_height: f32);
    /// `_basudie_entrypoint_10`. A frame of a death on the spot.
    fn update_death_in_place(&mut self, player: PlayerSlot);
    /// `_basudie_entrypoint_8`. The end of a death on the spot.
    fn leave_death_in_place(&mut self, player: PlayerSlot);
    /// `_basudie_entrypoint_11`. The interrupt hook of a death state: the deferring default answer.
    fn answer_death_interrupt(&mut self, player: PlayerSlot);
    /// `_basudie_entrypoint_12`. In water the death's own terminal velocity, else the default.
    fn set_death_terminal_velocity(&mut self, player: PlayerSlot);
    /// `_bssplat_entrypoint_0`. A hard landing: the fall's damage, the sound, the dust, the camera shake.
    fn land_hard(&mut self, player: PlayerSlot);
    /// `_bscrouch_entrypoint_4`. The state a crouch goes on to, from the buttons, the abilities and whether Banjo is alone; `next` if nothing asks.
    fn crouch_next_state(&mut self, player: PlayerSlot, next: PlayerStateId) -> PlayerStateId;
    /// `_bsstand_entrypoint_8`. The state standing goes on to (the callee takes the caller's arguments as they are) [D].
    fn stand_next_state(&mut self, player: PlayerSlot, next: PlayerStateId) -> PlayerStateId;
    /// `_bswalk_entrypoint_1`. Sets the target speed from the stick's zone (the pair's walk) [D: called without arguments].
    fn apply_walk_speed(&mut self, player: PlayerSlot);
    /// `_bswalk_entrypoint_0`. The pair's fastest walk.
    fn walk_max_speed(&mut self, player: PlayerSlot) -> f32;
    /// `_bsjump_entrypoint_16`. The second scratch word of the jump state, as it is (`medium_class` tests it).
    fn jump_scratch_word(&mut self, player: PlayerSlot) -> i32;
    // -- Kazooie alone (group S4)
    /// `_bskaz_entrypoint_1`. What every state of Kazooie alone does on entry: the shoes' hooks, the stick, flag 3, the model's scale.
    fn enter_kazooie_state(&mut self, player: PlayerSlot);
    /// `_bskaz_entrypoint_2`. What every state of Kazooie alone does on exit.
    fn leave_kazooie_state(&mut self, player: PlayerSlot);
    /// `_bskazmove_entrypoint_0`. Sets the target speed from the stick's zone (Kazooie's walk, with or without shoes).
    fn apply_kazooie_walk_speed(&mut self, player: PlayerSlot);
    /// `_bskaz_entrypoint_3`. The state a jump of Kazooie alone begins in (four cases: the shoes, the carried thing, Z with the ability, the plain jump).
    fn kazooie_jump_state(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `_bskazstill_entrypoint_4`. The state Kazooie's standing goes on to: the standing decision's result for `next` (P4-13) [D: no `return`; the assembly gives the decision's result].
    fn kazooie_stand_next_state(&mut self, player: PlayerSlot, next: PlayerStateId) -> PlayerStateId;
    // -- the first person (group S5)
    /// `_bsfirstp_entrypoint_26`. The interrupt hook of the first-person states.
    fn answer_first_person_interrupt(&mut self, player: PlayerSlot);
    /// `_bsfirstp_entrypoint_28`. Links a player and its clockwork Kazooie: this player's `clockwork_child`, the other's `clockwork_owner` (both memories; P2-120).
    fn link_clockwork(&mut self, player: PlayerSlot, other: PlayerSlot);
    /// `_bsfirstp_entrypoint_6`. Three values of the first-person profile; the first times 0.67 outside multiplayer (P: the values).
    fn first_person_profile_values(&mut self, player: PlayerSlot) -> (f32, f32, f32);
    /// `_bsfirstp_entrypoint_7`. Two further values of the profile (+0x0C, +0x10) (P).
    fn first_person_aim_values(&mut self, player: PlayerSlot) -> (f32, f32);
    /// `_bsfirstp_entrypoint_2`. Places the player's first-person camera from the state (position, angles, zoom).
    fn apply_first_person_camera(&mut self, player: PlayerSlot);
    /// `_bsfirstp_entrypoint_14`. Sends interrupt 0x6D to every other player whose hit spheres 1 or 2 touch this player's sphere 0.
    fn touch_other_players(&mut self, player: PlayerSlot);
    /// `_bsfirstp_entrypoint_27`. A frame of the first-person movement, by the memory's mode.
    fn update_first_person_movement(&mut self, player: PlayerSlot);
    /// `_bsfirstp_entrypoint_25`. Paces both first-person animations from a speed (P2-121).
    fn pace_first_person_animation(&mut self, player: PlayerSlot, speed: f32);
    /// `_bsfirstp_entrypoint_0`. The view model's position and a second vector, from the profile and the memory (P: `second`).
    fn first_person_view_model_placement(&mut self, player: PlayerSlot) -> (Vec3, Vec3);
    /// `_bsfirstp_entrypoint_1`. Evaluates the first-person animation: 0 the body's, 1 the view model's (P: `which`).
    fn evaluate_first_person_animation(&mut self, player: PlayerSlot, which: i32);
    /// `_bsfirstp_entrypoint_37`. Draws the first-person overlay if the pane being drawn is this player's.
    fn draw_first_person_overlay(&mut self, player: PlayerSlot);
}

/// F2. `actors::transformations`: what the player's core and the first person call by name.
pub trait TransformationsWorld {
    /// `_basnowball_entrypoint_4`. The snowball's size factor. (State, read through the block; kept as a method for 4c's callers.)
    fn snowball_scale(&mut self, player: PlayerSlot) -> f32;
    /// `_basnowball_entrypoint_5`. The player's health mapped from 1..5 to 0..1 (the callee is called without arguments) [D].
    fn snowball_size_for_health(&mut self, player: PlayerSlot) -> f32;
    /// `_basnowball_entrypoint_10`. Throws four lumps of snow off the snowball, scaled by its size.
    fn spawn_snowball_debris(&mut self, player: PlayerSlot);
    /// `_bsvan_entrypoint_2`. The van's dust on a footstep event of the form (4c-5 calls it on every step; P1-11).
    fn spawn_van_step_dust(&mut self, player: PlayerSlot);
    /// `_bswasher_entrypoint_0`. The washing machine's dust on a footstep event of the form (P1-11).
    fn spawn_washer_step_dust(&mut self, player: PlayerSlot);
    /// `_bsmum_entrypoint_2`. Mumbo's session set-up, unless the previous state is of his class (6).
    fn enter_mumbo_session(&mut self, player: PlayerSlot);
    /// `_bsmum_entrypoint_1`. The session's end, unless the next state is of the class.
    fn leave_mumbo_session(&mut self, player: PlayerSlot);
    /// `_bsmum_entrypoint_0`. Mumbo's answer to an interrupt: forwards to T2's `mumbo_interrupt`; S3's swimming Mumbo names it as its interrupt entry through a thin hook (P3-02).
    fn answer_mumbo_interrupt(&mut self, player: PlayerSlot);
    /// `_bababykaz_entrypoint_8`. Sets the egg's fuse to 20 seconds and starts its music or counter.
    fn start_clockwork_fuse(&mut self, player: PlayerSlot);
    /// `_bababykaz_entrypoint_9`. Restores the music mode at the fuse's end, outside the maps with option 0x800 (T2's name; P1-10).
    fn stop_clockwork_fuse_music(&mut self, player: PlayerSlot);
    /// `_bsbabykaz_entrypoint_0`. Spawns nothing: calls 4c-6's explosion at the player (T2's name; P1-10).
    fn explode_clockwork_kazooie(&mut self, player: PlayerSlot);
    /// `_bsbabykaz_entrypoint_4`. The clockwork Kazooie's session set-up, unless the previous state is of its class.
    fn enter_clockwork_session(&mut self, player: PlayerSlot);
    /// `_bsbabykaz_entrypoint_3`. The session's end, unless the next state is of its class.
    fn leave_clockwork_session(&mut self, player: PlayerSlot);
    /// `_bsbabykaz_entrypoint_5`. A frame of the session: asks for the detonation when its owner is gone or it stands on the hazard floor.
    fn update_clockwork_session(&mut self, player: PlayerSlot);
    /// `_bsbabykaz_entrypoint_14`. Whether a clockwork Kazooie fits at a position (two segments and a sphere against the collision). 4c-1's facade F19 `clockwork_fits_at(&position)` forwards here; the position the K&R call leaves in the register is this parameter (P4-09, P2-01).
    fn clockwork_fits_at(&mut self, position: &Vec3) -> bool;
    /// `_bsstatue_entrypoint_1`. Starts the golden goliath's game timer (75 seconds).
    fn start_goliath_timer(&mut self, player: PlayerSlot);
    /// `_bstrexlarge_entrypoint_7`. Whether the large T-Rex's roar reaches a point (near, or in the cone ahead).
    fn large_trex_roar_reaches(&mut self, player: PlayerSlot, target: &Vec3) -> bool;
    /// `_bstrexsmall_entrypoint_7`. The same for the small T-Rex, with its own distances.
    fn small_trex_roar_reaches(&mut self, player: PlayerSlot, target: &Vec3) -> bool;
}

/// F3. `subsystems::camera`: the methods 4d adds for the camera's leaves (group L1).
pub trait CameraWorld {
    // -- the modes
    /// `_ncbadie_entrypoint_3`. Stores the height the death camera derives its pitch from.
    fn set_death_camera_height(&mut self, camera: Option<CameraRef>, height: f32);
    /// `_ncbadive_entrypoint_4`. Stores the dive camera's direction, normalised (L1's `dive::set_direction`; P2-105).
    fn set_dive_camera_direction(&mut self, camera: Option<CameraRef>, direction: &Vec3);
    /// `_ncbafly_entrypoint_4`. Empty in this build; the callers pass three floats (L1's `fly::hook_4`; P2-105) [D].
    fn fly_camera_hook_4(&mut self, camera: Option<CameraRef>, first: f32, second: f32, third: f32);
    /// `_ncbafly_entrypoint_5`. Empty in this build; the callers pass a flag (L1's `fly::hook_5`; P2-105).
    fn fly_camera_hook_5(&mut self, camera: Option<CameraRef>, flag: i32);
    /// `_ncba1p_entrypoint_10`. The first-person camera's state (4c's method; L1's `first_person::state`, N3; P2-105).
    fn first_person_state(&mut self, camera: Option<CameraRef>) -> FirstPersonState;
    /// `_ncba1p_entrypoint_2`. Puts the first-person camera into state 2 and evaluates it once.
    fn begin_first_person_view(&mut self, camera: Option<CameraRef>);
    /// `_ncba1p_entrypoint_4`. Stores the first-person camera's smoothing (the low byte; the callers pass 0 and 1) (L1's `set_smooth`, N1; P2-105).
    fn set_first_person_smooth(&mut self, camera: Option<CameraRef>, smooth: u8);
    /// `_ncba1p_entrypoint_6`. Stores the first-person head's position (L1's `set_head_position`, N2; P2-105). The method names of `_6`, `_7`, `_8` and `_10` are 4b-3's R-leaf names, one method each with 4b-3's block (part A's request, 2026-11-18).
    fn set_first_person_position(&mut self, camera: Option<CameraRef>, position: &Vec3);
    /// `_ncba1p_entrypoint_7`. Stores the head's three angles, each brought into 0 to 360 (L1's `set_head_angles`, N2; P2-105).
    fn set_first_person_angles(&mut self, camera: Option<CameraRef>, angles: &Vec3);
    /// `_ncba1p_entrypoint_8`. The head's three angles (L1's `head_angles`, N2; P2-105).
    fn first_person_angles(&mut self, camera: Option<CameraRef>) -> Vec3;
    /// `_ncba1p_entrypoint_11`. The first-person camera's timer (L1's `timer`, N1; P2-105).
    fn first_person_timer(&mut self, camera: Option<CameraRef>) -> f32;
    /// `_ncba1p_entrypoint_12`. Stores the timer (L1's `set_timer`, N1; P2-105).
    fn set_first_person_timer(&mut self, camera: Option<CameraRef>, timer: f32);
    // -- the player's camera (`pl/camera`)
    /// `_plcamera_entrypoint_0`. Re-seats a player's camera (the player passes through; both callers pass one) (L1's form; P2-105).
    fn reset_player_camera(&mut self, player: PlayerSlot);
    /// `_plcamera_entrypoint_11`. Turns a player's camera towards a point, with a probe of the map between them.
    fn look_from_player_at(&mut self, player: PlayerSlot, position: &Vec3);
    /// `_plcamera_entrypoint_12`. Queues a placement of a player's camera: position and rotation (L1's form; P2-105).
    fn queue_camera_placement(&mut self, player: PlayerSlot, position: &Vec3, rotation: &Vec3);
    /// `_plcamera_entrypoint_13`. Queues a turn of a player's camera to a yaw (the caller passes a float; L1's form; P2-105).
    fn queue_player_camera_turn(&mut self, player: PlayerSlot, yaw: f32);
    /// `_plcamera_entrypoint_14`. The pose of a player's camera: position and rotation (no words are set; L1's form; P2-105) [O6: returned].
    fn player_camera_pose(&mut self, player: PlayerSlot) -> (Vec3, Vec3);
    // -- the node database
    /// `_cadbio_entrypoint_0`. Reads the map file's camera section: the node data's asset, then every node.
    fn load_camera_nodes(&mut self, file: &mut Reader);
    // -- the pod: the main player's event and dialog camera (`ca/pod`)
    /// `_capod_entrypoint_13`. Enters the pod with a node camera for the main player; `false` without a main player or when the pod is taken (L1's name and form, P3-17).
    fn main_enter_pod_with_node_camera(&mut self, track: Option<MarkerId>, target: Option<MarkerId>, node: i32, flags: PodFlags) -> bool;
    /// `_capod_entrypoint_21`. Starts a fixed camera for the main player (P: a node, a target, a word and the pod's flags, as `_13` had before P3-17).
    fn start_fixed_camera(&mut self, place: i32, target: i32, argument: i32, flags: u32) -> bool;
    /// `_capod_entrypoint_14`. Releases the pod and gives the camera back to the player; `keep_view` keeps the view (L1's name, N7; P3-17) [D].
    fn main_release_pod(&mut self, keep_view: bool) -> i32;
    /// `_capod_entrypoint_17`. Whether the running node camera has passed a mark (L1's name, N7; P2-104) [D].
    fn main_node_camera_passed(&mut self, mark: f32) -> bool;
    /// `_capod_entrypoint_2`. Puts the main player's camera into the pod mode; `false` if it is in it already (P: `target`, `kind`).
    fn enter_pod(&mut self, target: i32, kind: i32, flags: u32) -> bool;
    /// `_capod_entrypoint_3`. Leaves the pod mode; `keep` skips the return move [D].
    fn leave_pod(&mut self, keep: bool) -> i32;
    /// `_capod_entrypoint_4`. The pod's owner; -1 without a pod (L1's name, N7; P2-104).
    fn main_pod_owner(&mut self) -> i32;
    /// `_capod_entrypoint_5`. Stores the pod's flags.
    fn set_pod_flags(&mut self, flags: u32);
    /// `_capod_entrypoint_8`. Replaces the pod's sub-camera by one of a kind (dialog, node, fixed) (L1's name, N7; P2-104).
    fn main_set_pod_camera_kind(&mut self, kind: PodCameraKind);
    /// `_capod_entrypoint_0`. Sends a message to the pod's target actor; -1 without one (the reply is L1's `PodReply`; a conversation passes its marker as the marker variant: P2-108).
    fn message_pod_target(&mut self, message: Message, argument: i32, reply: PodReply) -> i32;
    /// `_capod_entrypoint_7`. Stores the dialog camera's shot and its mode (L1's name, N7; P2-104).
    fn main_set_dialog_shot(&mut self, shot: i32, variant: i32);
    /// `_capod_entrypoint_9`. Stores a dialog participant's box (L1's name, N7; P2-104).
    fn main_set_dialog_participant_box(&mut self, participant: i32, bounds: &[f32; 4]);
    /// `_capod_entrypoint_10`. Stores a dialog participant's position (L1's name, N7; P2-104).
    fn main_set_dialog_participant_position(&mut self, participant: i32, position: &Vec3);
    /// `_capod_entrypoint_11`. Stores a dialog participant's rotation (L1's name, N7; P2-104).
    fn main_set_dialog_participant_rotation(&mut self, participant: i32, rotation: &Vec3);
    /// `_ncpoddialog_entrypoint_11`. Whether a dialog shot and mode match a query (0: shot 0 or 7; 1: mode 1 and shot 0 or 1).
    fn dialog_shot_matches(&mut self, shot: i32, mode: i32, query: i32) -> bool;
    /// `_ncpoddialog_entrypoint_10`. `dialog_shot_matches` for a packed word (shot low, mode high) and query 1 [D: declared without a result].
    fn dialog_shot_is_close_up(&mut self, packed: u32) -> bool;
}

/// F4. `subsystems::cutscene`: the methods 4d adds (group L2).
pub trait CutsceneWorld {
    /// `_glcutDll_entrypoint_6`. Starts a cutscene: resets the director, stores the map and the id, and asks for the change of map.
    fn start_cutscene(&mut self, cutscene_map: MapId, cutscene: i32);
    /// `_glcutDll_entrypoint_24`. Starts a cutscene and keeps the music's settings; `None` keeps the return map or the id (the C's -1, O4; P2-106).
    fn start_cutscene_keeping_music(&mut self, cutscene_map: MapId, return_map: Option<MapId>, cutscene: Option<i32>);
    /// `_glcutDll_entrypoint_0`. Resets the director: the return map is the current map, the music's settings their defaults.
    fn reset_cutscene_director(&mut self);
    /// `_glcutDll_entrypoint_7`. Stores the cutscene's map.
    fn set_cutscene_map(&mut self, map: MapId);
    /// `_glcutDll_entrypoint_10`. Stores the map the cutscene returns to.
    fn set_cutscene_return_map(&mut self, map: MapId);
    /// `_glcutDll_entrypoint_22`. Stores the cutscene's id.
    fn set_cutscene_id(&mut self, cutscene: i32);
    /// `_glcutDll_entrypoint_16`. Asks for the change into the cutscene's map (the director's step 2).
    fn request_cutscene_map(&mut self);
    /// `_glcutDll_entrypoint_17`. Ends the cutscene: in place if the current map is the return map, else by a change of map.
    fn end_cutscene(&mut self);
    /// `_glcutDll_entrypoint_4`. The director's step 6, unless it is idle: the cutscene's clean-up (L2's name; P2-106).
    fn clean_up_cutscene(&mut self);
    /// `_glcutDll_entrypoint_5`. The director's step 3, unless it is idle: the cutscene's play begins (L2's name; P2-106).
    fn begin_cutscene_play(&mut self);
    /// `_glintrosyncDll_entrypoint_5`. The frame time scaled by the intro's speed.
    fn scaled_frame_time(&mut self) -> f32;
    /// `_glintrosyncDll_entrypoint_6`. Looks the intro's speed up for a map (1.0 outside the intro's level).
    fn set_intro_speed_for(&mut self, map: MapId);
    /// `_glintrosyncDll_entrypoint_0`. Starts the intro's clock for the map the world manager warps to (L2's form; P2-102).
    fn start_intro_sync(&mut self, map: MapId);
    /// `_glintrosyncDll_entrypoint_1`. Waits until real time has caught up with the script's time of the current step.
    fn wait_for_intro_step(&mut self);
    /// `_seqdat_entrypoint_0`. The animation of a cutscene script's index; 0 when `suppress` is set (O1; P2-106).
    fn sequence_animation(&mut self, index: i32, suppress: bool) -> i32;
    /// `_seqdefine_entrypoint_0`. The game flag of a sequence number.
    fn sequence_flag(&mut self, sequence: i32) -> i32;
}

/// F5. `subsystems::dialog`: the methods 4d adds (group L3).
pub trait DialogWorld: Sized {
    /// `_sudialog_entrypoint_0`. Shows a first-time text once: nothing if its flag is set; the flag is set when the text starts [D].
    fn show_first_time_text(&mut self, flag: GameFlag, argument: i32) -> bool;
    /// `_gcdialogcamera_entrypoint_8`. Places the dialog camera's shot 1 from the main player.
    fn place_dialog_camera_at_player(&mut self);
    /// `_gczoombox_entrypoint_5`. A new zoombox in its closed state: its height, portrait, voice mode, side and listener (L3's typed form; P2-107).
    fn new_zoombox(&mut self, y: i32, portrait: Portrait, voice_mode: VoiceMode, right_side: bool, listener: Option<ZoomboxListener>) -> Box<Zoombox>;
    /// `_gczoombox_entrypoint_0`. Frees a zoombox and what it holds; nothing for none.
    fn free_zoombox(&mut self, zoombox: Option<Box<Zoombox>>);
    /// `_gczoombox_entrypoint_4`. A frame of a zoombox.
    fn update_zoombox(&mut self, zoombox: &mut Zoombox);
    /// `_gczoombox_entrypoint_2`. Draws a zoombox.
    fn draw_zoombox(&mut self, zoombox: &mut Zoombox, gfx: &mut DisplayList);
    /// `_gczoombox_entrypoint_37`. Changes the portrait; `false` if it is the same or the box cannot change now.
    fn set_zoombox_portrait(&mut self, zoombox: &mut Zoombox, portrait: i16) -> bool;
    // `_gczoombox_entrypoint_32`, `_38`, `_42` are `Zoombox::clear`, `set_y` and `set_open_duration` (T17): the doors are dropped (P3-15).
    /// `_gczoomboxdata_entrypoint_0`. Plays a voice sound of a portrait, drawn at random, or its jingle.
    fn play_portrait_voice(&mut self, portrait: i32);
    /// `_gczoomboxdata_entrypoint_5`. A portrait's asset; 0 for none.
    fn portrait_asset(&mut self, portrait: i32) -> u16;
    /// `_gczoomboxdata_entrypoint_6`. Whether a portrait has a picture of its own.
    fn has_portrait(&mut self, portrait: i32) -> bool;
}

/// The function an option menu calls back (the owner fixes the parameters; R-hook).
pub type OptionMenuHook<W> = fn(&mut W, ActorIndex, i32, i32);

/// F6. `subsystems::ui`: the methods 4d adds (group L4).
pub trait UiWorld: Sized {
    /// `_gcnewoption_entrypoint_4`. Makes an option menu in an extra data block of an actor (P: `argument`, `strings`).
    fn create_option_menu(&mut self, owner: ActorIndex, block: i16, argument: i32, hook: Option<OptionMenuHook<Self>>, strings: i32);
    /// `_gcnewoption_entrypoint_6`. Frees an actor's option menu and its block.
    fn destroy_option_menu(&mut self, owner: ActorIndex, block: i16);
    /// `_gcnewoption_entrypoint_0`. A frame of an option menu.
    fn update_option_menu(&mut self, menu: &mut OptionMenu);
    /// `_gcnewoption_entrypoint_1`. Draws an option menu.
    fn draw_option_menu(&mut self, menu: &mut OptionMenu, gfx: &mut DisplayList);
    /// `_gcnewoption_entrypoint_32`. Stores the title's portrait and hands it to the title's zoombox (L4's name; P2-109).
    fn set_title_portrait(&mut self, menu: &mut OptionMenu, portrait: i16);
    /// `_gcnewoption_entrypoint_35`. Sends the message 0x20 to an actor with the option's index and the event packed into its argument as two halfwords (P2-139).
    fn message_option_owner(&mut self, actor: ActorIndex, reply: i32, index: i32, event: OptionEvent);
    /// `_chintrotext_entrypoint_1`. Spawns an intro text, deferred; nothing in the special sequence (L4's parameters; P2-109).
    fn show_intro_text(&mut self, strings: u16, index: i16, timing: u8, placement: IntroPlacement);
    /// `_fxdialog_entrypoint_0`. Resets the placement of the dialog's pictures.
    fn reset_dialog_picture_placement(&mut self);
    /// `_fxdialog_entrypoint_1`. Stores the origin of the dialog's pictures.
    fn set_dialog_picture_origin(&mut self, x: i32, y: i32);
    /// `_fxdialog_entrypoint_2`. Stores the scale of the dialog's pictures; ignores a scale of 0 or less.
    fn set_dialog_picture_scale(&mut self, scale: f32);
    /// `_fxdialog_entrypoint_3`. Draws a dialog's model into the caller's display list (`gfx` first; L4's names, P3-15).
    fn draw_dialog_model(&mut self, gfx: &mut DisplayList, width: f32, turns: i32, alpha: i32);
    /// `_fxdialog_entrypoint_4`. Draws a dialog's sprite at an offset, mirrored on demand (`gfx` first; L4's names, P3-15).
    fn draw_dialog_sprite(&mut self, gfx: &mut DisplayList, sprite: i32, frame: i32, dx: f32, dy: f32, alpha: i32, flip: bool);
}

/// F7. `subsystems::progress`: the methods 4d adds (group L4).
pub trait ProgressWorld {
    /// `_glglobalsettings_entrypoint_2`. Saves the settings if the "settings changed" flag is set: to the copy that is not the valid one, then erases the stale copy.
    fn save_settings_if_changed(&mut self) -> i32;
    /// `_glglobalsettings_entrypoint_3`. Whether widescreen is on.
    fn widescreen_enabled(&mut self) -> bool;
}

/// F8. `subsystems::effects`: the methods 4d adds (group L5).
pub trait EffectsWorld: Sized {
    /// `_chflamer_entrypoint_1`. Sets an actor on fire, unless it burns or cannot (P: `source`).
    fn set_on_fire(&mut self, victim: ActorIndex, source: Option<MarkerId>);
    /// `_chlightfader_entrypoint_1`. Fades a light out through a helper actor, or frees it at once during a screen transition; always 0.
    fn fade_out_light(&mut self, light: LightId, duration: f32, flags: i32) -> i32;
    /// `_chjujubagfx_entrypoint_2`. Queues the spawn of the spell bag's effect.
    fn spawn_spell_bag_effect(&mut self);
    /// `_fxdlsmoke_entrypoint_0`. One puff of smoke at a position; the emitter.
    fn spawn_smoke_puff(&mut self, position: &Vec3) -> EmitterId;
    /// `_fxsparkle_entrypoint_1`. Sparkles of a kind at a position.
    fn spawn_sparkle(&mut self, position: &Vec3, kind: i32);
    /// `_fxtwinkle_entrypoint_1`. One twinkle with a sprite at a position.
    fn spawn_twinkle(&mut self, position: &Vec3, sprite: i32);
    /// `_fxairbub_entrypoint_1`. Air bubbles in a box around a position; a bubble that pops leaves a ripple; the emitter (P3-12) (P: `count`).
    fn spawn_air_bubbles(&mut self, position: &Vec3, half_size: f32, count: f32, scale: f32) -> EmitterId;
    /// `_fxripple_entrypoint_0`. One ripple of a size at a position.
    fn spawn_ripple(&mut self, size: i32, position: &Vec3);
    /// `_fxsplash_entrypoint_2`. A splash in a box around a position; it leaves a ripple; the emitter (P3-12).
    fn spawn_splash(&mut self, position: &Vec3, size: f32) -> EmitterId;
    /// `_fxsplash25d_entrypoint_0`. A flat splash at a position (the second argument is never read and is dropped: P2-110) [D] (P).
    fn spawn_flat_splash(&mut self, position: &Vec3);
    /// `_fxegg_entrypoint_0`. The burst of an egg of a kind (P: `value`).
    fn spawn_egg_burst(&mut self, kind: i32, position: &Vec3, value: f32);
    /// `_fxegg_entrypoint_1`. The egg effect of emitter 0xC; the emitter (P: the name of each of the eight).
    fn spawn_egg_effect_1(&mut self, position: &Vec3, value: f32) -> EmitterId;
    /// `_fxegg_entrypoint_2`. The egg effect of emitter 0xB.
    fn spawn_egg_effect_2(&mut self, position: &Vec3, value: f32) -> EmitterId;
    /// `_fxegg_entrypoint_3`. The egg effect of emitter 0x13 (the fire egg's).
    fn spawn_egg_effect_3(&mut self, position: &Vec3, value: f32) -> EmitterId;
    /// `_fxegg_entrypoint_4`. The egg effect of emitter 0x21 (the clockwork egg's).
    fn spawn_egg_effect_4(&mut self, position: &Vec3, value: f32) -> EmitterId;
    /// `_fxegg_entrypoint_5`. A smoke puff that takes on part of a velocity (the grenade and proximity eggs').
    fn spawn_egg_effect_5(&mut self, position: &Vec3, velocity: Option<&Vec3>, value: f32) -> EmitterId;
    /// `_fxegg_entrypoint_6`. The egg effect of emitter 0x17 with a velocity (the golden egg's).
    fn spawn_egg_effect_6(&mut self, position: &Vec3, value: f32, velocity: &Vec3) -> EmitterId;
    /// `_fxegg_entrypoint_7`. The effect of emitter 0xB with a velocity.
    fn spawn_egg_effect_7(&mut self, position: &Vec3, velocity: &Vec3, value: f32);
    /// `_fxegg_entrypoint_8`. The effect of emitter 0xC with a velocity.
    fn spawn_egg_effect_8(&mut self, position: &Vec3, velocity: &Vec3, value: f32);
    // -- the footstep sounds (`fx/step`)
    /// `_fxstep_entrypoint_1`. New footstep sounds: two sound sources, the switch on.
    fn new_step_sounds(&mut self) -> Box<StepSounds<Self>>;
    /// `_fxstep_entrypoint_0`. Releases the two sources and the record.
    fn free_step_sounds(&mut self, sounds: Box<StepSounds<Self>>);
    /// `_fxstep_entrypoint_8`. Plays a step with a pitch offset and a volume scale, if the switch is on (P: against `play_step_variant`).
    fn play_step(&mut self, sounds: &mut StepSounds<Self>, pitch_offset: f32, volume_scale: f32);
    /// `_fxstep_entrypoint_9`. Plays no sound: runs the step hook only (P2-110).
    fn play_plain_step(&mut self, sounds: &mut StepSounds<Self>);
    /// `_fxstep_entrypoint_11`. Plays a step from table A (a sound per foot) and runs the first hook (P2-110) (P).
    fn play_step_variant(&mut self, sounds: &mut StepSounds<Self>, pitch_offset: f32, volume_scale: f32);
    /// `_fxstep_entrypoint_12`. The counterpart of `play_plain_step` for the other hook (added: P2-110).
    fn play_plain_step_variant(&mut self, sounds: &mut StepSounds<Self>);
    /// `_fxstep_entrypoint_10`. Plays a step on a given surface (P: against `play_step_on_if_enabled`).
    fn play_step_on(&mut self, sounds: &mut StepSounds<Self>, surface: i32);
    /// `_fxstep_entrypoint_13`. Plays a step on a given surface from table A if the switch is on (P2-110).
    fn play_step_on_if_enabled(&mut self, sounds: &mut StepSounds<Self>, surface: i32);
    /// `_fxstep_entrypoint_15`. The sound, volume and pitch of a step on a surface (`bt_audio`'s `FootstepSound`); `None` for a surface the table lacks [O6: returned] (P2-110).
    fn step_sound_for(&mut self, surface: i32, variant: bool) -> Option<FootstepSound>;
    // -- the Mumbo spell's sparkles (`su/mumbofx`)
    /// `_sumumbofx_entrypoint_0`. Makes a magic effect of `count` sparkles in an extra data block of an actor.
    fn create_magic_effect(&mut self, actor: ActorIndex, block: u32, count: i32, sprite: i16);
    /// `_sumumbofx_entrypoint_1`. Stops the effect's music and light and frees the block.
    fn free_magic_effect(&mut self, actor: ActorIndex, block: u32);
    /// `_sumumbofx_entrypoint_2`. Resets the effect and draws every sparkle at random.
    fn reset_magic_effect(&mut self, effect: &mut MagicEffect);
    /// `_sumumbofx_entrypoint_5`. Fades the sparkles in one after the other; `true` when all are in.
    fn fade_in_magic_effect(&mut self, effect: &mut MagicEffect, spawn_time: f32) -> bool;
    /// `_sumumbofx_entrypoint_6`. Moves the sparkles `first..last` as a column rising around a centre; an optional offset and an optional rotation (Euler angles) of each point (the C tests both for NULL; P2-110).
    fn update_magic_column(&mut self, effect: &mut MagicEffect, max_height: f32, radius: f32, first: i32, last: i32, centre: &Vec3, offset: Option<&Vec3>, rotation: Option<&Vec3>);
    /// `_sumumbofx_entrypoint_7`. Moves the sparkles `first..last` on a sphere around a centre; the same optional offset and rotation (P2-110).
    fn update_magic_sphere(&mut self, effect: &mut MagicEffect, radius: f32, first: i32, last: i32, centre: &Vec3, offset: Option<&Vec3>, rotation: Option<&Vec3>);
    /// `_sumumbofx_entrypoint_8`. Draws the sparkles.
    fn draw_magic_effect(&mut self, effect: &mut MagicEffect, gfx: &mut DisplayList);
    /// `_sumumbofx_entrypoint_9`. Applies the screen tint, by the effect's mode and the camera's distance, into the caller's display list (`bt_render`'s `tint_active_scissor` writes it; P2-111).
    fn apply_magic_tint(&mut self, effect: &mut MagicEffect, gfx: &mut DisplayList);
    /// `_sumumbofx_entrypoint_14`. A frame of the effect: intensity, music volume, time, light.
    fn update_magic_effect(&mut self, effect: &mut MagicEffect);
    /// `_sumumbofx_entrypoint_17`. Starts the effect's mode 0 for a duration (P: the four modes' names).
    fn begin_magic_mode_0(&mut self, effect: &mut MagicEffect, duration: f32);
    /// `_sumumbofx_entrypoint_15`. Starts mode 1.
    fn begin_magic_mode_1(&mut self, effect: &mut MagicEffect, duration: f32);
    /// `_sumumbofx_entrypoint_16`. Starts mode 2.
    fn begin_magic_mode_2(&mut self, effect: &mut MagicEffect, duration: f32);
    /// `_sumumbofx_entrypoint_18`. Starts mode 3.
    fn begin_magic_mode_3(&mut self, effect: &mut MagicEffect, duration: f32);
}

/// A model's vertex effects (`vp/module.c`): a record on the heap per map layer, held
/// by the scene's map model (L7). Owner: group L6.
#[derive(Clone, Debug, PartialEq)]
pub struct VertexEffects { pub _fields_of_the_owner: () }

/// F9. `world::mesh_fx`: the methods 4d adds (group L6). Amended to L6's `MapMeshFxWorld`
/// (P2-103): Q-4b1-7's types (the owner `MeshGroupsRef`, the vertex set
/// `Option<VertexBufferRef>`), the host `MeshEffectHost` (P3-10: the root's actor dispatch
/// passes `MeshEffectHost::ACTOR`), the mask `MapMeshEffectKinds`; the types are L6's.
pub trait MeshFxWorld {
    /// `_idworldmake_entrypoint_4`. Empty: the registry's init.
    fn init_map_mesh_effects(&mut self);
    /// `_idworldmake_entrypoint_3`. Frees every entry of the registry.
    fn free_map_mesh_effects(&mut self);
    /// `_idworldmake_entrypoint_0`. Makes an entry for each mesh id of a model that names an effect, for a host (P2-103, P3-10).
    fn create_mesh_effects(&mut self, owner: MeshGroupsRef, host: MeshEffectHost);
    /// `_idworldmake_entrypoint_2`. Removes the entries of an owner.
    fn remove_mesh_effects(&mut self, owner: MeshGroupsRef);
    /// `_idworldmake_entrypoint_5`. Stores the switch of every entry of an owner (as it comes).
    fn set_mesh_effects_enabled(&mut self, owner: MeshGroupsRef, enabled: i32);
    /// `_idworldmake_entrypoint_6`. As `set_mesh_effects_enabled`, but for the kinds in a mask.
    fn set_mesh_effects_enabled_except(&mut self, owner: MeshGroupsRef, enabled: i32, kinds: MapMeshEffectKinds);
    /// `_idworldmake_entrypoint_7`. Stores the switch of one mesh id of an owner.
    fn set_mesh_effect_enabled(&mut self, owner: MeshGroupsRef, mesh: i32, enabled: i32);
    /// `_idworld_entrypoint_5`. A frame of every enabled entry.
    fn update_map_mesh_effects(&mut self);
    /// `_vpmodule_entrypoint_0`. The vertex effects of one map section; `None` for a section without any; the vertex set and a tint go to the model's copy (P2-103).
    fn new_vertex_effects(&mut self, section: Option<ModelSectionRef>, vertices: Option<VertexBufferRef>, tint: [i32; 3]) -> Option<Box<VertexEffects>>;
    /// `_vpmodule_entrypoint_1`. Frees a section's vertex effects.
    fn free_vertex_effects(&mut self, effects: Box<VertexEffects>, section: Option<ModelSectionRef>);
    /// `_vpmodule_entrypoint_2`. Each enabled entry's update (P2-103).
    fn update_vertex_effects(&mut self, effects: &mut VertexEffects, section: Option<ModelSectionRef>);
    /// `_vpmodule_entrypoint_3`. The draw step: applies the effects to every changed, visible vertex group of the vertex set (P2-103).
    fn apply_vertex_effects(&mut self, effects: &mut VertexEffects, section: Option<ModelSectionRef>, vertices: Option<VertexBufferRef>);
    /// `_vpmodule_entrypoint_4`. Switches the effect with an id on or off; `false` if the section has none with it.
    fn set_vertex_effect_enabled(&mut self, effects: &mut VertexEffects, section: Option<ModelSectionRef>, id: i32, enabled: i32) -> bool;
    // -- R-up for wave 5 and the environments (L6's F15, P2-103)
    /// `_idworldmake_entrypoint_1`. One entry for a mesh id as a given range id.
    fn create_mesh_effect_as(&mut self, owner: MeshGroupsRef, range_id: i32, mesh: i32, host: MeshEffectHost);
    /// `_idworld_entrypoint_0` with `_idglowa_entrypoint_1`. The glow effect of a mesh id; `None` without one.
    fn find_map_glow_alpha(&mut self, mesh: i32) -> Option<MapEffectIndex>;
    fn glow_alpha_level(&mut self, effect: MapEffectIndex) -> f32;
    /// `_idworld_entrypoint_3`. The controller effect of a mesh id, driven through the root's controller functions.
    fn find_map_controller(&mut self, mesh: i32) -> Option<MapEffectIndex>;
    fn map_controller_mut(&mut self, effect: MapEffectIndex) -> &mut ControllerEffect;
    /// `_idworld_entrypoint_4` with `_idwibble_entrypoint_5`. The wibble of an owner's mesh id, and its height offset.
    fn find_map_wibble(&mut self, owner: MeshGroupsRef, mesh: i32) -> Option<MapEffectIndex>;
    fn set_wibble_height_offset(&mut self, effect: MapEffectIndex, offset: i16);
    /// `_idwater_entrypoint_1`. A water effect's height (`bt_render::particles`, §5.5).
    fn water_height(&mut self, effect: MapEffectIndex) -> i16;
}

/// F10. `world::manager`: the methods 4d adds (group L7).
pub trait ManagerWorld {
    /// `_gclevel_entrypoint_3`. Whether a level is open; `true` for a level without a rule.
    fn level_is_open(&mut self, level: LevelId) -> bool;
    /// `_gcsectionDll_entrypoint_4`. The level of a map (4b's `map_level`; listed since two 4d groups call it).
    fn map_level(&mut self, map: MapId) -> LevelId;
}

/// F11. `world::scene`: the methods 4d adds (group L7).
pub trait SceneWorld {
    /// `_gcmapDll_entrypoint_3`. Sets the map model's record up for the current map (P).
    fn init_map_model(&mut self);
}

/// F12. `world::spatial`, the grid's part (`GridWorld` after Q-4b-4): the prop search (group L7).
pub trait GridWorld {
    /// `_gccubesearch_entrypoint_1`. The first node prop with an id, in the cubes around a position first, then anywhere.
    fn first_prop_with_id_near(&mut self, id: i32, position: &Vec3) -> Option<NodePropRef>;
    /// `_gccubesearch_entrypoint_0`. As `first_prop_with_id_near` with an actor's position, or anywhere for no actor [D].
    fn first_prop_with_id_near_actor(&mut self, id: i32, actor: Option<ActorIndex>) -> Option<NodePropRef>;
    /// `_gccubesearch_entrypoint_2`. The position of the first node prop with an id.
    fn prop_position_by_id(&mut self, id: i32) -> Option<IntVec3>;
    /// `_gccubesearch_entrypoint_3`. The same as floats.
    fn prop_position_by_id_float(&mut self, id: i32) -> Option<Vec3>;
    /// `_gccubesearch_entrypoint_5`. The node prop with one of the ids (a list ending at -1) that is nearest to a position, over all cubes (at most 40 are compared) (P2-112).
    fn nearest_prop_with_ids(&mut self, ids: &[i32], position: &Vec3) -> Option<NodePropRef>;
    /// `_gccubesearch_entrypoint_6`. The same over the cubes around the position only (P2-112).
    fn nearest_prop_with_ids_nearby(&mut self, ids: &[i32], position: &Vec3) -> Option<NodePropRef>;
    /// `_gccubesearch_entrypoint_18`. Every node prop of the map with its value, in the cubes' order (the original is a find-next over a cursor the caller keeps).
    fn all_node_props(&mut self) -> Vec<(NodePropRef, i32)>;
    /// `_gccubeDll_entrypoint_7`. The highest value (the top 11 bits of the word +0x10) of any prop of the map.
    fn highest_prop_value(&mut self) -> u32;
}

/// F13. `world::spatial`, the geometry's part (`GeometryWorld`): the map sections (group L7).
pub trait GeometryWorld {
    /// `_gcmapsects_entrypoint_4`. The map section whose box holds a point; -1 for none (4b's `section_at`).
    fn section_at(&mut self, point: &Vec3) -> i32;
    /// `_gcmapsects_entrypoint_5`. Whether a section holds this frame's point; `true` for -1 and for a map without sections (renamed now, with 4b-1's `section_loaded`: P2-34).
    fn section_holds_point(&mut self, section: i32) -> bool;
    /// `_gcmapsects_entrypoint_6`. The highest water level of the sections that hold a point, when the point is more than the band away from it; `None` otherwise (the C's -1.0, O4; P2-113). 4b-1's `section_value_at` maps it to its own form.
    fn section_water_level_at(&mut self, point: &Vec3) -> Option<f32>;
}

/// F14. `world::transit`: the methods 4d adds (group L8).
pub trait TransitWorld {
    /// `_gcgoto_entrypoint_1`. Asks for a warp to a map's exit, unless the warp lock is set; sets the lock.
    fn warp_to(&mut self, map: MapId, exit: i32);
    /// `_gcgoto_entrypoint_14`. Stores the warp lock (as it comes).
    fn set_warp_lock(&mut self, lock: i32);
    /// `_gcgoto_entrypoint_13`. Clears the warp lock (the word beside it, which nothing reads, is dropped: P4-13).
    fn clear_warp_lock(&mut self);
    /// `_gcgoto_entrypoint_8`. A soft reset from the controller: sets the listed warp transition and fades the music out; it does not warp itself, and the two arguments are unused (P4-13).
    fn soft_reset(&mut self, first: i32, second: i32);
    /// `_gcgoto_entrypoint_12`. Empty: transit's part of the world's init.
    fn init_warps(&mut self);
    /// `_gemarkersDll_entrypoint_1`. The entrance marker's id of an entrance number; 0 outside the range (another range in the special sequence).
    fn entrance_marker(&mut self, entrance: i32) -> i32;
    /// `_gcsectionskip_entrypoint_1`. A map exit touched by a player: warps, or blocks the player, by the exit's condition; wave 5's Chuffy passes neither node nor marker (L8's `ExitCondition`; P2-115).
    fn use_map_exit(&mut self, node: Option<NodePropRef>, map: MapId, exit: i32, condition: ExitCondition, marker: Option<MarkerId>) -> i32;
    /// `_surestart_entrypoint_0`. The return point a transformation restarts at: pops or pushes it; it does not warp (4c's `restart_as`; P4-13).
    fn restart_as(&mut self, transformation: crate::c4::types::TransformationId);
    /// `_chchuffycont_entrypoint_3`. The level of the map Chuffy stands in [D: declared without a result].
    fn chuffy_level(&mut self) -> LevelId;
}

/// F15. `subsystems::paths`: the methods 4d adds (group L8).
pub trait PathWorld {
    /// `_glsplinefind_entrypoint_3`. The path with a node exactly at a position (4b's `PathId`; P2-114).
    fn find_path_at_point(&mut self, position: &Vec3) -> PathId;
    /// `_susplinet_entrypoint_16`. Moves a timed spline's time on; at a branch key it jumps by the game flag 0x644.
    fn advance_timed_spline(&mut self, spline: &mut TimedSpline, time: f32, new_time: f32);
    /// `_susplinet_entrypoint_19`. A new timed spline (`TimedSpline::new`), and the game flag 0x644 cleared: the original's one call (P2-114 (b); `reset_timed_spline_branch` is dropped).
    fn new_timed_spline(&mut self, count: i32, vector_channels: i32, scalar_channels: i32) -> TimedSpline;
}

/// F16. `subsystems::physics`: the methods 4d adds (group L9).
pub trait PhysicsWorld {
    /// `_chbounce_entrypoint_0`. Resets the bounce's three spawn values.
    fn init_bounce(&mut self);
    /// `_chbounce_entrypoint_1`. Empty: the bounce's free.
    fn free_bounce(&mut self);
    /// `_chbounce_entrypoint_10`. Whether an actor's bounce is fresh: flying, and young (the opposite of the old reading; P2-09).
    fn bounce_is_fresh(&mut self, actor: ActorIndex) -> bool;
    /// `_sudeflect_entrypoint_1`. Pushes what a mask selects (players, actors, props) out of a cylinder; the mask of what was hit.
    fn keep_out_of_cylinder(&mut self, centre: &Vec3, y_max: f32, y_min: f32, radius: f32, mask: u32) -> u32;
}

/// F17. `subsystems::combat` (group L9; 4a's `CombatWorld` with `apply_hit`).
pub trait CombatWorld {
    /// `func_80108F08`. Applies a matched hit to an actor: the health counter, the knock back, the reactions, the drop (4a §15).
    fn apply_hit(&mut self, victim: MarkerId, attacker: MarkerId, hit: HitMatch);
    /// `_glhittableDll_entrypoint_0`. Builds the index from a marker's kind to its row of the hit table.
    fn init_hit_table(&mut self);
    /// `_glhittableDll_entrypoint_4`. The first rule of the target's row that matches the attacker.
    fn match_hit(&mut self, attacker: MarkerId, target: MarkerId) -> HitMatch;
    /// `_glhittableDll_entrypoint_1`. Matches a pair and sends the hit to both markers; `false` without a row.
    fn resolve_hit(&mut self, attacker: MarkerId, target: MarkerId) -> bool;
    /// `_glhittableDll_entrypoint_3`. The same with a match the caller has.
    fn resolve_matched_hit(&mut self, attacker: MarkerId, target: MarkerId, hit: HitMatch) -> bool;
    /// `_glhittableDll_entrypoint_5`. The player's response to a hit, with the row's default (L9's name; P2-116).
    fn hit_player_response(&mut self, hit: HitMatch) -> i32;
    /// `_glhittableDll_entrypoint_6`. The health counter a hit works on (0 to 2).
    fn hit_health_counter(&mut self, hit: HitMatch) -> i32;
    /// `_glhittableDll_entrypoint_7`. A hit's knock back (5b-1's addition; P2-116).
    fn hit_knock_back(&mut self, hit: HitMatch) -> i32;
    /// `_glhittableDll_entrypoint_8`. The damage a hit does to a player (L9's name; P2-116).
    fn hit_player_damage(&mut self, hit: HitMatch) -> i32;
    /// `_glhittableDll_entrypoint_9`. A hit's damage.
    fn hit_damage(&mut self, hit: HitMatch) -> i32;
    /// `_glhittableDll_entrypoint_10`. A hit's reward (5b-1's addition; P2-116).
    fn hit_reward(&mut self, hit: HitMatch) -> i32;
    /// `func_8010A430`. Whether a beaten actor drops its reward (5b-1's addition; P2-116).
    fn drops_reward(&mut self, actor: ActorIndex) -> bool;
    // `_sumissilehome_entrypoint_0` is `Homing::reset` (T22): no world (P2-117).
    /// `_sumissilehome_entrypoint_5`. A frame's search for a target along the projectile's velocity: an actor of the tracked kind in a cone of a length and a radius, or a player in range (the velocity is the holder's state; P2-117).
    fn search_homing_target(&mut self, projectile: ActorIndex, homing: &mut Homing, velocity: &Vec3, length: f32, radius: f32);
    /// `_sumissilehome_entrypoint_6`. Turns the projectile's velocity towards its target, at once or by the turn rate (P2-117).
    fn steer_homing(&mut self, projectile: ActorIndex, homing: &mut Homing, velocity: &mut Vec3);
    /// `_sufreezy_entrypoint_4`. Shatters an ice block: sound, pieces, damage around it (P: `pieces`).
    fn shatter_ice_block(&mut self, block: MarkerId, pieces: i32);
}
```

#### 5.2.2 Counts

Generated from the declarations and the call graph: per trait or type,
the originals its doc lines name and the groups whose functions call
them (a 4d group, a group of 4c by the caller's module, 4a, a 4b root,
wave 5; "session" and the lower crates where they also call a row).

| Trait or type | Originals named | [D] | (P) | Called by |
|---|---|---|---|---|
| `ClockworkEggFuse` | 4 |  |  | S5, 4c group 1 |
| `SnowballForm` | 1 |  |  | 4c group 1, 4c group 2 |
| `Zoombox` | 16 |  |  | L4, 4b `dialog`, session, wave 5 |
| `OptionMenu` | 8 |  | 1 | L8, session, wave 5 |
| `SplineFollower` | 17 |  | 3 | L1, wave 5 |
| `TimedSpline` | 16 |  | 1 | L1, wave 5 |
| `MagicEffect` | 6 |  | 2 | T2, T3, wave 5 |
| `Homing` | 5 |  |  | T2, T3, 4c group 6 |
| `StepSounds` | 7 |  | 1 | 4c group 4, 4c group 5 |
| `HitMatch` | 1 |  |  | 4c group 4 |
| `PlayerStatesWorld` | 40 | 3 | 5 | L1, S2, S3, S4, S5, T1, T2, T3, 4c group 1, 4c group 2, 4c group 3, 4c group 4, 4c group 5, 4c group 6 |
| `TransformationsWorld` | 16 | 1 | 2 | S3, S5, 4c group 1, 4c group 5, 4c group 6 |
| `CameraWorld` | 34 | 5 | 2 | L2, L3, L4, L7, L8, S1, S2, S3, S4, S5, T2, T3, 4b `camera`, 4c group 1, 4c group 2, 4c group 4, 4c group 6, wave 5 |
| `CutsceneWorld` | 16 |  |  | L1, L3, L4, L7, L8, T2, 4b `cutscene`, 4b `paths`, 4b `world::manager`, bt_render, wave 5 |
| `DialogWorld` | 10 | 1 |  | L4, S2, 4b `dialog`, 4c group 1, session, wave 5 |
| `UiWorld` | 12 |  | 2 | L3, L8, session, wave 5 |
| `ProgressWorld` | 2 |  |  | L2, L7, session, wave 5 |
| `EffectsWorld` | 40 | 1 | 14 | L2, L6, L9, S2, T1, T2, T3, 4b `effects`, 4b `physics`, 4c group 4, 4c group 5, 4c group 6, bt_audio, session, wave 5 |
| `MeshFxWorld` | 13 |  | 3 | L7, 4b `world::manager`, 4b `world::scene`, bt_render |
| `ManagerWorld` | 2 |  |  | L2, L4, L8, L9, 4a, 4b `world::manager`, bt_input, wave 5 |
| `SceneWorld` | 1 |  | 1 | 4b `world::spatial` |
| `GridWorld` | 8 | 1 | 2 | L1, L8, 4b `world::manager`, 4c group 4, 4c group 6, wave 5 |
| `GeometryWorld` | 3 |  |  | 4a, 4b `world::scene`, 4c group 2, wave 5 |
| `TransitWorld` | 9 | 1 | 1 | L2, L4, L7, S1, 4b `world::manager`, 4b `world::triggers`, 4c group 1, 4c group 2, 4c group 3, session, wave 5 |
| `PathWorld` | 2 |  |  | L1, 4c group 6, wave 5 |
| `PhysicsWorld` | 4 |  |  | L7, T3, 4c group 4, wave 5 |
| `CombatWorld` | 10 |  | 2 | L7, T1, T2, T3, 4b `collision`, 4c group 4, 4c group 5, 4c group 6, wave 5 |
| `Player` | 3 |  |  | S5, 4c group 3, 4c group 6 |
| **all** | **306** | **13** | **42** | |

#### 5.2.3 What changes for 4a to 4c

The demand of the earlier plans is fixed in what it asks for; where the
C says otherwise, or where 4d was to give the name, this plan holds (the
callee is 4d's). The earlier plans are corrected with their plan checks.

| # | In the 4a to 4c plans | Becomes | Why |
|---|---|---|---|
| 1 | `PlayerStatesWorld::jump_is_airborne(player) -> bool` (4c F14) | `jump_scratch_word(player) -> i32` | `_bsjump_entrypoint_16` returns the second scratch word of the jump state as it is; the caller tests it (O13: a value "as it is" keeps the integer) |
| 2 | `PlayerStatesWorld::snowball_scale` (4c F14) | `TransformationsWorld::snowball_scale` | the callee is `actors::transformations`'; one trait per callee module (R-up, Q-4b-4's rule) |
| 3 | "`func_80108ED0`, `_glhittableDll_entrypoint_6`, `_9`: `CombatWorld` (4d names the methods)" (4c §5.2.2) | `CombatWorld::hit_health_counter`, `hit_damage`; `func_80108ED0` is no method: it is a `MarkerHandlers<W>` value of `subsystems::combat` behind a `HandlersRef` (§5.1) | `func_80108ED0` returns the address of a table of five handlers; the callers store it as the marker's handlers getter |
| 4 | `CombatWorld::apply_hit` "with §5.4's signature" (4a §15) | `apply_hit(victim: MarkerId, attacker: MarkerId, hit: HitMatch)` | the third argument is the hit table's match (T24); the original takes the two markers |
| 5 | "`_fxsplash_entrypoint_2`: `EffectsWorld` (the first caller, group 5, names the method)" (4c §5.2.2) | `EffectsWorld::spawn_splash(position, size)` | two 4c groups and `effects`' root call it; named here so that they agree |
| 6 | `CameraWorld::first_person_state(camera) -> i32`, `TransitWorld::restart_as(transformation)`, `ProgressWorld::ability_learned` (4c §5.2.2) | confirmed for the first two (`_ncba1p_entrypoint_10`, `_surestart_entrypoint_0`); the third's callee is 4b's root | – |
| 7 | `drone_memory: Option<DroneMemory>`, "an enum declared by 4d" (Q-4c-6) | `DroneMemory` is a struct | one allocation in the game (§4.3) |
| 8 | the player's `Footsteps` block (4c §3.2, row 73) | `Footsteps<W>`: it owns `Option<Box<StepSounds<W>>>` | `fx/step`'s record stores two functions of its holder (R-hook; 4c §3.2's rule for a further hook) |
| 9 | 4b §3.1: one state struct per module, "a group that finds further globals adds them as fields" | each leaf's struct is such a field, declared by the leaf's group in 4d (R-leaf); 4b's group plans leave the leaves' globals out of their structs | the leaves are planned later than the roots |
| 10 | 4b F22: `section_at` (`_gcmapsects_entrypoint_4`), `section_loaded` (5) in `SpatialWorld` | `GeometryWorld`; `section_loaded` renamed `section_holds_point` (P2-34); listed again in §5.2.1 with their contracts from the C | Q-4b-4's split |
| 11 | 4b F20: `map_level` (`_gcsectionDll_entrypoint_4`) | unchanged; listed in §5.2.1 because four 4d groups call it | – |
| 12 | 4b §3.2: the game's block `D_80127630` with three views | a second block of this kind: `D_80127194`, with the map state store's blocks (L7), the warp lock at +0x42C (L8) and the intro's clock at +0x43C to +0x448 (L2). Each part is a field of its leaf's struct in its root's state; the adapters map the parts from the one global | found in `co/sectionstor.c`, `gc/goto.c`, `gl/introsyncDll.c` |
| 13 | 4c §3.4: the lifecycle's free calls `_bababykaz_entrypoint_1`, the init `_bababykaz_entrypoint_2` | T2's functions; both ask the map's option 0x20 (`ManagerWorld::map_has`) and move the fuse's time to and from the player's core (`func_8009EA94`, `func_8009EA14`, 4c's) | from the C |

#### 5.2.4 How 4d reaches the rest: the up-calls two or more 4d groups share — fixed (the rule per kind of callee)

653 functions outside 4d are called by two or more 4d groups
(`upcalls.py`; pure maths, memory and the animation controller's methods
not counted). An earlier interface plan names 256 of them. For the
others the name is not this plan's to give, because the callee has an
owner whose plan gives it; fixed here is where each kind of callee gets
its name, so that two 4d planners do not invent two:

| The callee is | Its Rust name comes from | A 4d planner |
|---|---|---|
| a function of a **ported lower crate** (`bt_audio::sfx`, `bt_audio::music`, `bt_render::particles`, `lighting`, `model`, `sprite`, `camera`, `bt_assets`, `bt_input`, `bt_core::time`) | the port: the item that carries the original as `doc(alias)` (`ported.py <original>` prints it). It is called directly where it needs only state the world hands out through `EngineWorld` (R-lower form 1: the particles' `EmitterManager`, the sounds' sources, the light list, the random numbers), else through the lower module's service trait of 4a and 4b (`SoundWorld`, `MusicWorld`, `ParticleWorld`, `LightingWorld`, `ModelRenderWorld`, `SpriteWorld`, `ViewWorld`, `ModelWorld`), whose method takes the ported function's name | uses the port's name and its types (`SourceId`, `EmitterId`, `LightId`); adds a missing service method under that name |
| a block, player or roster method of **the player's core** (4c levels 1 to 3: the animation block's play functions, the physics' setters, the stick's zones, the hit spheres' sizes, the step timers) | the 4c group plan of the block's owner (4c §3.2). 4c's interface plan names only what two 4c groups, 4a or 4b share; 211 further callees of the player's core are shared by 4d groups alone | takes the name from the owner's unit plan. **The planners of S1 to S5 and T1 to T3 start when the six 4c group plans exist** (Q-4d-12) |
| a world function of the player's core (level 4) | a method of the callee module's service trait (4c §5.2.1; R-up for the missing ones) | greps 4c's interface plan and group plans, then the other 4d plans; adds the method if none has it |
| a function of **the framework** (4a) | 4a's interface plan and its three groups' plans (`plans/4a/g1` to `g3`); directly through `ActorWorld` where its only bound is that (4b §5.1), else `FrameworkWorld` | greps them; the kit's functions (`_subaddiefind_entrypoint_2`, `_subaddieaudioloop_entrypoint_4`) are group 3's |
| a function of **a 4b root** that 4b's interface plan does not name (43, below) | the 4b group plan of the root, or by R-up the first 4d plan that needs it | greps; the table below says which groups will meet |
| a function of **wave 5** (20, below) | an up-call: the core cannot call the content crate. The calling 4d group declares the method in a trait named after the callee's module, in the core (`MinigameWorld` for `subsystems::minigame`, 4b §5.1); the concrete `World` of `bt_game` forwards it | names it by R-up; this list is the demand on wave 5's interface plan |

The callees of 4b roots, the session and the collectibles that two or
more 4d groups call and no earlier interface plan names (generated):

| Module | Callees no earlier interface plan names (the 4d groups that call each) |
|---|---|
| `collectibles` | `func_800D0018` (L4 S2), `func_800D035C` (L4 L8) |
| `collectibles::glowbo` | `chglowbo_entrypoint_6` (T2 T3) |
| `session` | `func_800A819C` (L3 L4), `func_800D389C` (L4 L7), `func_800D395C` (L2 L4 L7 L8) |
| `session::replay` | `gcfrontend_entrypoint_13` (L2 L4), `gcfrontend_entrypoint_9` (L2 L4) |
| `subsystems::camera` | `func_800A4D6C` (T1 T2 T3), `func_800A4DFC` (S1 S2 S3 S4), `func_800A5630` (L1 L7), `func_800A5854` (L1 L2), `func_800A940C` (L1 S5 T1 T3), `func_800A946C` (L4 L5 L7), `func_800E144C` (L2 T3), `func_800E1610` (L5 S1 T3), `func_8010FD38` (L8 S5), `func_8010FFB0` (L1 L2), `func_80111590` (L1 S5), `func_801124D0` (L1 S1) |
| `subsystems::collision` | `func_80109BEC` (T2 T3) |
| `subsystems::dialog` | `func_800C05B8` (L3 L8), `func_800C0658` (L3 S1) |
| `subsystems::effects` | `func_8009FBB0` (S3 S4 T1), `func_8009FC34` (S3 T1), `func_8009FC80` (S1 S2), `func_8009FD24` (S3 T1) |
| `subsystems::paths` | `func_80105BE0` (L2 L8) |
| `subsystems::physics` | `func_8010AA78` (T1 T2 T3), `func_8010B990` (T1 T2 T3) |
| `subsystems::progress` | `func_800DA3B8` (L4 L6 L7 L8 T2 T3), `func_800DA564` (L4 L8) |
| `subsystems::ui` | `func_800A16BC` (S4 S5) |
| `world::manager` | `func_800EA334` (L2 L7 L8) |
| `world::scene` | `func_800BEB28` (L7 L9), `func_800BF744` (L2 L7), `func_800BFCD0` (L2 L7) |
| `world::transit` | `func_8009EBD0` (L8 T3), `func_800A05DC` (S2 T3), `func_800A7990` (L2 L8), `func_800A7AD4` (L4 L8), `func_800A8230` (L2 L8), `func_800A8264` (L2 L8) |

The functions of wave 5's modules that 4d calls (generated; any number
of groups):

| Module (wave 5) | Callees | Called by |
|---|---|---|
| `actors::enemies::gargoyle` | `_subaddieaudioloop_entrypoint_4` | L5, L6, L8, T3 |
| `actors::npc::mumbo` | `chnewmumbo_entrypoint_0` | L5 |
| `actors::npc::skivvy` | `chfactoryworkerdirty_entrypoint_1`, `chfactoryworkerdirty_entrypoint_2`, `chfactoryworkerdirty_entrypoint_3` | T1 |
| `interactables::coin_box` | `chfaircoinbox_entrypoint_0`, `chfaircoinbox_entrypoint_1` | T1 |
| `interactables::mumbo_pad` | `chmumbopad_entrypoint_0` | T2, T3 |
| `subsystems::minigame::canary_mary_race` | `chhandcart_entrypoint_1` | S2 |
| `subsystems::minigame::saucer_of_peril` | `chflysaucer_entrypoint_0` | S2 |
| `subsystems::minigame::sub_game` | `susubgame_entrypoint_0`, `susubgame_entrypoint_12`, `susubgame_entrypoint_4`, `susubgame_entrypoint_5` | L4 |
| `world::environments::grunty_industries::tannoy` | `chmrtannoy_entrypoint_0` | L8 |
| `world::environments::hailfire_peaks::hot_pool` | `chhotwaterpoolbits_entrypoint_5` | L5, L8 |
| `world::environments::jolly_rogers_lagoon::map_sections` | `gcmapsects_lagoonbot_entrypoint_0`, `gcmapsects_lagoonmid_entrypoint_0`, `gcmapsects_lagoontop_entrypoint_0` | L7 |
| `world::environments::mayahem_temple::targitzan_temple` | `sutempleboss_entrypoint_0` | L8 |

The summary per callee module (generated):

| Callee module | Callees two or more 4d groups call | Named by an earlier interface plan | Not |
|---|---|---|---|
| `actors::enemies::gargoyle` | 1 | 1 | 0 |
| `actors::framework` | 49 | 26 | 23 |
| `actors::framework::kit` | 16 | 6 | 10 |
| `actors::framework::props` | 2 | 1 | 1 |
| `actors::player::abilities` | 29 | 12 | 17 |
| `actors::player::api` | 23 | 22 | 1 |
| `actors::player::appearance` | 46 | 15 | 31 |
| `actors::player::collision` | 38 | 11 | 27 |
| `actors::player::effects` | 33 | 6 | 27 |
| `actors::player::input` | 43 | 19 | 24 |
| `actors::player::lifecycle` | 16 | 12 | 4 |
| `actors::player::movement` | 76 | 22 | 54 |
| `actors::player::party` | 11 | 9 | 2 |
| `actors::player::state_machine` | 52 | 34 | 18 |
| `actors::player::vitals` | 12 | 6 | 6 |
| `bt_assets::anim` | 1 | 1 | 0 |
| `bt_assets::cache` | 1 | 1 | 0 |
| `bt_assets::level` | 2 | 0 | 2 |
| `bt_assets::model` | 4 | 1 | 3 |
| `bt_assets::text` | 3 | 0 | 3 |
| `bt_assets::texture` | 1 | 0 | 1 |
| `bt_audio::music` | 9 | 2 | 7 |
| `bt_audio::sfx` | 20 | 3 | 17 |
| `bt_core::collections` | 2 | 0 | 2 |
| `bt_core::time` | 7 | 5 | 2 |
| `bt_input::controller` | 5 | 0 | 5 |
| `bt_render::camera` | 13 | 2 | 11 |
| `bt_render::effects` | 4 | 1 | 3 |
| `bt_render::gfx` | 1 | 1 | 0 |
| `bt_render::lighting` | 12 | 0 | 12 |
| `bt_render::model` | 16 | 5 | 11 |
| `bt_render::occlusion` | 2 | 0 | 2 |
| `bt_render::particles` | 14 | 4 | 10 |
| `bt_render::sprite` | 13 | 0 | 13 |
| `collectibles` | 2 | 0 | 2 |
| `collectibles::glowbo` | 1 | 0 | 1 |
| `interactables::mumbo_pad` | 1 | 0 | 1 |
| `session` | 5 | 2 | 3 |
| `session::multiplayer` | 1 | 1 | 0 |
| `session::replay` | 2 | 0 | 2 |
| `subsystems::camera` | 17 | 5 | 12 |
| `subsystems::cheats` | 1 | 1 | 0 |
| `subsystems::collision` | 7 | 6 | 1 |
| `subsystems::cutscene` | 1 | 1 | 0 |
| `subsystems::dialog` | 3 | 1 | 2 |
| `subsystems::effects` | 4 | 0 | 4 |
| `subsystems::paths` | 3 | 2 | 1 |
| `subsystems::physics` | 2 | 0 | 2 |
| `subsystems::progress` | 8 | 6 | 2 |
| `subsystems::ui` | 2 | 1 | 1 |
| `world::environments::hailfire_peaks` | 1 | 0 | 1 |
| `world::manager` | 3 | 2 | 1 |
| `world::scene` | 4 | 1 | 3 |
| `world::spatial` | 2 | 2 | 0 |
| `world::transit` | 6 | 0 | 6 |
| **all** | **653** | **259** | **394** |

### 5.3 The pattern — fixed

Compiled in `workers/p4d/scratch/src/pattern.rs`, with real bodies. 4c's
§5.3 (read into locals, write through `player_mut`, nothing borrowed
across a call that takes the world, the player looked up again after a
change of state) holds for every state and transformation; 4b's §5.3
for every leaf. The cases 4d adds:

1. **A plain state** (`turn_*`): the three hooks, the scratch views, the
   getter as a `match`, a thin hook for an entry that is 4c's default
   answer.
2. **A family with a session, wrapping the drone** (`*_bee_session`,
   `bee_drone_*`): the class test reads the state table from the roster
   and the state block from the player; the wrapped state's hooks are
   service methods.
3. **The family's memory** (`*_flight_session`, `queue_flap`): made and
   dropped by assignment, read through the variant's view.
4. **`state_hook`**: the `match` over the states with the bundle of all
   bundles as its bound.
5. **A transformation's block** (`BeeForm::set_sting`, `update`; the
   clockwork's player methods): block methods take values, never the
   world; a player method is declared in the transformation's module.
6. **R-leaf and R-object** (`update_pause_menu`): the leaf's state
   through the root's state trait; a record taken out of it for a call
   that takes the world, and put back.
7. **A record in a kind's state** (`update_projectile`): handed to the
   library beside the world (4a §4.6).
8. **Two players' memories** (`link_clockwork`, P2-120): one after the other.

```rust
//! §5.3 of the interface plan 4d: the patterns, with real bodies, so that the
//! borrow structure and the bounds are checked. Nothing here is a ported
//! function; the names say which original each case is shaped after.

use crate::blocks::*;
use crate::c4::player::*;
use crate::c4::traits::{PlayerInputWorld, StateMachineWorld, StateTableWorld};
use crate::c4::types::*;
use crate::memory::*;
use crate::objects::*;
use crate::traits::*;
use bt_input::mapping::ControllerButton;

// ------------------------------------------------------------ 1. a plain state

/// A family's bound bundle (4a group 1's form): a trait with a blanket
/// implementation, named `<Family>Bounds`, private to the family's module.
pub trait TurnBounds: PlayersState + StateMachineWorld + PlayerInputWorld {}
impl<W: PlayersState + StateMachineWorld + PlayerInputWorld> TurnBounds for W {}

/// Case 1, `bsturn_entrypoint_0`: an enter hook. The state's own words are views
/// of the scratch (`StateScratch`), named in the family's module.
pub fn turn_enter<W: TurnBounds>(world: &mut W, player: PlayerSlot) {
    world.set_modes(player, PlayerAnimUpdateMode(1), YawUpdateMode(1), TurnMode(2), PlayerPhysicsMode(3));
    let speed = world.player(player).physics.horizontal_speed();
    let scratch = &mut world.player_mut(player).scratch;
    *turn_entry_speed_mut(scratch) = speed;
    *turn_frame_mut(scratch) = 0;
}
/// `bsturn_entrypoint_1`: an update hook; it ends with the one `set_state`.
pub fn turn_update<W: TurnBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    {
        let Player { physics, scratch, .. } = world.player_mut(player);
        physics.set_target_speed(*turn_entry_speed_mut(scratch) * 0.5);
        let frame = turn_frame_mut(scratch);
        *frame = frame.wrapping_add(1);
    }
    if world.button_held(player, ControllerButton::Z) {
        next = PlayerStateId(7);
    }
    if world.button_pressed(player, ControllerButton::A) {
        next = world.jump_state(player);
    }
    world.set_state(player, next);
}
/// `bsturn_entrypoint_2`: an exit hook.
pub fn turn_exit<W: TurnBounds>(world: &mut W, player: PlayerSlot) {
    let p = world.player_mut(player);
    let yaw = p.yaw.get() - 180.0;
    p.yaw.set(yaw);
    p.roll.set_ideal(0.0);
}
/// The scratch views of the turn state: +0x15C is its frame counter, +0x16C the speed at entry.
fn turn_frame_mut(scratch: &mut StateScratch) -> &mut u32 { &mut scratch.words[0] }
fn turn_entry_speed_mut(scratch: &mut StateScratch) -> &mut f32 { &mut scratch.floats[0] }

/// `bsturn_entrypoint_3`: the state's getter. The original's table of four
/// functions is this `match` (R-hook); the interrupt hook is a function of
/// 4c's state machine, named through a thin hook of the family.
pub fn turn_hook<W: TurnBounds>(script: StateScript) -> Option<StateHook<W>> {
    match script {
        StateScript::Exit => Some(turn_exit::<W>),
        StateScript::Enter => Some(turn_enter::<W>),
        StateScript::Update => Some(turn_update::<W>),
        StateScript::Interrupt => Some(answer_interrupt_carrying_hook::<W>),
    }
}
/// How a getter names a default answer of 4c (`func_8009AB78`, `func_80099B94`,
/// `func_80099AA8`): a hook that calls the state machine's service method.
pub fn answer_interrupt_carrying_hook<W: StateMachineWorld>(world: &mut W, player: PlayerSlot) {
    world.set_state(player, PlayerStateId::NONE); // stands for `world.answer_interrupt_carrying(player)`
}

// ------------------------------------------- 2. a family with a session, and the drone

pub const BEE_CLASS: StateClass = StateClass(1);

pub trait BeeBounds: PlayersState + StateMachineWorld + PlayerStatesWorld {}
impl<W: PlayersState + StateMachineWorld + PlayerStatesWorld> BeeBounds for W {}

/// Case 2, `bsbee_entrypoint_1`: the session's set-up, skipped when the previous
/// state is of the family's class.
pub fn enter_bee_session<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    let inside = {
        let table = &world.players().state_table;
        world.player(player).state.previous_is(table, BEE_CLASS)
    };
    if !inside {
        let p = world.player_mut(player);
        // `_babee_entrypoint_4` resets three fields (the index, the cooldown, entry 0);
        // the others carry over (P2-123; T2's `BeeForm::reset_sting`).
        p.bee.reset_sting();
        p.flags.set(PlayerFlagId(3));
        p.flags.set(PlayerFlagId(4));
    }
}
/// `bsbee_entrypoint_0`: the session's end, skipped when the next state is of the class.
pub fn leave_bee_session<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    let inside = {
        let table = &world.players().state_table;
        world.player(player).state.next_is(table, BEE_CLASS)
    };
    if !inside {
        let p = world.player_mut(player);
        p.flags.clear(PlayerFlagId(3));
        p.flags.clear(PlayerFlagId(4));
    }
}
/// The bee's drone state: its hooks wrap the shared drone state's, which are
/// another group's functions and so service methods (one stub each).
pub fn bee_drone_enter<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    enter_bee_session(world, player);
    world.drone_enter(player);
}
pub fn bee_drone_update<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_update(player);
}
pub fn bee_drone_exit<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_exit(player);
    leave_bee_session(world, player);
}
/// A hook that is another group's function as it is: a thin hook of the family.
pub fn bee_drone_interrupt<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_interrupt(player);
}
pub fn bee_drone_hook<W: BeeBounds>(script: StateScript) -> Option<StateHook<W>> {
    match script {
        StateScript::Exit => Some(bee_drone_exit::<W>),
        StateScript::Enter => Some(bee_drone_enter::<W>),
        StateScript::Update => Some(bee_drone_update::<W>),
        StateScript::Interrupt => Some(bee_drone_interrupt::<W>),
    }
}

// ------------------------------------------------------------ 3. the state memory

/// Case 3, `func_808000F0_bsbfly` / `func_80800188_bsbfly`: the family's memory is
/// made when the session begins and dropped when it ends.
pub fn enter_flight_session<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).state_memory = Some(StateMemory::Flight(FlightMemory::default()));
}
pub fn leave_flight_session<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).state_memory = None;
}
/// A state of the family reads and writes its memory through the variant's view.
pub fn queue_flap<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let memory = world.player_mut(player).state_memory.as_mut().expect("the flight session holds a memory").flight_mut();
    memory.flap_queued = 1;
}
/// Case 9, `bsfirstp_entrypoint_28`: two players' memories; values are read from
/// one and written to the other, no two `&mut Player` exist (4c §5.3 step 7).
pub fn link_clockwork<W: PlayersState>(world: &mut W, player: PlayerSlot, other: PlayerSlot) {
    world.player_mut(player).state_memory.as_mut().expect("first person").first_person_mut().clockwork_child = other;
    world.player_mut(other).state_memory.as_mut().expect("first person").first_person_mut().clockwork_owner = player;
}

// ------------------------------------------------------- 4. the state table's hooks

/// Stand-ins for two of group 3's state constants (the values are not the table's).
pub const TURN: PlayerStateId = PlayerStateId(1001);
pub const BEE_DRONE: PlayerStateId = PlayerStateId(1002);

/// Everything the families' getters ask of the world, in one bound for the table.
pub trait AllStateBounds: TurnBounds + BeeBounds {}
impl<W: TurnBounds + BeeBounds> AllStateBounds for W {}

/// Case 4, the getter column of `D_80117F30`: `player::states::state_hook`. One arm
/// per row with a getter (391), in the table's order; a row without a getter and
/// every other id answer `None`. The concrete `World` forwards
/// `StateTableWorld::state_hook` to it.
pub fn state_hook<W: AllStateBounds>(state: PlayerStateId, script: StateScript) -> Option<StateHook<W>> {
    match state {
        TURN => turn_hook::<W>(script),
        BEE_DRONE => bee_drone_hook::<W>(script),
        _ => None,
    }
}

// ----------------------------------------------------- 5. a transformation's block

impl BeeForm {
    /// `_babee_entrypoint_4`: the session's reset of the block: the index, the cooldown and
    /// entry 0 (the ground sting); entry 1 carries over (P2-123; T2 writes the body).
    pub fn reset_sting(&mut self) { todo!() }
    /// `_babee_entrypoint_7`: a block method (level 1): no world.
    pub fn set_sting(&mut self, speed: f32, cooldown: f32, range: f32) {
        self.settings[self.index as usize] = StingSettings { speed, cooldown, range };
    }
}
/// `_babee_entrypoint_8`: a block's update that needs the frame time takes it as a
/// value, so that it stays a block method.
impl BeeForm {
    pub fn update(&mut self, frame_time: f32) {
        if 0.0 < self.cooldown {
            self.cooldown -= frame_time;
        }
    }
}
/// A function of a transformation that touches blocks of other modules and
/// nothing else is a player method (level 2), declared in the transformation's
/// module (the clockwork Kazooie's three).
pub trait ClockworkInput { fn lock_clockwork_input(&mut self); fn unlock_clockwork_input(&mut self); fn request_clockwork_detonation(&mut self); }
impl<W> ClockworkInput for Player<W> {
    /// `_bababykaz_entrypoint_13`. Sets flag 0x34 and locks the stick and the buttons.
    fn lock_clockwork_input(&mut self) { self.flags.set(PlayerFlagId(0x34)); }
    /// `_bababykaz_entrypoint_14`. Clears flag 0x34 and unlocks the stick and the buttons.
    fn unlock_clockwork_input(&mut self) { self.flags.clear(PlayerFlagId(0x34)); }
    /// `_bsbabykaz_entrypoint_13`. Asks for the detonation (the byte +0x01 of the fuse becomes 1).
    fn request_clockwork_detonation(&mut self) { self.egg_fuse.set_detonation(1); }
}

// ------------------------------------------------------------- 6. R-object, R-leaf

/// A stand-in for a 4b state trait and a leaf's state inside the root's struct.
pub struct Hud { pub pause: PauseMenu }
pub struct PauseMenu { pub title: Option<Box<Zoombox>>, pub alpha: i16 }
pub trait UiState { fn hud(&self) -> &Hud; fn hud_mut(&mut self) -> &mut Hud; }

/// Case 6, R-leaf and R-object (`gcnewpause`'s update): a leaf reads and writes
/// its part of the root's state through the root's state trait; an object it
/// holds is taken out for a call that takes the world, and put back.
pub fn update_pause_menu<W: UiState + DialogWorld>(world: &mut W) {
    let alpha = world.hud().pause.alpha;
    if let Some(mut title) = world.hud_mut().pause.title.take() {
        title.set_alpha(alpha); // an object method: no world
        world.update_zoombox(&mut title); // the owner's world function: a service method
        world.hud_mut().pause.title = Some(title);
    }
}

/// Case 7, R-object in a kind's state (4a §4.6): a projectile's homing is copied
/// out of the kind's state, handed to the library beside the world, stored back; the
/// velocity is the holder's state too (P2-117).
pub fn update_projectile<W: CombatWorld>(world: &mut W, projectile: bt_game_core::actors::framework::array::ActorIndex, homing: &mut Homing, velocity: &mut bt_core::math::vec3::Vec3) {
    world.search_homing_target(projectile, homing, velocity, 0.0, 0.0);
    world.steer_homing(projectile, homing, velocity);
}

/// A world for the bounds: the generic functions can be instantiated.
pub fn instantiate<W>(world: &mut W)
where
    W: AllStateBounds + StateTableWorld + UiState + DialogWorld + CombatWorld,
{
    let hook = state_hook::<W>(TURN, StateScript::Enter);
    if let Some(hook) = hook {
        hook(world, PlayerSlot(0));
    }
    enter_flight_session(world, PlayerSlot(0));
    queue_flap(world, PlayerSlot(0));
    leave_flight_session(world, PlayerSlot(0));
    link_clockwork(world, PlayerSlot(0), PlayerSlot(1));
    update_pause_menu(world);
    world.player_mut(PlayerSlot(0)).lock_clockwork_input();
}
```

### 5.4 Shared functions — fixed (name, home, signature, contract)

A function of 4d is **shared** if a function of another 4d group, of 4a
to 4c or of a lower crate calls it, or a table of initialised data
outside its group names it (`groups.py shared`, `classify.py`). There
are 504; each is in exactly one place:

```
rows A+B: 335 {'named': 305, 'earlier': 25, 'left C': 111, 'left S': 58, 'step': 5} missing: 0
[D]: 13  (P): 46  originals named: 345
```

- **named in §4.2, §4.4, §5.2.1 or §5.3** (305): a block or object
  method, a player method, or a trait method, with its original in the
  doc line. These are all functions that another 4d group calls (229)
  and all that 4a to 4c call from outside the leaf's own root (the rest).
- **named by 4b's plan** (25): the methods of 4b §5.2.1 that stand for a
  leaf's function (`props_with_id`, `nearest_prop`, `cutscene_runs`,
  `fix_camera`, `update_bounce`, ...); `check.py` holds the list.
- **steps of the lifecycle** (5): §4.2.
- **left to R-up** (169): §5.5.

Each contract was written from the function's body. **[D]** (14 rows):
an `int` function without a `return`, a K&R function that passes on
arguments it does not declare, a function declared without a result
whose callers use one, or an empty function whose callers pass
arguments; the owner confirms from the assembly and the signature stands
as written (Q-4a-14). **(P)** (76 rows): the name or a parameter rests
on an offset or on what a caller passes, because the function's meaning
is in callees not read for this plan; the owner renames it in its unit
plan and the callers' planners use the new name (Q-4d-10). Parameters
that are only tested are `bool` (O1); "as it comes" and "as it is" mark
a value that is stored or handed out unchanged.

Where a signature leaves the original's (fixed):

- **Pointers into state become typed references** (O14): a camera is
  `Option<CameraRef>` (the original passes the camera object of a
  player, NULL-tested by the callee's root), an actor `ActorIndex`, a
  marker `MarkerId`, a node prop `NodePropRef`, a layer of a model
  `ModelSectionRef`.
- **Results are returned** (O6): `first_person_profile_values`,
  `first_person_view_model_placement`, `step_sound_for`,
  `prop_position_by_id`, `section_water_level_at` (P2-113); none has a stop point
  between its stores.
- **`all_node_props`** replaces a find-next with a cursor in five
  out-parameters (planner brief §5.3): the props in the cubes' order.
- **A K&R callee that takes the caller's registers** (`stand_next_state`,
  `apply_walk_speed`, `snowball_size_for_health`, `spawn_flat_splash`,
  `reset_player_camera`, P2-105) gets the parameters the callee reads
  [D].
- **The four sizes** (`_suspline_entrypoint_18`, `_susplinet_entrypoint_18`,
  the blocks' size functions, the allocation sizes of the memories) are
  dropped with the layout (D-20).

### 5.5 Left to R-up — fixed (the rule), listed (the functions)

169 shared functions are not named by this plan, because the caller is
not a second 4d group and not the core outside the leaf's root:

- **C, the leaf's own root only** (111): a 4b root calls its leaf (the
  camera's modes, the dialog's `exec`, the infobar, the pause menu, the
  cube grid, the zone bounds, the map sections, the sky, the path
  loader). By R-leaf the call is a method of the root's service trait;
  the 4b group that plans the root and the 4d group that plans the leaf
  name it by R-up (whichever plan is written first; the second greps).
  Where the root's table of hooks names the leaf's function (the camera
  modes), the root's plan fixes the hook's signature.
- **S, the session or a lower crate only** (58): `bt_game::session`
  (the game select, the save and load, the settings) calls the save
  slots, the settings, the option menu and the zoombox; a lower crate
  calls up through its own environment trait, which the port has
  already: `bt_audio::music` (the map section at a point,
  `_gcmapsects_entrypoint_7`), `bt_render::particles`
  (`_fxsparkle_entrypoint_2`, `_3`, `_idwater_entrypoint_1`),
  `bt_render::animation` and `bt_render::effects::transition` (the
  scaled frame time, also a `CutsceneWorld` method here),
  `bt_input::playback` (`map_level`). The owner of the callee checks the
  lower crate's trait method against the C when it ports the function;
  the session's planner names its methods by R-up.

A further 160 functions of 4d are called only by wave 5 (`groups.py
w5`); wave 5's planners add their methods by R-up, in the trait of the
callee's module, as object methods where the callee touches only a
record of §4.4.

| Group | Module | TU | Functions | Called by |
|---|---|---|---|---|
| L1 | `camera::modes::first_person` | `nc/ba/1p.c` | 1, 3, 5, 13 | camera |
| L1 | `camera::modes::fixed_pos_rot` | `nc/fixposrot.c` | 0, 1, 2, 6, 9 | camera |
| L1 | `camera::modes::spline` | `nc/ba/spline.c` | 1, 5, 6, 8 | camera |
| L1 | `camera::modes::string` | `nc/ba/string.c` | 4 | camera |
| L1 | `camera::modes::target` | `nc/ba/target.c` | 4, 5 | camera |
| L1 | `camera::modes::waypoint` | `nc/ba/waypoint.c` | 1 | camera |
| L1 | `camera::node_db` | `ca/dbmgrDll.c` | 0, 1, 2 | camera |
| L1 | `camera::player_camera` | `pl/camera.c` | 2, 3, 4, 5, 6, 7 | camera, wave 5 |
| L1 | `camera::pod` | `nc/pod.c` | 0, 1, 2, 14 | camera |
| L1 | `camera::start` | `nc/start.c` | 0 | camera |
| L1 | `camera::node_db` | `ca/dbfunc.c` | 0, 2 | session::game_select, wave 5 |
| L2 | `cutscene::director` | `gl/cutDll.c` | 12 | cutscene, wave 5 |
| L2 | `cutscene::director` | `gl/cutDll.c` | 2, 3 | session |
| L3 | `dialog::camera` | `gc/dialog/camera.c` | 10 | dialog |
| L3 | `dialog::exec` | `gc/dialog/exec.c` | 0, 1, 2, 3, 5, 6, 7, 8, 9, 10 | dialog |
| L3 | `dialog::state` | `gc/dialog/Dll.c` | 0 | dialog |
| L3 | `dialog::camera` | `gc/dialog/camera.c` | 3 | session::bottles_revenge, wave 5 |
| L3 | `dialog::zoombox` | `gc/zoombox.c` | 7, 10, 12, 15, 16, 17, 18, 19 | session::game_select, wave 5 |
| L4 | `progress::save_data` | `gl/gamedata.c` | 3 | progress, wave 5 |
| L4 | `ui::infobar` | `sc/infobar.c` | 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 16, 21, 22, 23, 24 | ui |
| L4 | `ui::pause_menu` | `gc/newpause.c` | 0, 1, 2, 3 | ui |
| L4 | `progress::fixups` | `gc/gamefix.c` | 0 | session::game_init |
| L4 | `progress::global_settings` | `gl/obaldata.c` | 0 | session |
| L4 | `progress::global_settings` | `gl/obalsettings.c` | 1, 4, 6, 7, 8 | session, session::game_select |
| L4 | `progress::save_data` | `gl/gamedata.c` | 0, 1, 2 | session |
| L4 | `progress::save_slots` | `gl/savegame.c` | 0, 1, 2, 3, 4, 7, 8, 9, 10 | session, session::game_select |
| L4 | `ui::option_menu` | `gc/newoption.c` | 13, 17, 18, 19, 20, 21, 22, 23, 24, 36, 37, 38, 39, 41, 43, 45, 48 | session::game_select, wave 5 |
| L5 | `effects::water::ripple` | `fx/ripple.c` | 1 | effects |
| L5 | `effects::sparkle` | `fx/sparkle.c` | 2, 3 | bt_render::particles |
| L6 | `world::mesh_fx::bounce` | `id/bounce.c` | 6, 7 | world::mesh_fx |
| L6 | `world::mesh_fx::water` | `id/water.c` | 1 | bt_render::particles |
| L7 | `world::manager::lifecycle` | `gs/worldDll.c` | 1, 2, 3 | world::manager |
| L7 | `world::manager::map_state_store` | `co/sectionstor.c` | 3 | world::manager |
| L7 | `world::scene::map_model` | `gc/mapDll.c` | 1, 4, 6 | world::scene |
| L7 | `world::scene::map_sections` | `gc/mapsects.c` | 8, 9, 17, 18, 19, 24 | world::scene |
| L7 | `world::scene::props` | `gs/propprop.c` | 2, 3 | world::scene |
| L7 | `world::scene::sky` | `gc/skyDll.c` | 0, 1, 2 | world::scene |
| L7 | `world::spatial::cube_grid` | `gc/cubeDll.c` | 0, 1, 2, 3, 4, 5, 6 | world::spatial |
| L7 | `world::spatial::map_sections` | `gc/mapsects.c` | 20, 21, 22, 23, 26 | world::spatial |
| L7 | `world::spatial::zone_bounds` | `gc/boundDll.c` | 0, 1, 2, 3, 4, 5, 6, 7, 8 | world::spatial |
| L7 | `world::manager::level` | `gc/level.c` | 0, 1 | session, world::manager |
| L7 | `world::manager::map_load` | `gc/sectionDll.c` | 0, 1 | session, world::manager |
| L7 | `world::manager::map_state_store` | `co/sectionstor.c` | 2 | none::replaced_by_std |
| L7 | `world::spatial::map_sections` | `gc/mapsects.c` | 7 | bt_audio::music |
| L8 | `paths::loader` | `gl/spline/Dll.c` | 0, 1, 2 | paths |
| L8 | `paths::node_events` | `gl/spline/node.c` | 1 | paths |
| L8 | `paths::script` | `gl/spline/cs.c` | 1 | paths |

## 6. Near copies inside 4d

Measured with `pairs.py` (functions of six lines or more; a function
counts as copied if its body, with names and symbols replaced, agrees
with one of the other TU to 70 percent or more) for every pair of state
TUs and for the pairs of leaves whose names suggest a copy. ARCHITECTURE
§4.13 names five pairs; the measurement confirms three of them, weakens
two, and adds others.

### 6.1 Fixed: one parameterised module (the evidence is clear)

| Pair | Copied | Group | Becomes |
|---|---|---|---|
| `bs/tntswim.c`, `bs/vanswim.c` | 12 of 12 functions each | T1 | one module `transformations::vehicle_swim` (the name is T1's) with the states' hooks generic over a parameter struct (the callees of `bs/tnt.c` or `bs/van.c`, the animations, the states handed over to); each original keeps its entry point with both `doc(alias)` names where the bodies agree, and its own where they differ |
| `bs/beggass.c`, `bs/begghead.c` | 3 of 3 | S2 | one module for the pair's two egg states, the direction as the parameter |
| `bs/kaz/eggass.c`, `bs/kaz/egghead.c` | 3 of 3 | S2 | the same for Kazooie alone; whether the pair's and Kazooie's (2 of 3 copied) are one module with a second parameter is S2's decision (preferred: yes) |
| `id/flash.c`, `id/flashbaddie.c` | 2 of 2 | L6 | one mesh effect with the difference as a parameter |

The rule for each (PORTING_GUIDE §6.7, planner brief §5.3): the planner
states per function whether the two are duplicates (one item, both
aliases) or copies that differ (two entry points over one planned
helper), and what the difference is. The two original getters stay two
getters: each is a row of the state table.

### 6.2 A question: partly copied (Q-4d-6)

| Pair | Copied functions (lines) | Group |
|---|---|---|
| `bs/bfly.c`, `bs/kaz/fly.c` | 17 of 32 and 17 of 28 (about two thirds of the lines) | S3 |
| `bs/trexlarge.c`, `bs/trexsmall.c` | 20 of 35 and 24 of 37 (a good half) | T3 |
| `bs/van.c`, `bs/washer.c` | 14 of 31 and 15 of 34 (under half) | T1 |
| `bs/kaz/paddle.c`, `bs/mum/swim.c` | 8 of 14 and 8 of 13 (about 60 percent) | S3 |
| `bs/crouch.c`, `bs/kaz/crouch.c`; `bs/bkflamethrower.c`, `bs/kaz/flamethrower.c` | 2 of 5 and 2 of 4 (most of the lines); 3 of 3 and 2 of 3 | S2 |
| `sc/custom.c`, `sc/custom_big.c`; `id/wibble.c`, `vp/wibble.c` | 8 of 13 and 7 of 8; 3 of 5 and 3 of 6 | L4; L6 |

Until Q-4d-6 is answered the plan assumes: **separate modules, the
copied functions as shared helpers** of the group (one function with
the difference as parameters, called by both families' hooks), planned
by the group's planner after its full read. That is why each pair is in
one group.

### 6.3 Not near copies (measured, so that nobody merges them)

`bs/blongleg.c` and `bs/kaz/stilt.c` (ARCHITECTURE §4.13: 4 of 23 and 4
of 19 functions), `bs/walk.c` and `bs/kaz/move.c` (none), `bs/stand.c`
and `bs/kaz/still.c` (one), `bs/jump.c` and `bs/kaz/jump.c` (3 of 12),
`bs/swim.c` and `bs/ban/swim.c` (one), `bs/bflap.c` and
`bs/kaz/spring.c` (none), `bs/die.c` and `bs/kaz/die.c` (one), the three
packs of Banjo alone (5 to 7 functions of 13 to 37), `su/spline.c` and
`su/splinet.c` (2 of 13), `ch/freezy.c` and `ch/newfreezy.c` (one),
`ch/exploder.c` and `ch/skeletonexplode.c` (4 of 30), `gc/newoption.c`
and `gc/newpause.c` (none), `id/glow.c` and `id/glowa.c`, `id/twinkle.c`
and `id/twinklea.c`, `id/flash.c` and `id/flasha.c` (none each), the
camera modes among each other (at most one function of two or three).
Each is planned as its own module; a shared helper inside a group is
the group planner's finding.

Shared states wrapped by many families (ARCHITECTURE §4.13: `bs/drone`,
`bs/rest`, `ba/bounce`) are not copies: they are called (§4.1), and
they are not made generic over a "form" trait (§10).

## 7. Flag words, bit fields and id spaces two groups share — fixed (who names; the readers found)

R-bit and R-flag-type of 4a and 4c §7 hold: the group whose unit decides
on a bit or a value names its constant; a unit that only stores or
passes it uses the owner's name. "Readers found" are from the bodies
read for this plan, not a search of all of 4d.

| Word | Bit or value | Named by | Readers found |
|---|---|---|---|
| `PlayerStateId` | every state | 4c group 3 declares the constants (4c §7); a 4d family proposes the name of its own states to group 3 in its plan | every family names the states it hands over to (the crouch's decision names a dozen) |
| `StateClass` | the classes | 4c group 3; a family uses its class's constant in its session | S1 to S5, T1 to T3 |
| `InterruptId` | the codes a 4d family answers in its own interrupt hook (the first person has a `switch` of its own before the default answer) | the family that answers (4c §7: "the group that answers it"); the constant lives in 4c's `impl InterruptId` block, added by the family's unit | S5 sends 0x6D to other players |
| `PlayerFlagId` | 3, 4 (set by the sessions of the bee and of Kazooie alone), 0x18 (the rest state's first-person look), 0x34 (the clockwork's input lock) | 4c's rule: the group that decides on it. 3 and 4: 4c (the core tests them); 0x18: S1; 0x34: T2 | S1, S4, T2 |
| `DroneMode` | the modes | 4c group 3 (4c §7); S1's mode table uses the constants | S1 |
| `StepTimerId` | 9 (the death's time, `ba/sudie`) | S1 | S1, the families that wrap the death helpers |
| the map's options (`ManagerWorld::map_has`) | 0x20, 0x800 (the clockwork's fuse) | 4b group 1 (4c §7); T2 proposes the names | T2 |
| `Zoombox`'s option byte (+0x177) | 0x01, 0x02, 0x04, 0x08, 0x10, 0x20 | L3 | L4 (0x01, 0x02), the session (all) |
| `Zoombox`'s bytes +0x1E4 to +0x1E7 | the bits `set_lit`, `set_sounds`, `set_translucent` (P3-15) and `configure` set | L3 | L4 |
| the pod's flags (`set_pod_flags`, the last argument of `main_enter_pod_with_node_camera` (P3-17), `start_fixed_camera`, `enter_pod`) | 0x4000, 0x8000, 0x80000 found in the leave | L1 | L3, L4, T2, T3, kinds |
| the pod's camera kind (`main_set_pod_camera_kind`, L1's `PodCameraKind`; P2-104) | 1 dialog, 2 node, 3 fixed | L1 | L3, L4 |
| `HitMatch` | the two sentinels | L9 (T24) | 4c groups 4, 6 |
| the hit table's fields (`hit_health_counter`, `hit_damage`, `hit_player_response`, `hit_player_damage`, `hit_knock_back`, `hit_reward` (P2-116)) | – | L9 | 4c groups 4, 6 |
| the keep-out mask (`keep_out_of_cylinder`) | 0x02 players, 0x18 the cubes' props and actors | L9 | T3, kinds |
| a mesh effect's kind (`set_mesh_effects_enabled_except`'s mask) | one bit per kind of the registry | L6 | 4b (`world::scene`) |
| `MagicEffect`'s mode (the four `begin_magic_mode_…`) | 0 to 3 | L5 | T2, T3, kinds |
| the game flag 0x644 (a timed spline's branch) | – | 4b's `GameFlag` owner (4b §5.5); L8 uses it | L8 |
| the cutscene director's step (1 to 6) | – | L2 | L7 (steps 3 and 6), L8 |

## 8. Names (ids N…) — fixed

One word per concept across the seventeen groups; 4a's, 4b's and 4c's
§8 hold (player, slot, transformation, block, state, family, class,
hook, trait, interrupt, drone, mode, map, level, map section, cube,
pane, view, camera, path).

| Id | Concept | Word | Not |
|---|---|---|---|
| N1 | the function of a state's TU that hands out its four hooks | **getter** (`<state>_hook`) | table, dispatcher, vtable |
| N2 | what a family sets up when a state of it is entered from outside and takes down when it is left | **session** (`enter_…_session`, `leave_…_session`, `update_…_session`) | common enter, family init, setup |
| N3 | a state's own use of the scratch words | **scratch view** | local, state variable, unk field |
| N4 | the block a family allocates (+0x188) | **state memory**, the family's **memory** (`StateMemory`); the drone's is the **drone memory** | scratch (N3), state data, heap block |
| N5 | a family's hooks that call a shared state's hooks | the family **wraps** the drone state, the rest state | inherits, extends, generic state |
| N6 | a sub-state of the drone state (`bs/drone/…`) | **mode** (4c's N18); it has hooks, no getter and no row | drone state (that is the state), sub-state |
| N7 | a function that hands back the next state without changing it | **decision**: `<state>_next_state`, `<what>_state` | transition table, move table |
| N8 | a module of 4d below a 4b module | **leaf**; the 4b module is its **root** | submodule, child, overlay |
| N9 | a group of functions around a record its callers hold | **library**; the struct is its **record**, who keeps it its **holder** | object, class, component (4a's N for an actor's parts), handle |
| N10 | the event and dialog camera of the main player (`ca/pod`, `nc/pod`) | **pod**; its sub-camera is a **dialog camera**, a **node camera** or a **fixed camera**; a framing of the dialog camera is a **shot** | ucam, cutscene camera, event camera (alone) |
| N11 | the dialog box with a portrait (`gc/zoombox`) | **zoombox** (the mapping's word); its picture is the **portrait** | text box, speech bubble |
| N12 | the list of choices (`gc/newoption`) | **option menu**; a line is an **option** | menu (alone), item |
| N13 | the object that walks a spline with its own data (`su/spline`, `su/splinet`) | **spline follower**, **timed spline**; 4b's pooled follower of a path stays **path follower** | track (kept for the keys of a timed spline in prose only), rail |
| N14 | the sparkles of a Mumbo spell (`su/mumbofx`) | **magic effect**; one is a **sparkle** | mumbo fx, particles |
| N15 | a projectile's steering towards a target (`su/missilehome`) | **homing** | missile, seeker |
| N16 | the answer of the hit table for a pair of markers | **hit match**; the table's entry is a **cell**, its line a **row**, a row's entry a **rule** | hit id, hit cell (for the match) |
| N17 | the director of cutscenes (`gl/cutDll`) | **cutscene director**; its phases are **steps** | cutscene manager, state machine |
| N18 | the speed of the intro's clock (`gl/introsyncDll`) | **intro sync**; the factor is the **intro's speed**; `scaled_frame_time` | time scale (alone) |
| N19 | the registry of a map's mesh effects (`id/world`, `id/worldmake`) and a model's vertex effects (`vp/module`) | **mesh effect** (4b's word), **vertex effect**; one registered effect is an **entry** | id effect, vp, module |
| N20 | the lock that keeps a second warp from starting | **warp lock** | goto flag |
| N21 | a function of 4d that more than one group calls | **shared function**; the rows a later plan names are **left** | public function, API |
| N22 | the three levels of a function inside 4d | **block method**, **player method**, **world function** (4c's N26); for a library **object method** | helper, accessor |

Abbreviations of the original are written out (R-5.3): `bs` and `ba`
disappear, `firstp` → first person, `babykaz` → clockwork Kazooie (the
mapping's module), `tnt` → detonator, `statue` → golden goliath,
`stonehead` → stony, `xform` → transform, `capod` / `ncpod` → pod,
`ucam` → node camera, `fixpos` → fixed, `newoption` → option menu,
`newpause` → pause menu, `mumbofx` → magic effect, `missilehome` →
homing, `hittable` → hit table, `cubesearch` → prop search, `goto` →
warp, `sectionskip` → map exits, `splinet` → timed spline.

## 9. For the specification and the adapter

- **A state's hook** is tested with the roster and one player (4c §9):
  the adapter maps the blocks the hook touches, the scratch words
  (+0x15C to +0x177, raw) and, for a family with a memory, the heap
  block behind +0x188 as the family's variant. Every call into another
  family, the core or a subsystem is a stub; the hook's decision is
  observed as the stub `set_state` with the next state (0 included).
- **A getter** returns an address of the build for each script. The
  adapter compares it with the hook the Rust getter hands out by name:
  it holds, per family, the pairs of original symbol and Rust function
  (Q-4d-3: the runner has to hand the adapter the address of a symbol
  for this; if it cannot, that is a missing harness feature to report,
  not to design around). The specification's domain is the four scripts
  (`StateScript` is closed: every caller passes a literal, 4c T7).
- **`state_hook`** is tested per row: the state's id in, the family's
  getter as a callback stub (I19), as 4c §6.1 says for the table.
- **A session function** needs two cases at least per class test: the
  previous (or next) state inside the family's class and outside it; the
  state table's rows for the states used are part of the case (ROM
  content, R-1.10: read from the ROM, not written into the
  specification).
- **A scratch view under O3:** the specification gives the scratch
  words any value at entry (the state before leaves its values), not
  zero.
- **A block of a transformation** is mapped from the pointer at its
  offset in the player's header (4c §9). For the fields under O1
  (`ClockworkEggFuse`'s two bytes, `BeeForm::index`): values beyond 0
  and 1.
- **The family's memory under Q-4d-7:** the specification of a function
  that reads the memory allocates the block with the family's size; a
  function that tests the pointer (none found) would get NULL cases.
- **A leaf's state** is the leaf's field of the root's state struct;
  the adapter builds the root's struct with that field from the leaf's
  globals and leaves the rest default. The block `D_80127194` is mapped
  in three parts by three leaves (§5.2.3 row 12).
- **A record of a library** (§4.4) is an object of the case: the
  adapter maps the original's block to the record and back; a holder's
  test stubs the library's world functions and passes the record's
  object as the argument (compared as an object reference, R-7.4), and
  runs the object methods for real.
- **Records in an actor's extra data block** (`OptionMenu`,
  `MagicEffect`): the adapter maps the block's bytes of the actor
  (Q-4d-2 decides whether the port keeps them as bytes with a typed
  view or as a typed value).
- **Stop points seen in the bodies read** (the owners complete the
  list): the float-to-integer conversions in
  `ClockworkEggFuse::whole_seconds_left`, `MagicEffect::alpha`,
  `spawn_air_bubbles` and `spawn_splash` (the box's half size and the
  count to `s16`), `first_prop_with_id_near` (the position to integers),
  `Zoombox::set_duration` and `configure` (a reciprocal: no stop, an
  infinity). Each owner names the input that stops (O9).
- **Random numbers:** `MagicEffect::randomise`, `reset_magic_effect`,
  the bounce's spawn, the drop's chance in `subsystems::combat`, the
  portrait's voice: the number and order of draws are behaviour; the
  seed is state.
- **Thresholds seen** (the owners give the bands, planner brief §7):
  the T-Rex roars' two distances and the cone; the spline follower's
  "finished" (0.99) and "may advance" limits; the look pitch's three
  limits; the snowball's health range; the walk's stick zones.
- **What the runner cannot express today, as far as this plan can
  see:** a function result that is the address of a function of the
  build (the getters; Q-4d-3); nothing else.

## 10. Considered and rejected

- **A `PlayerState` trait with a struct per state, generic shared
  states over a `CharacterHooks` / `TransformationForm` trait**
  (ARCHITECTURE §4.2, §4.13): rejected by 4c §10 for the table; for the
  wrapped states also because the wrapper calls the shared state's four
  functions at points of its own choice between its own stores (order
  is behaviour), and the oracle sees those calls as stubs.
- **One `StateHooks<W>` struct of four optional hooks per state,
  returned by the getter:** the original's getter takes the script and
  is asked twice per hook (4c §5.3 step 5); a getter that hands out all
  four changes the call log. The `match` is the table.
- **The getters in a registry filled at start-up** (as the kinds): the
  states are a closed set in one crate (4c §10); `state_hook` is a
  `match`.
- **A typed scratch per state** (an enum or a struct in place of
  `StateScratch`): the words survive a change of state and the next
  state may read what the last one left (O3; 4c Q-4c-6).
- **`Box<dyn Any>` or raw bytes for the state memory:** Q-4c-6 decided
  the enum; four layouts are known.
- **`StateMemory` variants per state TU** (two flight variants): the two
  TUs allocate the same size in the same class's session; one variant
  until S3 finds the layouts differ.
- **A state trait and a service trait per leaf** (`PodState`,
  `ZoomboxWorld`, …): 103 leaves would give about two hundred traits
  and the concrete `World` as many forwarding blocks; 4b fixed one state
  struct and one service trait per module, and the mapping's leaves are
  parts of their module (R-leaf).
- **Direct calls from a root into its leaf:** the root is ported in 4b,
  the leaf in 4d; and the root's oracle test would run the leaf (4b
  §5.1's reasons).
- **Every function of a library a service method, also its setters:**
  the zoombox alone has about forty one-line setters called by three
  groups and the session; a stubbed setter tests nothing (4c's reason
  for its levels 1 to 3). R-object.
- **The library's record behind an id in a pool of the library's
  module** (a `ZoomboxId`): the original has no pool; each holder
  allocates and frees its own, and the holder's block is compared with
  the record inside or beside it.
- **`Option<&mut Zoombox>` parameters to keep the original's NULL
  tests:** every entry point returns at once for NULL; the holder's
  `if let Some(...)` is that test (O4), and the adapter of a zoombox
  function gives the NULL case to the specification as "no call".
- **One trait `LeafWorld` or `PlayerLeavesWorld` for all of 4d:** R-up:
  the module of the callee's name decides the trait.
- **`TransformationsWorld` split into eleven traits:** sixteen methods
  in all; one trait until it grows (Q-4b-4's reason was 49 methods).
- **Merging `bs/blongleg.c` with `bs/kaz/stilt.c`, `bs/walk.c` with
  `bs/kaz/move.c`** (ARCHITECTURE §4.13 and the names): measured, §6.3.
- **Groups by class alone:** the class that holds most of the pair's
  families has 156 states in about sixty modules; the other classes are
  between 3 and 24 states. The cut follows the classes where they are
  small and the near copies where they cross.
- **The first person split over two groups:** one TU, one memory, 302
  functions that call each other; a second planner would plan against
  the first's unwritten types.
- **`func_80108ED0` as a `CombatWorld` method** (4c §5.2.2's guess): it
  hands out a table of handlers that descriptors name as data (§5.1).
- **`_susplinet_entrypoint_19` split into `TimedSpline::new` and
  `PathWorld::reset_timed_spline_branch`** (this plan's first form):
  replaced by one world function `PathWorld::new_timed_spline` (P2-114).
- **`CombatWorld::init_homing`, and the projectile's velocity reached
  through the world** (this plan's T22 and F17): replaced by
  `Homing::reset` and the velocity as a parameter (P2-117).
- **The zoombox doors `clear_zoombox`, `set_zoombox_word_1b0`,
  `set_zoombox_value` as `DialogWorld` methods**: dropped; the holders
  call `Zoombox::clear`, `set_y`, `set_open_duration` (P3-15).
- **The cube searches with one id** (`nearest_prop_with_id`): they take
  id lists (P2-112).
- **`p.bee = BeeForm::default()` in §5.3's bee session**: the original
  resets three fields (P2-123).
- **The names `spawn_van_landing_dust`, `spawn_washer_landing_dust`,
  `end_clockwork_fuse_counter`, `spawn_clockwork_shell`** (this plan's
  F2): the callees run on every footstep event of the form, restore only
  the music mode, and call 4c-6's explosion (P1-11, P1-10).

## 11. Open questions (ids Q-4d-…)

- **Q-4d-1. A leaf and its root (R-leaf, §5.1).** Blocks: the bounds,
  the state and the oracle design of every unit of L1 to L9, and the
  state structs of 4b's group plans. Options: (a) as planned: a leaf
  keeps its globals in a field of the root's state struct and names the
  root's state trait; it reads the root's state directly and reaches
  the root's world functions, and is reached, through the root's
  service trait; (b) a leaf is a module of its own: a state struct, a
  state trait and a service trait per leaf, the root's state reached
  only through the root's service trait; (c) root and leaves as one
  module with direct calls, the root's units waiting for the leaves or
  calling them through `todo!()` until 4d. Recommended: (a): it is 4b's
  pattern (one state struct, one state trait, one service trait per
  module) with the module read as the mapping's subtree, it adds no
  trait, and the root's tests stub the leaves as 4b's R-reach already
  says. Assumed: (a). Cost of (a): a leaf group adds a field to a
  struct of a 4b group (R-field), so 4b's porting leaves the leaves'
  fields out and 4d-0 adds them.
- **Q-4d-2. The libraries' records (R-object, §5.1), and the two that
  live in an actor's extra data block.** Blocks: T17 to T23 and every
  holder. Options for the form: (a) as planned: a plain struct with
  object methods called directly; the functions that need the world as
  service methods that take `&mut Record`; the holder takes the record
  out, calls, stores it back; (b) every function of a library a service
  method; (c) the records in pools of the library's module behind ids.
  Recommended: (a) (4a §4.6's rule for the kit's state, 4b's
  R-component and 4c's levels, applied to the libraries). Inside it,
  for `OptionMenu` (0x260 bytes) and `MagicEffect`, which the original
  allocates in an extra data block of the showing actor (`func_80100074`,
  stage F's `Option<Vec<u8>>` per block, Q-F7): (a1) the library's
  functions take the typed record; how the bytes of the block become
  the record follows Q-4a-3's decision for the kinds' state, and until
  then L4 and L5 plan `create_…` and `destroy_…` against the actor and
  the block's number only; (a2) the actor's blocks become typed now
  (an enum of the records that live there). Recommended: (a1); it keeps
  Q-4a-3 one decision. Assumed: (a), (a1).
- **Q-4d-3. The getter's form and its oracle test (§4.1, §9).** Blocks:
  every state's unit. Options: (a) as planned: one ported getter per
  state, `fn <state>_hook<W>(script: StateScript) -> Option<StateHook<W>>`,
  a `match`; an entry that is another module's function is a thin hook
  of the family; the test compares the address the original returns
  with the Rust hook by name, for which the adapter needs the address
  of a symbol of the build from the runner; (b) the getters are not
  ported functions: `state_hook` names the hooks directly, the 391
  getters are "dropped with the table" and the hooks are tested only
  through their own tests and `state_hook`'s callback test; (c) a
  `StateHooks<W>` value per state. Recommended: (a) if the runner can
  hand out a symbol's address (a small harness addition, to be
  confirmed by the coordinator), else (b) with the getters listed as
  merged into `state_hook`; not (c) (§10). Assumed: (a).
- **Q-4d-4. Calls between families (R-states, §5.1).** Options: (a) as
  planned: a world function of another family is a service method of
  `PlayerStatesWorld` or `TransformationsWorld`, inside a family calls
  are direct; (b) `player::states` as one module with direct calls
  between families of one group, service methods only across groups
  (fewer methods: the calls between families inside a group stay
  direct; but a family's test then runs the common part of its
  neighbours, and the form of a call depends on the cut). Recommended:
  (a): it is Q-4c-1's answer applied one level down, and the cut may
  still move (§3.5). Assumed: (a).
- **Q-4d-5. The unit 4d-0 (§3.4).** The shared types' shells and the
  trait methods of this plan have to exist before the seventeen groups
  port in parallel, and `Player<W>` (4c) needs the ten blocks and the
  two memories as types. Options: (a) one small unit before the groups
  that commits the declarations of this plan's scratch crate into their
  modules (no oracle test; `cargo check` and the catalogue's fragment),
  done by the coordinator or one porter; (b) each owner declares its
  types in its first unit and the other groups wait for it (layers
  across groups); (c) 4c's porting declares the blocks and memories as
  this plan has them, and 4d-0 only adds the libraries' records.
  Recommended: (c) for the blocks and memories (4c needs them anyway;
  4c §3.2 plans unit structs "until then"), (a) for the rest. Assumed:
  (a) with (c).
- **Q-4d-6. The partly copied pairs (§6.2).** Options per pair: (a)
  separate modules with the copied functions as shared helpers of the
  group (assumed); (b) one parameterised module, as for the four pairs
  of §6.1; (c) decided by the group's planner after its full read, pair
  by pair, with a question only where it chooses (b). Recommended: (c),
  with (a) as the default: the measure counts functions that agree to
  70 percent, and whether the differences are parameters or other
  behaviour needs the full read of both TUs, which is the group
  planner's. The author may want (b) for `bs/bfly.c` / `bs/kaz/fly.c`
  and the two T-Rex TUs, which ARCHITECTURE §4.13 names.
- **Q-4d-7. The family's memory and the specification's domain (O5,
  §4.3).** A function that reads the state memory reads, in the
  original, whatever block the pointer names; in Rust the view panics
  on another variant and on `None`. Options: (a) the specifications of
  such functions give the player the family's own variant (a narrowing;
  the evidence is that every reader runs between its session's start
  and end, which each owner states for its family); (b) the views
  reinterpret another variant's bytes (not expressible without the raw
  block). Recommended: (a); narrowing a specification is the author's
  decision. Assumed: (a). The same for `DroneMemory`.
- **Q-4d-8. `subsystems::combat`'s three tables of handlers (§5.1).**
  `func_80108ED0`, `func_80108EDC`, `func_80108EE8` are named as data
  by about a hundred kinds. Options: (a) three `MarkerHandlers<W>`
  values declared by L9 and registered under three `HandlersRef`
  constants (4a §15, F3; Q-F16), the three getters ported as the
  functions that hand the values out; (b) three service methods that
  hand out a `HandlersRef`. Recommended: (a); the constants' numbers
  are 4a group 3's registry's to give. Assumed: (a). This is a question
  to 4a's plan check as much as to the author.
- **Q-4d-9. Who plans `bt_game::session`'s and the lower crates' calls
  into 4d (§5.5).** 58 functions (the save slots, the settings, the
  option menu's and the zoombox's further setters) are called only by
  the session (`game_select`, `game_init`, the replay) or a lower
  crate. This plan leaves them to R-up. If the session is planned
  before L3 and L4, its planner names about forty object methods of
  `Zoombox` and `OptionMenu` and the save's service methods; if after,
  L3 and L4 name them. No option to choose; the coordinator fixes the
  order, and the second planner greps the first's plan.
- **Q-4d-10. Names that rest on an offset or a caller** ((P), 76
  rows). Each is fixed as a name so that the groups agree, and marked
  in its row; the owner of the callee names it by meaning in its plan
  and the callers' planners use the new name. No option to choose;
  listed so that the author knows which names are placeholders: the
  four byte methods of `ClockworkEggFuse`; of `Zoombox` `byte_170`,
  `set_option_01`, `set_option_02`, `configure`'s arguments,
  `set_flag_1e5_04`, `set_flag_1e6_08`, `set_flag_1e7_20`, `place`'s
  arguments, and the service methods `set_zoombox_word_1b0`,
  `set_zoombox_value`, `new_zoombox`'s arguments; of `OptionMenu`
  `set_word_04`, `set_mode`, `set_layout`, `set_float_18`; of the
  followers `crossed`, `byte_8b`, `set_previous_time`; of `MagicEffect`
  `time_left`, `set_tint`'s colour and the four `begin_magic_mode_…`;
  of the camera `fly_camera_hook_4`, `fly_camera_hook_5`,
  `set_first_person_byte_50`, `first_person_float_48` and its setter,
  `queue_camera_placement`'s arguments, `set_player_camera_words`, the
  arguments of the pod's methods (`start_node_camera`,
  `start_fixed_camera`, `enter_pod`, `message_pod_target`,
  `set_dialog_camera_words`, the three `set_dialog_shot_…`,
  `set_node_camera_value`); `cutscene_step_3`, `cutscene_step_6`,
  `sequence_animation`'s second argument; the eight
  `spawn_egg_effect_…`, `spawn_flat_splash`, `play_step_variant`,
  `play_step_on`; `create_mesh_effects`' arguments and the vertex
  effects' `out`; `soft_reset`'s and `use_map_exit`'s arguments;
  `hit_field_5`, `hit_needs_player`, `bounce_is_settled`,
  `shatter_ice_block`'s second argument; the first person's four value
  getters; `end_clockwork_fuse_counter`, `spawn_clockwork_shell` (now `stop_clockwork_fuse_music`,
  `explode_clockwork_kazooie`: P1-10).
- **Q-4d-12. When the state and transformation planners start
  (§5.2.4).** The states call the player's core more than anything else:
  211 functions of 4c's modules are called by two or more 4d groups and
  are not in 4c's interface plan, because no second 4c group calls them
  (the animation block's looping play function alone is called by 112
  state functions of all eight groups). Their Rust names are given by
  4c's group plans. Options: (a) the planners of S1 to S5 and T1 to T3
  start when 4c's six group plans exist, and take the names from them;
  the leaves' planners (L1 to L9), which call the player through the
  service traits only, can start at once; (b) all seventeen start now
  and name the 4c methods they need by R-up, the 4c planners then take
  those names (the callers would name the owners' methods); (c) 4c's
  interface planner is asked for a second list: the block and player
  methods that 4d's groups share, named as its §5.4.1. Recommended: (a);
  the cut is checked against 4c's group plans in any case (§3.5).
  Assumed: (a).
- **Q-4d-11. The size of two groups.** S2 (6,644 lines after the crouch
  cluster moved in) and L1 (7,166) are near the upper bound; S4 holds
  the families of two players (6,085). Options: (a) as cut; (b)
  the crouch cluster as an eighteenth group with the pair's and
  Kazooie's egg and flamethrower states (1,161 lines: too small by the
  brief's rule); (c) L1 split at `camera::pod` (3,081 lines with the
  node database's 1,070: a group of 4,151 and one of 3,015).
  Recommended: (a); the pod and the modes share the camera's root and
  nothing else, so (c) is possible without a change of this plan if a
  planner's context proves too small. Assumed: (a).

## 12. Checks

The list of §10 of the planner brief, turned to an interface plan (no
per-function contract table, no cut into units).

- [x] Stage F's record (§3, §8 to §11), the planner brief, the brief of
      this run, the 4a to 4c interface plans in the sections the
      progress note lists, ARCHITECTURE §4.1, §4.2, §4.12, §4.13, D-27.
      **Not read:** PORTING_GUIDE, RULES, VERIFICATION and
      REVIEW_CRITERIA themselves (their rules are used as the planner
      brief's §4.3 and the earlier plans state them); the 4a group
      plans; 4b §4 and §5.4; 4c §5.2.1, §5.4.1, §5.4.2 beyond the
      methods the pattern uses.
- [x] **The C read in full:** `overlays/bs/turn.c`, `bs/drone.c` (the
      functions and the table's shape), `bs/rest.c`, `ba/sudie.c`,
      `ba/bee.c`, `bs/bee.c`, `ba/buzz.c`, `ba/mum.c`, `ba/pulse.c`,
      `ba/van.c`, `ba/washer.c`, `ba/wandglow.c`, `ba/statemem.c`,
      `ba/dronemem.c`, `core2/1EE27C0.c` (all 63 functions, of which six
      are 4d's); the headers of the six blocks that have one; the
      structs of `ba/snowll.c`, `ba/sub.c`, `bs/drone/xform.c`.
- [x] **The 335 shared functions** (`rd.py`): each body read, in full
      where it is at most about 20 lines (about 270), by its first 300
      to 600 characters where it is longer (about 65: among them
      `bsfirstp_entrypoint_26`, `gczoombox_entrypoint_4` and `_5`,
      `gcnewoption_entrypoint_0` and `_1`, `gcsectionskip_entrypoint_1`,
      `chbounce_entrypoint_8`, `func_80108F08`, `vpmodule_entrypoint_0`
      and `_3`, `idworldmake_entrypoint_0`, the magic effect's update and
      draw functions, `gccubesearch_entrypoint_14` and `_18`). About
      twenty callees were read to name a wrapper (`nc/pod.c`'s entry
      points behind `ca/pod.c`, `gccubesearch_entrypoint_4`,
      `func_8080011C_gcgoto`, `func_80800000_bswalk`,
      `func_80800038_bsstand`, the session functions of `bs/kaz.c`,
      `bs/mum.c`, `bs/babykaz.c`).
- [ ] **Not read:** the other about 4,000 functions of 4d; so the
      levels of the object methods (state only, or world) are checked
      only for the bodies read, and (P) marks every name that needs a
      callee not read.
- [x] Every shared function is in exactly one place (`check.py`: 305
      named here, 25 by 4b's plan, 5 lifecycle steps, 169 left; 0
      missing).
- [x] Every `&mut` output cites O6 or is a record handed to a library
      (R-object); the results that the original writes through pointers
      are returned (§5.4). `update_magic_column`'s `out` is (P): its
      meaning is in the callee.
- [x] Every pointer into a table or to an object is a typed reference
      (O14): `CameraRef`, `ActorIndex`, `MarkerId`, `NodePropRef`,
      `ModelSectionRef`, `TextRef`, and the port's `EmitterId`,
      `SourceId` and `LightId`. Left as words, and marked (P): the
      owner and the output of the mesh and vertex effects, the model of
      `draw_dialog_model`.
- [x] Integer fields and parameters that are flags, closed sets or
      sentinels cite O1, O2 or O4 where this plan declares them
      (`DetonatorPulse::descending`, `WandGlow::wanted`, `HitMatch`,
      `StateMemory`, the `bool` parameters); the fields left to the
      owners are placeholders.
- [x] No type or constant duplicates one that exists: grepped the
      snapshot's crates (`bt-core`, `bt-assets`, `bt-render`,
      `bt-game-core`), the 4b and 4c scratch crates and the three
      interface plans for every type name of §4; `mapping/types.toml`
      for the blocks' and the records' names.
- [x] One representation per concept: a camera is `Option<CameraRef>`
      everywhere; a position `&Vec3`; a state `PlayerStateId`; the
      player `PlayerSlot`.
- [x] No signature has more than about seven parameters, except
      `update_magic_column` (eight, the original's; the owner bundles
      the centre, the offset and the range if it can, O7 permitting).
- [x] No function body, no formula, no quoted C in the plan; the bodies
      in `pattern.rs` are shaped after originals and are not their
      ports. Constants named in a contract are literals of the code
      (a timer's number, a flag's number, a message), not values of
      initialised data; the state table's classes and ids per state are
      not in the plan (the two state ids of `pattern.rs` are stand-ins
      that are not the table's).
- [x] Every decision is marked fixed in its section's heading; the
      preferred ones are named as such (§6.1's module names, the unit
      per mapping module in §4.1).
- [x] Rejected forms are listed (§10); open questions have options and
      a recommendation (§11).
- [x] **The declarations compile:** `blocks.rs`, `memory.rs`,
      `objects.rs`, `traits.rs` and `pattern.rs` in
      `workers/p4d/scratch`, `cargo check` clean, against the snapshot
      `af49620` and the 4b and 4c planners' declarations copied in as
      stand-ins (`src/b4`, `src/c4`; `setup_standins.sh`). **Not
      compiled:** the three `MarkerHandlers<W>` values of
      `subsystems::combat` (the type is not in the snapshot: 4a §15,
      F3); the 4d methods as additions to the real 4a and 4b traits
      (the scratch crate declares each trait with its 4d part only).
- [ ] **Not checked:** the cut against 4c's group plans (§3.5: they do
      not exist); the mapping entries' notes and open questions; the
      assembly for the [D] rows (the owners do); whether the eleven
      functions the index of functions misses are shared; the callers
      in wave 5 beyond their number (160 functions called only from
      there, 5-0's plan is written at the same time); the calls a table
      of initialised data makes other than by name in a C file (a
      function named only in a ROM table that the decompilation does
      not spell out would be missed by the call graph).

## 13. The port order (2026-11-19) — fixed

Added by the planning session as 4b's §14 and 4c's §13 were. It checks
§3.4 against the calls of the original and replaces its second point;
§3.4 itself is left as written. Its questions, Q-4d-13 to Q-4d-15, the
author answered on 2026-11-19 as recommended (at its end).

**Why, and what holds of §3.4.** A unit is done when its oracle test is
green, and the oracle runs every direct call of the unit for real. §3.4
says that under R-reach and R-player no 4d unit depends on another. That
holds for the calls across families, groups and roots, which go through
`PlayerStatesWorld`, `TransformationsWorld` and the roots' service traits.
It does not hold for the calls this plan's own rules (§5.1) keep direct: a
record's method (R-object), the method of a transformation's block or of a
leaf's struct, a pure function, a state of the same family in the same
group (R-states), and another leaf of the same module (R-leaf).
- 4d owns 4,463 functions in 127 plans; `s1/state_hook` has none of its
  own (its `match` is new code). 32 functions that 4d's callee tables
  name but whose module is not 4d's are left out (23 of the lower crates,
  5 of `actors::framework`, 4 of wave 5's modules). Of the
  calls between two plans, 557 are direct: 274 to methods, 265 inside one
  family and group, 10 inside one module of the leaves, 6 to pure
  functions, 2 to a function whose form is not known (taken as direct).
  723 are stubs: 334 to another family or group, 389 to another module or
  root.
- The direct calls join 54 pairs of units (36 callers, 35 callees):
  - records (R-object): `l4/option_menu` and `l3/exec` hold zoomboxes
    (`l3/zoombox`, 51 and 20 calls); `l4/cheats`, `l4/pause_menu` and
    `l8/chuffy` hold option menus (`l4/option_menu`); `l1/pod_node_cam`
    holds spline followers (`l8/spline_follower`, `l8/timed_spline`);
    `t2/mumbo` and `t3/golden_goliath` hold magic effects
    (`l5/mumbo_magic`); `t2/bee` and `t3/submarine_torpedo` hold homings
    (`l9/homing`); `s5/first_person` reads the clockwork egg's fuse
    (`t2/clockwork_kazooie`); `l9/combat` sets a bounce spawner
    (`l9/bounce`); `l9/freeze_block` matches hits (`l9/combat`);
  - the transformations' blocks: `t2/bee_states` calls `t2/bee`,
    `t2/mumbo_states` calls `t2/mumbo`, `t3/submarine_states` calls
    `t3/submarine_component`;
  - leaf structs of one root: `l1/pod` with `l1/pod_dialog` and
    `l1/pod_node_cam` (both ways); `l3/zoombox` calls `l3/zoombox_data`;
    `l6/flash` and `l6/twinkle` call `l6/registry`; `l7/cube_grid`,
    `l7/level` and `l7/lifecycle` call `l7/map_model`,
    `l7/map_state_store` and `l7/map_table`; `l8/map_exits` calls
    `l8/warps`; `l2/ticker` and `s5/first_person` call `l2/director`;
    `l2/character` calls `l2/anim_seq`;
  - one family in one group (R-states): `s2/trot_shoes_wonderwing` calls
    `s2/talon_trot` (37 calls), `s4/kazooie_moves` calls `s4/kazooie`
    (25), `t1/vehicle_swim` calls `t1/detonator` and `t1/van`, and the six
    units of S5 call each other (Q-4d-13);
  - one module of the leaves (R-leaf): `l9/freeze_block` and
    `l9/freeze_chunks` (`combat::freeze`) call each other.
- Three groups of units call each other in a cycle: `l1/pod`,
  `l1/pod_dialog`, `l1/pod_node_cam`; `l9/freeze_block`,
  `l9/freeze_chunks`; the six units of S5.
- At the level of functions there is no cycle. The functions another unit
  calls (264), with their direct callees in 4d, make up a core of 395
  functions (47,880 bytes) in 35 plans, on levels 0 to 6 (265, 78, 33,
  12, 3, 2 and 2 functions); S5 alone has 165 of them.
- Counted as 4a's §17 counts (every mention), 47 plans would form one
  cycle and the core would be 975 functions on 16 levels.

So §3.4's first point (4d-0 before every group) and third point
(`state_hook` last) hold; its second point (every unit in parallel) does
not: 36 units wait for the units they call, and the three cycles need a
step of their own. The data add nothing else to §3.4.

**The cut, and the model compared.** Two ways to order the units:
- **Model A, 4b §14's:** the 395 core functions in core steps first (seven
  levels, at least three steps one after another), then the 127 rests in
  parallel. 35 plans would be split between a core porter and a rest
  porter.
- **Model B (chosen):** a unit that calls another unit directly is ported
  after it, whole. Only a cycle needs a core: for each cycle, the order of
  its units that pulls the fewest functions forward (those that a unit
  earlier in the order calls in a later one, with their callees in the
  cycle), ported first as a step of its own:
  - **K-pod:** the order `pod_dialog`, `pod_node_cam`, `pod`; 4 functions
    of `l1/pod` (100 bytes) pulled forward;
  - **K-freeze:** the order `freeze_chunks`, `freeze_block`; 9 functions of
    `l9/freeze_block` (808 bytes);
  - **K-S5:** the order `camera`, `movement`, `aim`, `combat`, `viewmodel`,
    `first_person`; 27 functions (10 of `aim`, 11 of `viewmodel`, 4 of
    `first_person`, 2 of `combat`; 1,904 bytes).

  40 functions (2,812 bytes) in six plans, in place of 395 in 35.

Both models need 21 layers: 4d has 127 units with functions, and at seven
porters a layer the units alone fill 19 layers between 4d-0 and
`state_hook`. The longest chain of steps that wait for each other has
five (K-S5, `s5/movement`, `s5/aim`, `s5/viewmodel`, `s5/first_person`),
so the order of the calls never makes a layer wait. Model B keeps every
other plan with one porter and has the smaller core.

**The steps.**
1. **4d-0, the declarations (one porter, first; §3.4 point 1, Q-4d-5):**
   the shells of the shared types of §4 that 4c's K0-D has not declared
   (by Q-4d-5, accepted as (a) with (c), 4c's K0-D declares the ten blocks
   and the two memories, `StateMemory` with its variants' structs and
   `DroneMemory`; 4d-0 adds the records T17 to T24) and
   the trait methods of §5.2 in their modules, each with the forwarding
   stand-in of the concrete `World`; every root file's submodule lines for
   the units' files. A unit's own declarations stay with its step. The
   declarations of this plan's scratch crate are about 1,500 lines
   (`workers/p4d/scratch/src`).
2. **The cycles' steps (one porter each, after 4d-0):** K-pod, K-freeze
   (also after `l9/combat`, whose hit match one of its functions calls) and
   K-S5, with the functions of the table below. Within a step the functions
   go in the order of their calls.
3. **The units, whole (one plan to one porter, hand-off §6):** a unit can
   start once (a) every unit it calls directly is on main and (b) for a
   unit of a cycle, its cycle's step and the units before it in the
   cycle's order are on main. 93 units need only 4d-0.
4. **`s1/state_hook`, last (§3.4 point 3):** its `match` names every
   family's getter. Until then the concrete `World` answers
   `StateTableWorld::state_hook` from the families ported so far.

The proposed layers (at most 7 porters each) are in the table "The
layers" below: 4d-0 in L1, the units in L2 to L20 with the cycles' steps
among them, `state_hook` in L21. The porting session builds each layer
from that table and shows it to the author with the go request; it may
move a unit to a later layer, never to an earlier one than (a) and (b)
allow.

**Rules for the steps.**
- **Shared files:** every root file (its state, its service trait, the
  submodule lines) is written by 4d-0, so a unit adds only its own files.
  4b kept two rests of one module in different layers, since both add to
  the module's forwarding; 4d cannot: its roots have more units than
  there are layers (the 38 units of S1 to S5 share `player::states`). The
  units of one root share layers, and a layer's forwarding lines are
  merged one unit after another, as 4b's camera rests are (Q-4d-15).
- **The forwarding:** the concrete `World` forwards a service method to
  its function from the step that ports that function on; until then the
  method's forwarding is 4d-0's stand-in. A unit's oracle test does not
  use the concrete `World`, so the stand-ins do not change the order.
- **Reading:** a cycle step's porter reads the whole of each plan it ports
  from but ports only the listed functions; the unit's porter ports the
  remaining rows and does not rewrite them.
- **Finding a function:** as 4b §14 says (the contract and function
  tables, the short forms of an address tail, a range, an entry point's
  number, the title's file list). For the 46 functions two plans claim,
  the owner below applies.
- **Adapters and specifications:** each step adds its functions to the
  plan's own adapter and specification file (the plan's §9), and the
  unit's porter extends the same files. A function's specification lists
  its direct callees in other units (a record's or block's method, a
  family's state, a leaf of its module) under `allow`, since they are on
  main; every call through a service trait stays a stub.
- **The bridge (§2 of the 4a plan):** stage F's
  `PendingFramework::update_bounce` (`chbounce_entrypoint_8`) moves to
  `PhysicsWorld` as an up-call in 4b's K0-D (4b §14). Its function is
  `l9/bounce`'s (L2 here, as a whole unit; its bounce spawner's setters,
  which `l9/combat` calls, come with it). From that step on the concrete
  `World` forwards `PhysicsWorld::update_bounce` to the port.
- **Code items** (`APPLY_A.md` §5.2), those whose first unit is in 4d,
  each with the step that ports its first user in the layers below:
  - P4-02, Q-4dL9-18 (`PresentationFlags::set_bounces`): `l9/bounce`
    (L2), then `l9/combat` (L3);
  - P4-02, P3-20 (the `ReplyRef` variants): `IceChunks` with `l9/combat`
    (L3) and `l9/freeze_chunks` (L5), `OptionMenu` with `l4/option_menu`
    (L4), `DialogCamera` with `l1/pod` (L12), the fog's display-list
    variant with `l9/gas_fog` (L17);
  - P2-18 (the `Message` constants under the senders' names): T1's
    detonator protocol with `t1/detonator` (L3), L9's `DISMISS` with
    `l9/combat` (L3), S5's with `s5/combat` (L5) and `s5/first_person`
    (L7), T3's with `t3/stony` (L13) and `t3/submarine_torpedo` (L18),
    S1's `LEFT_BUBBLE` with `s1/drone_walks` (L14);
  - P1-17 (`KindEntry`, `KindDataRef`, the kind lists): `l9/combat` (L3)
    is the first unit in this order that names it; `APPLY_A.md` gives L6
    (`l6/registry`, L5); L6's world methods stand in until then;
  - P2-24, Q-4dL6-9 (the vertex-effect records): `l6/registry` (L5), then
    `l6/vp` (L8);
  - P4-03, Q-4dL7-23, -28, -33 (the names of the unported callees, the
    asset cache, the music environment's method): `l7/map_model` (L5),
    then `l7/scene_map_sections` (L10), `l7/spatial_map_sections` (L16),
    `l7/lens_flare` and `l7/sky` (L19);
  - P2-21, Q-4dL2-3 (the setter of `AnimationSettings::default_mode_flag`):
    `l2/director` (L6);
  - P4-02, P3-19, Q-4dL8-13 (the names of the lifecycle, presentation and
    behaviour bits): `l8/script` (L8);
  - P2-16, Q-4dL8-9 (`ModelWorld::asset_data`): `l8/script` (L8), then
    `l8/loader` (L14);
  - P4-03, Q-4dL4-18 (the EEPROM read and write): `l4/saves` (L11);
  - P2-17, Q-4dL8-22 (`RomSource::halfword`): `l8/chuffy` (L13);
  - P2-23, Q-4dL5-4 (`sparkle_init`, `sparkle_free` with arguments):
    `l5/sparkle_presets` (L17);
  - P2-22, Q-4dL5-1 (the last-bounce hook value): `l5/water_presets`
    (L19).
- **Measures:** 4d-0, K-pod, K-freeze and K-S5 each get a row of their own
  in `PORTING_MEASURES.md`. Each unit's row counts its functions (a unit
  of a cycle only those its cycle's step left).

**The functions two plans claim (the author's answer to Q-4d-14).**
46 functions have a row in two 4d plans. The order above uses the owner
the author confirmed for each (`B/workers/w1/order/ownership_pending_4d.tsv`):
- the 31 entry points of `bs/kaz/stilt.c`: `s3/kazooie_wading_boots`
  ports them; `s3/wading_boots`' rows of the same numbers mean its own
  entry points of `bs/blongleg.c` (its table says so). Owner unchanged;
- `func_80800000_bsbtrot`: `s2/talon_trot` (C1); the row of
  `s2/trot_shoes_wonderwing` (C13) means the function of `bs/bwhirl.c`
  (its F20). Owner unchanged;
- `func_80800068_chnewfreezy`: **`l9/freeze_block`** (its F3 merges it
  with its neighbour; `l9/freeze_chunks` C4 says "merged into" that row).
  Moved from `freeze_chunks`; it is one of K-freeze's functions;
- 13 functions of `bs/firstp.c` that `s5/first_person` covers only by the
  ranges of its F7 and F24 rows, while another S5 unit names each one:
  **`s5/viewmodel`** for `func_80807DD4`, `_7EEC`, `_7F24` (its F35,
  F36) and `_8B8C`, `_8C48`, `_8CAC`, `_8D80` (its F42), moved from
  `first_person`; `s5/aim` for `_8DB0` (F14), `s5/combat` for `_8F38`,
  `_90D8`, `_911C`, `_9198` (F17) and `s5/camera` for `_9250` (F15),
  unchanged.

This list decides over the group plans' rows, which stay as written: the
porter of `l9/freeze_chunks` leaves `func_80800068_chnewfreezy` to
`l9/freeze_block` (K-freeze), and the porter of `s5/first_person` leaves
the seven functions moved to `s5/viewmodel` (some of them in K-S5).

**How the order was found.** The run can be repeated with
`B/workers/w1/scripts/run8.sh` (on run 7's inputs: `run7.sh`), then
`order_steps_4d.py --steps` (the figures, the cycles' orders, the layers
and the tables). Both only read the decomp, the plans, the group crates,
the mapping and `oracle_build/us`, and print names and counts.
- **Owner:** as 4b §14 says; new in run 8: a function whose module is not
  4d's (the 32 above; `inputs/modules_4d.txt` lists 4d's modules) is left
  out, and the owners above apply.
- **The form of each function** (`B/workers/w1/order/levels_4d.tsv`, by
  `levels_4cd.py`): method, pure function, trait method or world function,
  from the group crates' `doc(alias)` lines and the doc lines of this
  plan's scratch crate (`blocks.rs`, `memory.rs`, `objects.rs`,
  `traits.rs`). A table entry made by the `hooks!` macro is a family's
  thin hook (G6), not a call.
- **Dependency:** a mention of an owned function in a function body, from
  the decomp's C and the machine code of `oracle_build/us` (as run 7).
  Between two plans it counts when the callee is a method or a pure
  function; when both are states or transformations of one family (the
  same module, or the family's common part: `states::kazooie`,
  `bee::states`, `mumbo::states::common`; S5's module with its
  submodules, Q-4d-13) in one group; or when neither is a state and both
  lie in one module. A use as a value counts unless a plan routes it
  through a trait or an enum (`B/workers/w1/order/r4d_rules.tsv`): the
  drone interrupt that `t1/van`, `t3/trex` and `s4/sack_pack` name is a
  thin hook over `PlayerStatesWorld::drone_interrupt` (G6); the handlers
  that `l8/chuffy` and `l4/cheats` give the option menu are
  `OptionHandler` variants; the cues that `l2/character` names are a
  `CueScript` run through `CutsceneWorld::run_cue_script`. The five uses
  as a value inside S5 (`s5/first_person` hands `s5/combat`'s fire, hit
  and anchor functions to the deferred calls) are calls of one family.
  A callee whose form is not known is taken as direct (one:
  `anseq_entrypoint_9`, which `l2/character` calls twice).

**The author's answers (2026-11-19).**
- **Q-4d-13. S5 as one family.** S5 is one Rust module with five
  submodules, one class-5 family with one session and one memory
  (`s5/first_person.md` §1). Options: (a) one family for R-states: its six
  units call each other directly, one cycle, the step K-S5; (b) each
  submodule a family of its own: 148 calls between S5's units become
  stubs, and `PlayerStatesWorld` would need methods for their callees.
  Recommended: (a). **Answer: (a).**
- **Q-4d-14. The owners of the 46 functions two plans claim** (above).
  Recommended: as listed (eight moved, 38 unchanged). **Answer: as
  listed.**
- **Q-4d-15. The units of one root in one layer.** Options: (a) as many
  units of a root in a layer as the order allows, the forwarding lines
  merged one unit after another; (b) a limit per root and layer, at the
  price of more layers. Recommended: (a), since 4d-0 writes every
  forwarding stand-in and a unit changes only the lines of its own
  methods. **Answer: (a).**

**Table: the cycles' steps** (40 functions pulled forward):

| Step | Plan | Originals |
|---|---|---|
| K-S5 | `s5/aim` (10) | `func_80801B64_bsfirstp`, `func_80801BDC_bsfirstp`, `func_80801C18_bsfirstp`, `func_80801C74_bsfirstp`, `func_80801D30_bsfirstp`, `func_80801D70_bsfirstp`, `func_80802438_bsfirstp`, `func_808067B0_bsfirstp`, `func_80809D94_bsfirstp`, `func_80809DA0_bsfirstp` |
| K-S5 | `s5/combat` (2) | `func_80802ED4_bsfirstp`, `func_80803124_bsfirstp` |
| K-S5 | `s5/first_person` (4) | `func_80802458_bsfirstp`, `func_80802484_bsfirstp`, `func_80802A40_bsfirstp`, `func_80807D70_bsfirstp` |
| K-S5 | `s5/viewmodel` (11) | `func_808001D0_bsfirstp`, `func_808001FC_bsfirstp`, `func_80800290_bsfirstp`, `func_808003B4_bsfirstp`, `func_80800424_bsfirstp`, `func_80800858_bsfirstp`, `func_808024DC_bsfirstp`, `func_80802508_bsfirstp`, `func_80808C48_bsfirstp`, `func_80808CAC_bsfirstp`, `func_80808D80_bsfirstp` |
| K-freeze | `l9/freeze_block` (9) | `func_80800068_chnewfreezy`, `sufreezy_entrypoint_0`, `sufreezy_entrypoint_1`, `sufreezy_entrypoint_2`, `sufreezy_entrypoint_3`, `sufreezy_entrypoint_4`, `sufreezy_entrypoint_5`, `sufreezy_entrypoint_6`, `sufreezy_entrypoint_7` |
| K-pod | `l1/pod` (4) | `ncpod_entrypoint_11`, `ncpod_entrypoint_4`, `ncpod_entrypoint_8`, `ncpod_entrypoint_9` |

**Table: the layers** (at most 7 porters; the functions and bytes of the layer's steps and units):

| Layer | Porters | Functions, bytes |
|---|---|---|
| L1 | 4d-0 | – |
| L2 | `l9/bounce`, K-S5, `l3/zoombox_data`, `l5/mumbo_magic`, `l8/timed_spline`, `l8/spline_follower`, `l9/homing` | 153, 22,660 |
| L3 | `s5/movement`, `l9/combat`, `l3/zoombox`, K-pod, `t1/detonator`, `s4/kazooie`, `s2/talon_trot` | 316, 50,040 |
| L4 | `s5/aim`, K-freeze, `l4/option_menu`, `l1/pod_dialog`, `t1/van`, `l1/pod_node_cam`, `t2/clockwork_kazooie` | 325, 51,940 |
| L5 | `s5/viewmodel`, `l9/freeze_chunks`, `s5/combat`, `t2/mumbo`, `t2/bee`, `l6/registry`, `l7/map_model` | 182, 34,728 |
| L6 | `l2/director`, `t3/submarine_component`, `l2/anim_seq`, `l8/warps`, `s5/camera`, `l7/map_state_store`, `l7/map_table` | 133, 12,904 |
| L7 | `l2/anim_cues`, `l2/character`, `t3/trex`, `s5/first_person`, `l3/exec`, `l5/exploders`, `t2/mumbo_states` | 458, 105,924 |
| L8 | `s4/kazooie_moves`, `s2/attacks`, `t1/washing_machine`, `l6/vp`, `s2/crouch_cluster`, `l8/script`, `t2/bee_states` | 337, 64,676 |
| L9 | `l4/pause_menu`, `s2/flight_and_carry`, `l5/ambient_kinds`, `l5/fire`, `t1/snowball`, `s2/trot_shoes_wonderwing`, `s4/taxi_pack` | 368, 55,256 |
| L10 | `s4/sack_pack`, `t3/golden_goliath`, `l7/scene_map_sections`, `s3/swim_underwater`, `s3/fly`, `l4/infobar`, `s2/scenes` | 402, 52,100 |
| L11 | `s3/kazooie_fly`, `l1/modes`, `l1/node_db`, `l4/cheats`, `l1/modes_placed`, `l4/saves`, `l7/zone_bounds` | 360, 45,464 |
| L12 | `s4/shack_snooze_pack`, `s1/drone_transform`, `t3/submarine_states`, `s4/talon_torpedo`, `l1/pod`, `l6/water`, `s1/jump` | 307, 40,368 |
| L13 | `t3/stony`, `l2/credits`, `s3/kazooie_swim`, `s1/walk`, `s1/die`, `l8/chuffy`, `s3/wading_boots` | 272, 37,752 |
| L14 | `l6/twinkle`, `s1/stand`, `l1/first_person`, `t1/vehicle_swim`, `s1/ledge_hang`, `s1/drone_walks`, `l8/loader` | 215, 34,216 |
| L15 | `l8/player_control_zone`, `s3/kazooie_wading_boots`, `l7/prop_search`, `l4/screen_text`, `l9/deflect`, `l2/ticker`, `l8/map_exits` | 153, 30,076 |
| L16 | `l6/furnace_fire`, `l6/bounce`, `l5/lights`, `s1/drone`, `l1/player_camera`, `l7/spatial_map_sections`, `s3/swim` | 158, 23,428 |
| L17 | `l7/cube_grid`, `s3/kazooie_glide`, `l9/gas_fog`, `s3/banjo_swim`, `s4/banjo_flip_pack_whack`, `l6/light`, `l5/sparkle_presets` | 125, 17,908 |
| L18 | `s1/climb`, `t3/submarine_torpedo`, `l5/footsteps`, `l3/camera`, `l9/water_current`, `l9/freeze_block`, `l7/props` | 95, 13,780 |
| L19 | `l7/lens_flare`, `l5/water_presets`, `l7/lifecycle`, `l4/world_unlocks`, `l6/flash`, `s1/rest`, `l7/sky` | 87, 9,756 |
| L20 | `t3/submarine_sonar_ping`, `l7/level`, `l8/floater`, `l3/first_time` | 17, 2,852 |
| L21 | s1/state_hook | – |
