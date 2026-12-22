# Plan: `actors::bosses::mr_patch` (from `ch/inflatableboss.c`, decomp `dd255b2`; Mr. Patch)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-8 (2026-12-22):** the callees, messages, flag accessors, bounds and module paths are aligned with main (`main` at `beda6cd`); the record of every change (old → new), the items main lacks (M1–M8) and the questions PC-5b8-1 to PC-5b8-9 (answered provisionally by D-W5-76 to D-W5-79, 2026-12-22) is `claude-workspace/wave5/coord/plancheck/PC_5b-8.md`. The plan's own questions keep their history: where an Answered line names a (P) item that main now has under another name, main's name in the plan's tables wins; `mr_patch.md` §0.6 maps every callee to main's item. Bounds follow rule 19a as `mr_patch.md` §0.1 states it (no group base trait); the shared boss shot is `actors::bosses::mr_patch::boss_shot` (PC-5b8-1, D-W5-76).

> **PROGRESS NOTE (group planner 5b-8; a resumed run starts here)**
>
> - **State (2026-11-21): done.** All six plans written (the table
>   below); the group report is final (last section of this plan). All
>   ten TUs read in full: `inflatableboss.c`, `inflatablebossdoor.c`,
>   `balloonbomb.c`, `spotlight.c`, `anglerboss.c`,
>   `anglerboss/bubble.c`, `anglerboss/door.c`, `anglerboss/flare.c`,
>   `statueboss.c`, `statuebossbits.c` (readable copies in
>   `workers/p5/g5b8/out/rd_*.c.txt`, per-function digests in
>   `out/dig_*.txt`). Declarations of all units compile in
>   `workers/p5/g5b8` (`tools/check.sh`, `cargo check`);
>   `tools/cover.sh` checks that the aliases cover all 164 functions,
>   each once.
> - **The cut (164 functions, about 5,545 lines of C):**
>
> | Unit (plan) | Rust file | From | Functions | Lines |
> |---|---|---|---:|---:|
> | `mr_patch.md` (this plan) | `mr_patch.rs` (plan check 5b-8: main's layout, no `mod.rs`) | `inflatableboss.c` (0x13C) | 38 | 1376 |
> | `mr_patch_parts.md` | `mr_patch/{arena_door, balloon_bomb, spotlight}.rs` | `inflatablebossdoor.c`, `balloonbomb.c`, `spotlight.c` | 25 | 592 |
> | `lord_woo_fak_fak.md` | `lord_woo_fak_fak.rs` | `anglerboss.c` without the lure light (0x45D) | 33 | 1382 |
> | `lord_woo_fak_fak_parts.md` | `lord_woo_fak_fak/{lure_light, bubble, door, flare}.rs` | `anglerboss.c` (lure, 0x45E), `anglerboss/{bubble, door, flare}.c` | 21 | 621 |
> | `targitzan.md` | `targitzan.rs` | `statueboss.c` (0x447) | 33 | 1256 |
> | `targitzan_parts.md` | `targitzan/{parts, dart, shield, arena_door}.rs` | `statuebossbits.c` | 14 | 318 |
>
> - **Tools:** `workers/p5/g5b8/tools/` (`digest.py` per-function lines,
>   calls, cases; `look.py`, `short.py` the callees' names in the
>   plans and crates; `fns.sh` the functions per TU; `check.sh`,
>   `cover.sh`).
> - **Answers applied (2026-12-12):** the catalog's answers
>   (`wave5/QUESTIONS_W5.md`) for all fourteen ids Q-5b8-1..14, in this
>   plan and the unit plans, and where they touch the group P1-03's
>   message table (0x2F `DIALOG_STEP`, 0x49 `MAP_LOADED`), P1-24's
>   renames, P1-11's spawn guard and P4-01 (`enable_timer`); the scratch
>   crate follows. **Open:** nothing of the group's own; waiting on
>   others: stage F's neutral accessors and `ReplyRef` variants (P1-17,
>   P1-22), the owners' names for the (P) demands (4a, 4b, 4c, 4d L1:
>   P2-24, P2-26, P2-28, P2-32), the owners of actor 0x298 and kind
>   0x112's block type (P4-04).

## 0. For the whole group (read with every plan of 5b-8)

### 0.1 The pattern

Three boss fights with their arena kinds. **Mr. Patch** (0x13C, Witchyworld's
big top) is a patched balloon: the player shoots his twelve patches;
he wanders, throws **balloon bombs** (0x13D), calls **helpers**; the
arena's **spotlights** (0x34D) follow him; Conga's message lets the
player walk in through the **arena door** (0x46E). **Lord Woo Fak Fak**
(0x45D, Jolly Roger's Lagoon) swims between five waypoints, first with
six boils, then with his eye; his **lure light** (0x45E) hangs at his
lure, he spits **flares** (0x45F) and blows **bubbles** (0x460) that trap
the player; his **door** is 0x46C. **Targitzan** (0x447, Mayahem
Temple) is a totem of five spinning sections; the player shoots the
hittable parts of the current section; he shoots **darts** (0x448),
calls minions (0x112, 5b-1's walker kind) and guards (0x1C8); the
**shield** (0x449) protects the player, the **top piece** (0x44F) sinks
as sections go, the **arena door** is 0x450.

- **Modules** (K2): the mapping's, one file per mapping module in
  main's layout (plan check 5b-8): in `bt_game_content`,
  `actors/bosses/mr_patch.rs` with `mr_patch/{arena_door, balloon_bomb,
  spotlight, boss_shot}.rs`, `lord_woo_fak_fak.rs` with
  `lord_woo_fak_fak/{lure_light, bubble, door, flare}.rs`,
  `targitzan.rs` with `targitzan/{parts, dart, shield, arena_door}.rs`;
  no `mod.rs`. `actors::bosses` is a prefix, not a mapped module:
  `actors/bosses.rs` holds only the `pub mod` lines (standing placement
  rule, 2026-12-19). Child items `pub(super)` where the parent calls
  them (p).
- **Data blocks:** each boss's block 0 is its own struct by the
  descriptor's size (`MrPatch` 0x4A0, `WooFakFak` 0x130, `Targitzan`
  0x1D4; R-zero), Mr. Patch's block 1 is the expression (R-view). The
  spotlight (0x3C) and the balloon (4) have small blocks. Views do not
  overlap (checked by offset in each plan's §3).
- **Local blocks:** kinds moved by `move_actor` / `move_actor_scaled`
  keep main's `subsystems::physics::steps::Motion` (`anchor` words 0..2,
  `speed` word 3, `velocity` words 4..6, `vertical` word 7) as their
  local block, with `impl KindState for Motion` in the core (D-W5-60;
  whichever unit lands first adds it, D-W5-78; M4). The
  words a kind uses otherwise are private views by use (R-motion; 5b-3's
  pattern), an integer through `f32::to_bits` / `f32::from_bits`
  (D-W5-67): Mr. Patch `body_radius` = `velocity.x` (main's
  `move_actor_scaled`, the step of his mode 5, only scales and restores
  `speed`, and his forward step reads `Motion` without writing it: the
  word survives, Q-5b8-9 option (a)); the bubble `trap_time` =
  `anchor.x`, `presses` = `anchor.y` as `i32` bits, `wobble_period` =
  `vertical`; the flare `ring_angle` = `anchor.x`; Lord Woo Fak Fak, the
  balloon and the dart use `speed` and `velocity` only. The shield has
  its own `ShieldLocal` (R-local).
- **Cross-kind access** goes through the partner (5-0 Q-5-5) or the
  marker: the spotlight keeps Mr. Patch at +0x3C and reads his
  `body_radius` (R-other); the balloon keeps him; the bubble and the
  flare keep Lord Woo Fak Fak, he keeps the lure light and the mouth
  actor as markers in his block; his pre-draw reads the lure's light
  handle (+0x54: `kind::word_of(target_yaw)`, T26, Q-5-4; R-other); the dart sends `SHOT` to the
  shield and reads its hit count (R-other).
- **States** are `AnimationIndex` constants (`states::…`); every
  `match` on a state ends with `_ => {}`.
- **Descriptors** (each plan's §6.1): main's `KindEntry` /
  `ActorInfo` with `kind_entry(OVERLAY, DESCRIPTOR, …)` and the ROM
  values from `kind_data(OVERLAY, address)` (plan check 5b-8). Slots:
  handlers `Some(HandlersRef::DAMAGEABLE)` for `func_80108ED0` (no new
  place); an empty slot is `None`; the standard draw (`func_80101870`)
  and the alternative update (`func_80105834`) are small hook functions
  of the module that call the services methods `set_standard_draw` and
  `follow_path` (as `collectibles::jiggy::shared::{standard_draw_hook,
  follow_path_hook}`); the top piece's `do_nothing` and
  `draw_nothing_with_model` are main's (§0.6); the spawn slot is the
  standard one (`construct_actor`). An original that becomes no code of
  its own keeps its alias on an empty `fn` (alias rule, 2026-12-20).
  The three arena doors take 5a-1's `door::update`, `door::on_message`
  (`interactables::door::run`, 5-0 T5).
- **Messages** are `Message` constants (§0.4); a hook replies 1 when
  handled, 0 otherwise, unless a row says.
- **Services** (rule 19a, 5-0 §3.5's Amendment (2026-12-20); plan
  check 5b-8): every module declares a narrow `<Kind>Services:
  ActorWorld` (`+ ContentWorld` where it reads its data or its
  `Content` state) and the bundle `<Kind>World` with a blanket impl, in
  its own module. A callee whose port item's bound lies inside
  `ActorWorld` is called directly; every other callee is a services
  method with the exact name and signature of main's item, or of the
  core world trait that already has it (§0.6, last column; e.g.
  `ProgressWorld::progress_flag`, `PhysicsWorld::move_actor`,
  `CameraWorld::main_enter_pod_with_node_camera`). The traits (names by
  D-W5-76): `BossShotServices: ActorWorld` (T-G1);
  `MrPatchServices: BossShotServices + ContentWorld`,
  `BalloonBombServices`, `SpotlightServices`,
  `MrPatchArenaDoorServices: DoorWorld`; `LordWooFakFakServices:
  BossShotServices + ContentWorld`, `LureLightServices`,
  `WooFakFakBubbleServices`, `WooFakFakDoorServices: DoorWorld`,
  `WooFakFakFlareServices` (main's core already has a `FlareServices`,
  the lens flare's); `TargitzanServices: BossShotServices +
  ContentWorld` with `TargitzanWorld: TargitzanServices + WalkerWorld`
  (5b-1's library for the minions, PC_5b-1 §8, D-W5-72's pattern),
  `TargitzanDartServices`, `TargitzanShieldServices`,
  `TargitzanArenaDoorServices: DoorWorld`. Dialogs use the port item's
  `start_dialog(owner, dialog, options, &camera_target, argument)` (as
  `WeldarDoorServices`; every call of the group passes a camera point).
  There is no group base trait: its only home would be `actors::bosses`
  itself, which the placement rule forbids (the draft's `BossWorld`,
  `group.rs`, the macros `bundle!`, `hooks!` and the stand-ins are not
  ported).
- **Data** (K6): `MrPatchContent`, `LordWooFakFakContent`,
  `TargitzanContent` in `Content::bosses` (`state.rs` `Bosses`, an
  empty struct on main: each boss's unit adds its field, M6); one
  `…Data` struct per TU with its ROM tables (PORTING_GUIDE §8: tables
  stay tables, read at run time). Code literals (actor ids, text ids,
  flags, states) are named constants of their unit (`ids`, `flags`,
  `texts`, `states` modules).
- **Handles** of other actors are `Option<MarkerId>` (5b-4 §0.1).
- **Actor ids** that another kind names (spawned, sent to, searched
  for) become `bt_game_content::actor_ids` constants in whichever unit
  comes first (D-W5-68; 5b-4's precedent); the dummy jiggy 0x298 is
  main's `collectibles::dummy_jiggy::DUMMY_JIGGY` (Q-5b8-10), the walker
  minion 0x112 is 5b-1's warrior. Ids only the module itself uses stay
  in its `ids` module.
- **T-G1. The boss shot** (`actors::bosses::mr_patch::boss_shot`:
  below the first boss by the standing placement rule, as
  `gargoyle::lob`; D-W5-76; the draft's `group::boss_shot`). All three
  bosses keep a "shot held" byte (Mr. Patch +0x49D, Lord Woo Fak Fak
  +0x12B, Targitzan +0x1CD) and the same pair of functions: *start* (a
  held shot is replaced: release first and or
  `PodFlags::LETTERBOX_IN_AT_ONCE` (main's name of the flag 0x2000; the
  plan's `REPLACES_HELD`, P2-32) into the flags; then
  `main_enter_pod_with_node_camera(track, target, node, flags)`; held)
  and *release* (held → `main_release_pod(false)`: main's G15 says entry
  14 passes 0, which settles Q-5b8-4's register question; not held).
  `BossShotServices: ActorWorld` carries the two pod methods with
  main's signatures (as `WaspStatueServices`, `WeldarDoorServices`):
  `main_enter_pod_with_node_camera(&mut self, track: Option<MarkerId>,
  target: Option<MarkerId>, node: i32, flags: PodFlags) -> bool` and
  `main_release_pod(&mut self, keep_view: bool) -> i32`; `start` and
  `release` are generic over `<W: BossShotServices, S: ShotHolder>`. The three copies differ only in the block offset of the byte
  and in which markers they pass (Mr. Patch and Lord Woo Fak Fak: the
  given track or their own marker, target their own; Targitzan: track
  his own, no target). One generic function each over the trait
  `ShotHolder` (§6.7: merged, every original an alias; the per-boss
  `shot(world, actor, node, flags)` keeps each boss's thin wrapper
  where the C has one). The near-copy list (`nearcopy_w5_coarse.txt`
  shape `d394e615`) pairs two of the three releases; the third is the
  same by reading.

### 0.2 Flag views and fields this group names or needs (R-bit, L1)

Main's names (plan check 5b-8; the accessors are in
`actors::framework::{flags, markers, array}`):

| Where | Bits / bytes | View on main | Owner | Readers / writers in the group |
|---|---|---|---|---|
| actor +0x18 (local) | words 0..7 | `Motion` (`anchor`, `speed`, `velocity`, `vertical`) with private views by use (§0.1; D-W5-67) | on main; `impl KindState for Motion` by 5b-1 U1 or the first user (D-W5-60, M4) | Mr. Patch, Lord Woo Fak Fak, balloon, bubble, flare, dart |
| actor +0x18 (local) | words | `ShieldLocal` (R-local) | this group | shield |
| actor +0x3C | – | `Actor::partner: Option<MarkerId>` (Q-5-5) | on main | spotlight, balloon → Mr. Patch; bubble, flare → Lord Woo Fak Fak; the minions; the dart (what it bumped) |
| actor +0x50, +0x54 | – | `Actor::target_pitch`, `Actor::target_yaw` (`f32`) | on main | Mr. Patch, spotlight, Lord Woo Fak Fak |
| actor +0x54 | word | `kind::word_of(target_yaw)` / `kind::float_of_word` (T26, Q-5-4) in a private view: a light handle (lure, flare), the shield's hits | on main | lure light, flare, shield; Lord Woo Fak Fak reads the lure's, the dart the shield's |
| actor +0x58 | – | `Actor::timer` | on main | all bosses, spotlight, bubble (its age), dart, shield, lure |
| actor +0x9B | byte | `Actor::alpha()`, `set_alpha_and_stop_fade` (`kit::fade`) | on main | Lord Woo Fak Fak (pre-draw), lure |
| lifecycle +0x64 | 16 | `LifecycleFlags::visible` | on main | Mr. Patch, Lord Woo Fak Fak (lure), lure, mouth actor |
| | 17 | `LifecycleFlags::pending_delete` | on main | balloon |
| | 20 | `LifecycleFlags::kind_latch` (private views) | on main | Mr. Patch (radius), balloon (burst once), flare (homing) |
| ids +0x6C | 8..0 | `ActorIds::kind_value`, `set_kind_value` (nine bits, wraps) | on main | balloon (patches left), flare and bubble (player slot) |
| territory +0x70 | 15..10 | the state (`TerritoryFlags::kind_state`; the framework's state calls) | on main | all |
| | 0 | `TerritoryFlags::sounds_are_positional`, `set_sounds_are_positional` (the plan's `positional_sounds`) | on main | Mr. Patch, Lord Woo Fak Fak, the jiggy, flare, door |
| behaviour +0x74 | 30 | `BehaviourFlags::talk_latched`, `set_talk_latched` (private view: a dialog of his runs) | on main | Mr. Patch |
| | 17 | `BehaviourFlags::in_snapshot`, `set_in_snapshot` (constructor-set; Targitzan clears it on the minions) | on main | Targitzan |
| | 15..7 | the variant (`BehaviourFlags::placement_value`) | on main | spotlight |
| | 3..0 | the draw mode: `BehaviourFlags::draw_mode` and `set_draw_mode` (`func_8010A85C`) | on main | all bosses |
| presentation +0x78 | 15..14 | `PresentationFlags::shadow_mode`, `set_shadow_mode` | on main | lure light |
| | 13..12, 11..9 | `PresentationFlags::blink_state`, `blink_step` and their setters (the eye's blink) | on main | Lord Woo Fak Fak (state 11 writes 1 and 3) |
| | 7..6 | `PresentationFlags::light_mode`, `set_light_mode` (4a g1's resource set-up reads it) | on main | Lord Woo Fak Fak (writes 3), Mr. Patch (reads) |
| activity +0x7C | 12 | `ActivityFlags::drawn_this_frame`, `set_drawn_this_frame` (the plan's `frame_flag`) | on main | all bosses, bubble |
| marker +0x10 | – | the skeleton (`metrics::bone_matrices_of`) | on main | Mr. Patch; Targitzan's hit test (inside `sphere_hits_model`) |
| marker +0x18 | 20..17 of the word (bits 4..1 of the flags halfword) | the struck hit volume: `Marker::contact_kind`, `set_contact_kind` (D-W5-9). Not `Marker::hit_test_parts` (D-W5-72), which is bits 4..1 of `actor_slot`, another field | on main | Mr. Patch, Lord Woo Fak Fak |
| marker +0x1E | three shorts | `Marker::centre: ShortVec3` (the bubble clears it every frame) | on main | bubble |
| marker +0x24 | 31..22 | `MarkerPacked::kind()` (0 a player) | on main | bubble |

### 0.3 Demand of the group (R-up)

| Item | Original | Owner | Planned as | Units |
|---|---|---|---|---|
| G1 | the fields of §0.2 formerly unnamed | 4a's flag table (P1-17; wave-4 change) | on main: `talk_latched`, `in_snapshot`, `blink_state`, `blink_step`, `light_mode`, `Marker::contact_kind`, `Marker::centre` (§0.2); private views by use (Q-5b8-2) | all |
| G2 | kit entries without a 5-0 row: `_subaddieDll_entrypoint_10`, `_12`; `_subaddieskeleton_entrypoint_2`, `_3`; `_subaddieaudioloop_entrypoint_7`; `_subaddiefind_entrypoint_0`; `_subaddieaudioquick_entrypoint_1`; `_suexpression_entrypoint_7`, `_8`, `_10`, `_19`; `_subaddiecustomhits_entrypoint_0`; `_chbaddiesetup_entrypoint_5` with `_10` | 4a g1, g3; 4d | on main (§0.6): `GroundRect::between_props`, `GroundRect::random_point`; `kit::skeleton::drawn_point`, `drawn_point_or_position`; `kit::audio::update_source`; `kit::find::nearest_to_point`; `kit::audio::new_one_shot`; `Actor::acquire_expression`, `release_expression`, `expression::update_expression`, `apply_look_at`; `kit::custom_hits::use_custom_hits`; `HitWorld::queue_reward_spawn(words: [u32; 5])` (Q-5b8-3) | all |
| G3 | the pod flag 0x2000 (a held shot replaced) | 4d L1 (`pod.md`, `PodFlags`) | on main: `PodFlags::LETTERBOX_IN_AT_ONCE` (P2-32's `REPLACES_HELD`); `_capod_14` is `main_release_pod(keep_view: false)` (main's G15) (Q-5b8-4) | T-G1 |
| G4 | the reply of `TARGET_POINTS` naming content-held points | stage F (`ReplyRef`) | **missing** (M1): `ReplyRef::MrPatchTargets`, `ReplyRef::WooFakFakTarget` and their resolution in `bt_game`'s `FrameworkWorld::target_points` (now `not_ported!`), as 5b-4's `Hag1TargetPoint` (P1-22; Q-5b8-6) | Mr. Patch, Lord Woo Fak Fak |
| G5 | the messages 0x9F `PARTY_DEFEATED`, 0xA2 `TARGET_POINTS` | 5b-4 U9 or the first 5b-8 boss (D-W5-78) | **missing** (M2) in main's catalogue; whichever of 5b-4 U9 and a 5b-8 boss lands first adds them (D-W5-78) | all three bosses |
| G6 | the flag 0x9C | 4b-4's flag table (P2-27) | **missing** (M3): `GameFlag::MR_PATCH_BEATEN` beside `GameFlag`; `mr_patch::flags::BEATEN` re-exports it (Q-5b8-7) | Mr. Patch, arena door, spotlight |
| G7 | `Motion` as a local block | whichever unit lands first (D-W5-78, amending D-W5-60) | **missing** (M4): `impl KindState for Motion` | Mr. Patch, Lord Woo Fak Fak, balloon, bubble, flare, dart |
| G8 | Targitzan's custom-hit table | U5 (D-W5-77) | **missing** (M5): `CustomHitsRef` 4 as `bt_game_content::handlers::TARGITZAN` (D-W5-77), and its entry in `bt_game`'s registry (`HandlerWorld::custom_hits`) with the hook `targitzan::hit_test` | Targitzan |
| G9 | the bosses' `Content` state | this group | **missing** (M6): the fields `mr_patch`, `lord_woo_fak_fak`, `targitzan` of `state.rs` `Bosses` (each boss's unit adds its own) | the three bosses |

Every other callee is an existing item on main: §0.6 lists each
original with main's item and how the kinds reach it (directly, or a
services method with that item's or the existing trait's name and
signature). The draft crate's stand-ins (`group.rs`) are not ported.

Looked for existing types (grep inside WSL over the round-1 and 5b
scratch crates and the 4a..4d scratch crates, without `target/`;
`out/look.txt`, `out/pod.txt`, `out/kit.txt`): `PodFlags`, `LightId`,
`CollectibleRef`, `AppearFlags`, `CustomHits`, `HitTestHook`,
`DoorOptions`, `MarkerPoint`-like records (`prop_of_id_and_selector`'s
answer), `Motion`, `MoveResult`. Used, not declared again, except the
stand-ins `group.rs` copies for `cargo check`. On main (plan check
5b-8): `PodFlags`, `LightId` (`bt_render::lighting`), `EmitterId`,
`SourceId` (`bt_audio::sfx`, the loop sounds), `CollectibleRef`,
`AppearFlags`, `AppearKind`, `CustomHitsRef`, `CustomHits`,
`HitTestHook`, `DoorOptions`, `DoorStart`, `ExploderOptions`,
`DustKind`, `FadeFlags`, `TimerSlot`, `HudItem`, `PartyMode`,
`KeepOutMask`, `ControlLock`, `FoundProp` (`kit::marker`'s record: the
plan's `MarkerPoint`), `Motion`, `MoveResult` (`HIT_WALL`).

### 0.4 Messages the group reads or sends (P2-18: the senders' names; P1-01, P1-03)

| Id | Name | Owner | Readers / senders in the group |
|---|---|---|---|
| 0x06 | `TARGET_STAND_POINT` (4d T1, W4; reply vector) | 4d / 5a-3 | spotlight sends, Mr. Patch replies his head point |
| 0x07, 0x08 | `door::messages::OPEN`, `door::messages::CLOSE` (5a-1's module constants, P1-03; `interactables::door`) | on main | all three bosses send to their doors; Targitzan's `OPEN` to the shield |
| 0x0A | `conga::messages::WALK_IN`, declared by the sender Conga (P1-01 rule 2; P1-03: "5b-8 `mr_patch::WALK_IN` is 5c-5's Conga's") | 5c-5 (Conga sends) | Mr. Patch |
| 0x0A | `lord_woo_fak_fak::messages::BUBBLE_TIMED_OUT` (module constant, P1-03; 0x0A has no global name) | this group | bubble sends, Lord Woo Fak Fak reads |
| 0x0B | `SHOT_END` | 5a-1 | all three bosses (replies 4 or 3) |
| 0x1F | `PRE_DRAW` (W4) | 4a | Mr. Patch, Lord Woo Fak Fak, spotlight |
| 0x2C | `OWNER_GONE` (4d T3, W4), global (P1-03: 5b-8 uses it) | 4d | Lord Woo Fak Fak sends to the lure; bubble reads |
| 0x2E, 0x2F | `DIALOG_ENDED`, `DIALOG_STEP` (4a g3, W4; P1-03, not `DIALOG_CUE`) | 4a g3 | all three bosses; the step Mr. Patch only |
| 0x32 | `PLAYER_NOTICE` | 4a g3 | all three bosses |
| 0x3D | `AFTER_LOOP` | 4a g2 | all three bosses |
| 0x3E, 0x3F, 0x40 | `TOUCHED`, `STRUCK`, `SHOT` | 4a g3 | bubble; Mr. Patch; all bosses, balloon, flare, dart, shield |
| 0x49 | `MAP_LOADED` (P1-02, 4a g2 N47; not `CUTSCENE_STEP`) | 4a g2 | Lord Woo Fak Fak |
| 0x90 | `EXPLODED` (W4) | 4d L5 | Targitzan, shield |
| 0x95 | `ACTIVATED` | existing | all three bosses |
| 0x96 | `PLAYER_DIED` (4d S5, W4; P1-03) | 4d S5 | all three bosses |
| 0x9C | `Message::POSE` (main's catalogue name for P1-03's `POSE_BONES`) | on main | Targitzan |
| 0x9F | `PARTY_DEFEATED` (global, P1-03; **missing** in the catalogue: whichever of 5b-4 U9 and a 5b-8 boss lands first adds it, M2, D-W5-78) | 5b-4 (Q-5b4-1) | all three bosses |
| 0xA2 | `TARGET_POINTS` (global, P1-03; **missing** as 0x9F) | 5b-4 (Q-5b4-1, -2) | Mr. Patch, Lord Woo Fak Fak |

Text ids of `DIALOG_ENDED` / `DIALOG_STEP` (0x10xx, 0xFxx, 0xCEB) are not
messages; they are each unit's `texts` constants. Checked against main's
catalogue (`actors::framework::messages`, plan check 5b-8): 0x06, 0x0B,
0x1F, 0x2C, 0x2E, 0x2F, 0x32, 0x3D, 0x3E..0x40, 0x49, 0x90, 0x95, 0x96
are there under the names above; 0x2C `OWNER_GONE` stays global (main's
doc: the drone sends it to its captor when the player is released, the
bubble's case). 0x0A has no global name on main (main's other users keep
module constants too, e.g. `mumbo_pad`'s).

### 0.5 The group's questions

- **Q-5b8-1 (against 5-0's message table, P2-18; 5c-5, 5b-3, 5b-4).
  Message names.** 0x0A has two meanings here: Conga's walk-in to Mr.
  Patch (5c-5's sender) and the bubble's time-out to Lord Woo Fak Fak
  (own sender and receiver). The group adopts 0x06 `TARGET_STAND_POINT`,
  0x2C `OWNER_GONE`, 0x9C `POSE_BONES`, 0x9F `PARTY_DEFEATED`, 0xA2
  `TARGET_POINTS` as their owners name them (global names, P1-03).
  Options: (a) one constant per receiver for 0x0A (5c-5's Q-5c5-4
  recommendation); (b) one global name. Recommendation: (a); planned
  as (a), the rest as §0.4.
  **Answered (2026-12-12, P1-01):** P1-01's rule 2: no global name for
  0x0A; each meaning a module constant declared by its sender's module:
  Mr. Patch imports 5c-5's `conga::messages::WALK_IN`, the bubble's
  time-out is `lord_woo_fak_fak::messages::BUBBLE_TIMED_OUT`; the other
  ids keep their global names (§0.4).
- **Q-5b8-2 (L1, against stage F and 4a g1; joins Q-5a4-11). Fields
  without a name:** behaviour +0x74 bit 17 (set by the constructor;
  Targitzan clears it on the minions it spawns), presentation +0x78
  bits 13..12 and 11..9 (Lord Woo Fak Fak sets 1 and 3 when the eye
  shows), bits 7..6 (4a g1's resource set-up reads them; Lord Woo Fak
  Fak writes 3 in the first update, Mr. Patch reads them in the draw),
  marker +0x18 bits 20..17 (the struck hit volume; 5a-4's provisional
  `contact_kind`), marker +0x1E (three shorts the bubble clears every
  frame). Recommendation: the owners name them; planned as neutral
  accessors on `ActorFieldsWorld` with the offsets in their doc
  (`presentation_7_6`, `set_presentation_13_12`, `set_presentation_11_9`,
  `contact_kind`), the marker +0x1E clear as a marker method, bit 17 as
  a behaviour accessor.
  **Answered (2026-12-12, P1-17):** one neutral accessor per field or
  bit range, named by position in 4a's flag table (all five are in
  P1-17's merged list); the kinds wrap private views.
- **Q-5b8-3 (against 4a g1, g3 and 4d). Kit entries without a 5-0 row**
  (G2). `_subaddieDll_10` (a node prop's territory record), `_12` (a
  random point of it), `_subaddieskeleton_2` (a bone's point, answer
  used), `_3` (the same into a buffer), `_subaddieaudioloop_7` (the
  loop by handle with the 3D argument), `_subaddiefind_0` (the nearest
  of an id), `_subaddieaudioquick_1` (a positional one-shot handle),
  `_suexpression_7`, `_8`, `_10`, `_19` (start, release, update,
  pre-draw), `_subaddiecustomhits_0` (install a hit table), 4d's
  `_chbaddiesetup_5` with `_10` (a deferred bouncing spawn).
  Recommendation: 4a's names where its plans have them; planned against
  those modules through the stand-in traits (`KitWorld`,
  `ExpressionWorld`, `DeferWorld`), each row names the entry.
  **Answered (2026-12-12, P2-24):** the plans' names go into 4a's
  blocks as (P) (wave-4 change, part A's work item); 4a's names win
  where its plans have them.
- **Q-5b8-4 (against 4d L1). The pod camera.** All three bosses or the
  flag 0x2000 into the shot's flags when a held shot is replaced; L1's
  `PodFlags` has no name for it. Their release calls `_capod_14` without
  an argument (K&R): the C passes whatever the first argument register
  holds, the boss's actor ([D]). Options: (a) L1 names 0x2000 and the
  port passes the register's value as the assembly shows; (b) the port
  passes `keep_view: false`. Recommendation: (a), the porter reads the
  assembly; planned as `PodFlags::REPLACES_HELD` (provisional) and
  `keep_view: true` (the register holds a non-null actor), marked [D].
  **Answered (2026-12-12, P2-32):** (a): L1 names 0x2000
  `PodFlags::REPLACES_HELD` (P); `_capod_14`'s K&R argument comes from
  the assembly [D] (the porter reads it).
- **Q-5b8-5 (against the mapping).** (1) `func_80800030_chstatuebossbits`
  is the dart's first update (the descriptor of entry 0 names it; it is
  empty); the mapping puts it in `targitzan::arena_door`.
  Recommendation: `targitzan::dart`; planned so (`targitzan_parts.md`).
  (2) The decomp comment of `func_80802910_chinflatableboss` calls it
  the defeat sequence; it starts the fight (category D, comment only).
  **Answered (2026-12-12, P2-34):** accepted: the dart's first update
  moves to `targitzan::dart` (P4-05 at the porting); the comment
  stands corrected here.
- **Q-5b8-6 (joins Q-5b4-2, against stage F's `ReplyRef`).**
  `TARGET_POINTS` replies a pointer to points the kind holds in a static
  buffer: Mr. Patch up to twelve (`B_80803020`, the count is the reply),
  Lord Woo Fak Fak one (`B_808030B0`). Options as Q-5b4-2: (a)
  `ReplyRefDemand` variants naming points in `Content::bosses`; (b) a
  vector list in the reply registers. Recommendation: (a); planned as
  `ReplyRefDemand::MrPatchTargets`, `::WooFakFakTarget` with the points
  in `MrPatchContent::target_points`, `LordWooFakFakContent::target_point`.
  **Answered (2026-12-12, P1-22):** (a): typed `ReplyRef` variants
  `ReplyRef::MrPatchTargets` and `ReplyRef::WooFakFakTarget` in stage
  F's `ReplyRef` (part A's work item), the points in the bosses'
  `Content` state.
- **Q-5b8-7 (against 5c-5 and 4b-4's flag table). Flag 0x9C.** 5c-5
  calls it `CONGA_GONE` by use; here Mr. Patch sets it when he is beaten
  (state 15 outside the replay), his door keeps it as its flag, his
  first update deletes him when it is set. Recommendation: one name
  from 4b-4's table for both groups (`MR_PATCH_BEATEN` by this side's
  use); planned as `mr_patch::flags::BEATEN` (p).
  **Answered (2026-12-12, P2-27):** one constant beside `GameFlag`:
  0x9C is `MR_PATCH_BEATEN`; `mr_patch::flags::BEATEN` re-exports it,
  5c-5's `CONGA_GONE` is an alias.

The units' own questions continue the numbers: Q-5b8-8, -9 (this
plan), -10 (`lord_woo_fak_fak.md`), -11, -12 (`targitzan.md`), -13
(`mr_patch_parts.md`), -14 (`lord_woo_fak_fak_parts.md`); the parts of
Targitzan raise none of their own beyond Q-5b8-5.

*Plan check 5b-8 (2026-12-22), the state on main of the answered
questions:* Q-5b8-1: 0x0A stays two module constants; Conga is not on
main (5c-5), so Mr. Patch imports `conga::messages::WALK_IN` once 5c-5
lands, or adds `actors/npc/conga.rs` with only `pub mod messages {
WALK_IN }` if he lands first (D-W5-78). Q-5b8-2: the five fields have main's
accessors (§0.2). Q-5b8-3: main's names are in §0.6. Q-5b8-4: main
names 0x2000 `PodFlags::LETTERBOX_IN_AT_ONCE`, and main's
`main_release_pod` (G15) documents that entry 14 passes 0, so the
release is `main_release_pod(false)`; the plan's `keep_view: true` and
its [D] go. Q-5b8-5: the mapping still puts `func_80800030` in
`targitzan::arena_door`; the move to `targitzan::dart` is made at
porting (M7). Q-5b8-6: the `ReplyRef` variants are missing (M1).
Q-5b8-7: `GameFlag::MR_PATCH_BEATEN` is missing (M3).

*Questions of the plan check 5b-8 (2026-12-22) for the whole group*
(`claude-workspace/wave5/coord/plancheck/PC_5b-8.md` §6; Targitzan's
PC-5b8-3 and -4 are in `targitzan.md` §11):

- **PC-5b8-1 (§0.1 T-G1). Where the shared boss shot lives.** The
  draft's `group::boss_shot` is no mapped module, nor is
  `actors::bosses`. Recommendation: `actors::bosses::mr_patch::boss_shot`,
  below the first boss (the standing placement rule).
  **Answered (provisional, D-W5-76, 2026-12-22):** `actors::bosses::mr_patch::boss_shot`;
  the other two bosses import it.
- **PC-5b8-2 (§0.1 "Services"). The services traits' names.** Main's
  core has a `FlareServices` (the lens flare); door, bubble, dart and
  shield are generic. Recommendation: kind-prefixed names as planned.
  **Answered (provisional, D-W5-76, 2026-12-22):** the kind-prefixed
  names as planned (as D-W5-72's `Hag1BatteryServices`).
- **PC-5b8-5 (§0.6, the three C2 rows). The services method for "intro
  text seen".** The port item is `show_map_intro_text(world,
  even_excluded: bool) -> bool` (all six calls pass true); `UiWorld`'s
  `intro_text_seen` carries the alias without the argument.
  Recommendation: the port item's name and signature.
  **Answered (provisional, D-W5-76, 2026-12-22):** the services method
  is `show_map_intro_text(&mut self, even_excluded: bool) -> bool`.
- **PC-5b8-6 (§0.3 G7). Who adds `impl KindState for Motion`** if a
  5b-8 unit lands before 5b-1 U1. Recommendation: whichever lands first.
  **Answered (provisional, D-W5-78, 2026-12-22):** whichever unit lands
  first adds it (amends D-W5-60); a later unit finds it on main and
  uses it.
- **PC-5b8-7 (§0.3 G5, §0.4). Who adds the messages 0x9F and 0xA2** if
  a 5b-8 boss lands before 5b-4 U9. Recommendation: whichever lands
  first adds these two; the rest stays with U9.
  **Answered (provisional, D-W5-78, 2026-12-22):** whichever unit lands
  first adds 0x9F `PARTY_DEFEATED` and 0xA2 `TARGET_POINTS` (amends
  D-W5-71); the `ASK_MODEL` rename, 0x9B and 0xB5 stay with 5b-4's U9.
- **PC-5b8-8 (C2 of this plan and of `targitzan.md`). Node-prop
  searches into smaller records.** The callee ignores the caller's
  count and collects up to 40; the callers have room for 20 + 20 (Mr.
  Patch's lists), 4 (Targitzan's guards) and one record per selector
  (the waypoints, the minion and player points). Recommendation: as
  P1-11.
  **Answered (provisional, D-W5-79, 2026-12-22):** as P1-11: the
  porter checks the maps (P1-11_CHECKS form); the port keeps at most
  the room's records and reports a list past the room (a guard never
  hit, a DEVIATIONS row, §9).
- **PC-5b8-9 (§6.3, Q-5b8-1). Conga's `WALK_IN`** if Mr. Patch lands
  before 5c-5's Conga. Recommendation: the first of the two units adds
  `actors/npc/conga.rs` with only the messages module.
  **Answered (provisional, D-W5-78, 2026-12-22):** whichever unit lands
  first adds `actors/npc/conga.rs` with only `pub mod messages {
  WALK_IN }`; Conga's unit fills the rest.

### 0.6 Callees on main (plan check 5b-8)

Every callee of the ten TUs, found on main by its `doc(alias)`
(`workers/w13/scratch/callmap.txt`). **Reached:** *direct* = the port
item's bound lies inside `ActorWorld` (or it is a method of `Actor`,
`Framework`, the flag words or the reply registers); *services* = a
method of the module's services trait (§0.1) with the exact name and
signature of main's item, or of the core world trait in the last column
where one already has the callee (rule 19a: an existing trait's name
wins); *descriptor slot* = named in `ActorInfo`, not called. Units: MP
`mr_patch`, MPp `mr_patch_parts`, W `lord_woo_fak_fak`, Wp
`lord_woo_fak_fak_parts`, T `targitzan`, Tp `targitzan_parts`.

Reading the rows of the unit plans with main's names: *say* is
`start_dialog`; *shot (node, flags)* is T-G1's start; *intro text seen*
is the map's title card, `show_map_intro_text(true)` (D-W5-76); *the
intro text (strings, index)* is `show_intro_text`; `frame_flag` is
`drawn_this_frame`; *bit 30* is `talk_latched`; *bit 17* is
`in_snapshot`; *the struck section* is `Marker::contact_kind`; *the
3D argument* / `positional_sounds` is `sounds_are_positional`;
*theme n* is `Music::set_theme_phase`; *HUD item* is `show_counter`;
*unlock / leave / restart replay* and *the replay* are the
`SessionWorld` methods of the front end (no port item on main yet; the
game's forwards are `not_ported!`, a runtime gap as in 5b-4); *lock*,
*unlock*, *walk*, *forced*, *placed* are the player API rows below;
*camera snap* is `place_player_camera_behind`; *the deferred bouncing
spawn* is `HitWorld::queue_reward_spawn`; *defer n* is
`defer_message(actor, n)`; `spawn_at` is `spawn_at_point`.

| Original | Units | Main item | Reached | Existing trait method (its name wins) |
|---|---|---|---|---|
| `_capod_entrypoint_13` | MP,W,T | `subsystems::camera::pod::main_enter_pod_with_node_camera` | services (bound PodWorld) | `CameraWorld::main_enter_pod_with_node_camera` |
| `_capod_entrypoint_14` | MP,W,T | `subsystems::camera::pod::main_release_pod(world, keep_view: false)` (main's G15: entry 14 passes 0) | services (bound PodWorld) | `CameraWorld::main_release_pod` |
| `_chappearfx_entrypoint_1` | MP,T | `subsystems::effects::appear_fx::appear_effect` | services (bound AppearBounds) | – |
| `_chappearfx_entrypoint_2` | MP,T | `subsystems::effects::appear_fx::appear_effect_now` | services (bound AppearBounds) | – |
| `_chbaddiesetup_entrypoint_10` | T | `actors::framework::deferred::spawn_bouncing`, queued through `HitWorld::queue_reward_spawn` (with `_5`) | services | `HitWorld::queue_reward_spawn` |
| `_chbaddiesetup_entrypoint_5` | T | `HitWorld::queue_reward_spawn(words: [u32; 5])` (with `_10`: the deferred bouncing spawn) | services | `HitWorld::queue_reward_spawn` |
| `_chbubble_entrypoint_0` | Wp | `effects::bubble::draw_bubble` | services | – |
| `_chcredits_entrypoint_1` | MP | `subsystems::cutscene::credits::parade_camera_node` | services (bound CreditsBounds) | – |
| `_chdoor_entrypoint_0` | MPp,Wp,Tp | `interactables::door::run::update` | library (`DoorWorld`) | – |
| `_chdoor_entrypoint_1` | MPp,Wp,Tp | `interactables::door::run::on_message` | library (`DoorWorld`) | – |
| `_chdoormake_entrypoint_3` | MPp,Wp,Tp | `interactables::door::build::make_sliding` | library (`DoorWorld`) | – |
| `_chdoormake_entrypoint_5` | MPp,Wp,Tp | `interactables::door::build::set_move_time` | library (`DoorWorld`) | – |
| `_chdoormake_entrypoint_6` | MPp,Wp | `interactables::door::build::set_open_delay` | library (`DoorWorld`) | – |
| `_chdoormake_entrypoint_8` | Wp,Tp | `interactables::door::build::use_sound_preset` | library (`DoorWorld`) | – |
| `_chexploder_entrypoint_12` | T | `subsystems::effects::exploder::api::set_exploder_radius` | services (bound ExploderBounds) | – |
| `_chexploder_entrypoint_15` | T | `subsystems::effects::exploder::api::set_exploder_dust` | services (bound ExploderBounds) | – |
| `_chexploder_entrypoint_3` | Tp | `subsystems::effects::exploder::api::explode` | services (bound ExploderBounds) | – |
| `_chexploder_entrypoint_5` | T | `subsystems::effects::exploder::api::explode_model` | services (bound ExploderBounds) | – |
| `_chexploder_entrypoint_6` | T | `subsystems::effects::exploder::api::set_exploder_speed` | services (bound ExploderBounds) | – |
| `_chexploder_entrypoint_9` | Tp | `subsystems::effects::exploder::api::set_exploder_section` | services (bound ExploderBounds) | – |
| `_chintrotext_entrypoint_1` | MP,W,T | `subsystems::ui::intro_text::show_intro_text` | services (bound IntroTextBounds) | `UiWorld::show_intro_text` |
| `_chintrotext_entrypoint_2` | MP,W,T | `subsystems::ui::intro_text::show_map_intro_text(world, even_excluded: bool) -> bool` (all six calls pass true) | services (bound IntroTextBounds) | not `UiWorld::intro_text_seen` (no argument): D-W5-76 |
| `_chlightfader_entrypoint_1` | W,Wp | `subsystems::effects::lights::fader::fade_out_light` | services (bound LightFadeBounds) | `EffectsWorld::fade_out_light` |
| `_fxgenlist_entrypoint_2` | MPp | `subsystems::effects::generic_presets::explosion_script` | services (bound GenericPresets) | – |
| `_gcfrontend_entrypoint_10` | MP,W,T | none on main (`bt_game` forwards `not_ported!`: a runtime gap) | services | `SessionWorld::leave_replay_entry` |
| `_gcfrontend_entrypoint_11` | MP,W,T | none on main (`bt_game` forwards `not_ported!`: a runtime gap) | services | `SessionWorld::restart_replay_entry` |
| `_gcfrontend_entrypoint_9` | MP,W,T | none on main (`bt_game` forwards `not_ported!`: a runtime gap) | services | `SessionWorld::unlock_frontend_entry` |
| `_glcutDll_entrypoint_20` | MP,MPp,W,Wp,T,Tp | `subsystems::cutscene::director::ending_cutscene_runs` | services (bound DirectorBounds) | `CutsceneWorld::ending_cutscene_runs` |
| `_plcamera_entrypoint_8` | MP,W | `subsystems::camera::player_camera::place_player_camera_behind` | services (bound PlayerCameraServices) | `CameraWorld::snap_player_camera` |
| `_subaddieDll_entrypoint_0` | W | `actors::framework::kit::util::leave_cube_grid` | services (bound ActorWorld + PhysicsWorld + SpatialWorld + TriggerWorld + EngineWorld) | – |
| `_subaddieDll_entrypoint_10` | MP | `GroundRect::between_props` | services (bound ActorWorld + SpatialWorld) | – |
| `_subaddieDll_entrypoint_12` | MP | `GroundRect::random_point(&self, rng: &mut Rng)` | direct, the `Rng` from the services (`EngineWorld::rng_mut`) | – |
| `_subaddieaudioloop_entrypoint_4` | Wp,T | `actors::framework::kit::audio::update_loop_sound` | services (bound ActorWorld + SoundWorld) | – |
| `_subaddieaudioloop_entrypoint_7` | MP | `actors::framework::kit::audio::update_source` | services (bound SoundWorld) | – |
| `_subaddieaudioquick_entrypoint_1` | MP | `actors::framework::kit::audio::new_one_shot` | services (bound ActorWorld + SoundWorld) | – |
| `_subaddieaudioquick_entrypoint_2` | MP,W,Wp,T,Tp | `actors::framework::kit::audio::play_one_shot` | services (bound ActorWorld + SoundWorld) | – |
| `_subaddieaudioquick_entrypoint_3` | MP,W,T | `actors::framework::kit::audio::play_one_shot_at` | services (bound AnimationWorld + SoundWorld) | – |
| `_subaddieaudioquick_entrypoint_4` | T | `actors::framework::kit::audio::play_one_shot_at_any` | services (bound AnimationWorld + SoundWorld) | – |
| `_subaddiecustomhits_entrypoint_0` | T | `actors::framework::kit::custom_hits::use_custom_hits` | direct | – |
| `_subaddiedialog_entrypoint_11` | MP,W,T | `actors::framework::kit::talk::start_dialog` | services (bound DialogWorld), as `WeldarDoorServices::start_dialog` | `TalkWorld::say` (another signature; see §0.1) |
| `_subaddiefade_entrypoint_0` | MP | `Actor::alpha` | direct | – |
| `_subaddiefade_entrypoint_1` | W | `Actor::set_alpha_and_stop_fade` | direct | – |
| `_subaddiefade_entrypoint_3` | W,Tp | `Actor::start_fade_out_and_delete` | direct | – |
| `_subaddiefind_entrypoint_0` | MPp | `actors::framework::kit::find::nearest_to_point` | direct | – |
| `_subaddiefind_entrypoint_2` | W,T | `actors::framework::kit::find::first_of_id` | direct | – |
| `_subaddiemarker_entrypoint_0` | MP | `actors::framework::kit::marker::props_of_id` | services (bound ActorWorld + SpatialWorld) | – |
| `_subaddiemarker_entrypoint_1` | MP,W,T | `actors::framework::kit::marker::props_of_id_and_selector` | services (bound ActorWorld + SpatialWorld) | – |
| `_subaddieskeleton_entrypoint_0` | T | `actors::framework::kit::skeleton::bone_position` | services (bound ResourceWorld) | – |
| `_subaddieskeleton_entrypoint_2` | W,T | `actors::framework::kit::skeleton::drawn_point` | services (bound ActorWorld + EngineWorld) | – |
| `_subaddieskeleton_entrypoint_3` | MP | `actors::framework::kit::skeleton::drawn_point_or_position` | services (bound ActorWorld + EngineWorld) | – |
| `_sucoaster_entrypoint_4` | T | 5b-1 U1's `ai::walker::lift_sight_limit::<W, Walker>` (PC_5b-1 §8) | 5b-1's library through `TargitzanWorld: TargitzanServices + WalkerWorld` | – |
| `_sudeflect_entrypoint_0` | T | `subsystems::physics::deflect::keep_out_of_sphere` | services (bound DeflectWorld) | – |
| `_sudeflect_entrypoint_1` | MPp,T | `subsystems::physics::deflect::keep_out_of_cylinder` | services (bound DeflectWorld) | `PhysicsWorld::keep_out_of_cylinder` |
| `_suexpression_entrypoint_10` | MP | `actors::framework::expression::update_expression` | services (bound ActorWorld + ExpressionWorld + ModelWorld + EngineWorld + DialogWorld + PlayerWorld) | – |
| `_suexpression_entrypoint_19` | MP | `actors::framework::expression::apply_look_at` | services (bound ActorWorld + ExpressionWorld + ModelRenderWorld) | – |
| `_suexpression_entrypoint_7` | MP | `Actor::acquire_expression` | direct | – |
| `_suexpression_entrypoint_8` | MP | `Actor::release_expression` | direct | – |
| `func_8001210C` | W,Wp,Tp | `FrameCounter::masked` | services | `EngineWorld::frame_counter` |
| `func_80015E80` | Wp | `InputState::face_and_c_hold_frames` | services | – |
| `func_80018820` | MPp,T | `Rumble::request_constant` | services | `RumbleChannels::request_constant` |
| `func_8008AEDC` | MP | `AnimationController::animation` | services | – |
| `func_8008B1C8` | MP | `AnimationController::set_transition_duration` | services | – |
| `func_8008B304` | MP | `AnimationController::evaluate` | services | – |
| `func_8008C200` | MP | `AnimationInstance::build_bone_matrices_with_overrides` | services (bound where E: PosedModelDrawing) | – |
| `func_8008C27C` | MP | `AnimationInstance::current_pose` | services | `ModelRenderWorld::set_bone_matrix_variant` |
| `func_8008FE68` | T | `actors::player::api::main_player::player_position` | services (bound PlayersState) | `PlayerWorld::player_position` |
| `func_8008FF18` | MPp | `actors::player::api::main_player::main_player_control_lock` (`-> ControlLock`) | services (bound PlayersState) | `PlayerWorld::main_player_control_lock` |
| `func_800A51C0` | MP | `subsystems::camera::facades::reset_main_camera` | services (bound CameraWorld + PlayerWorld + PartyWorld) | `CameraWorld::reset_main_camera` |
| `func_800AE080` | T | none on main (the bone list of a model) | services method `bone_list(id) -> BoneListRef` as `ChunkIceEnv` names it (5b-3's G5, D-W5-64) | – |
| `func_800AE0B8` | MP | `BoneMatrixList::count_or` | services | – |
| `func_800AE0E8` | T | `BoneMatrixList::count_or` | services | `ModelRenderWorld::bone_matrix_count` |
| `func_800AE630` | MP | `BoneMatrixList::bone_position` | services | `ModelRenderWorld::bone_position` |
| `func_800B0D80` | MP | `subsystems::collision::hit_volumes::hit_sphere_place` | services | – |
| `func_800B1F8C` | T | `subsystems::collision::hit_volumes::sphere_hits_model` | services (bound ActorWorld + CollisionState + EngineWorld + ModelWorld +) | `CollisionWorld::sphere_hits_model` |
| `func_800B27E0` | MP | `Model::section_offset` | services | `ModelWorld::model_section` |
| `func_800B2824` | MP,T | `Model::section_offset` (the hit-volume section) | services | `ModelWorld::model_has_hit_volumes` |
| `func_800B53A4` | MPp,W,Wp | `EmitterManager::add` | services | `ParticleWorld::add_emitter` |
| `func_800BA198` | MP | `Emitter::live_particle_count` | services | – |
| `func_800BA22C` | MP,MPp,W,Wp | `Emitter::spawn` | services | `ParticleWorld::spawn_particles` |
| `func_800BA28C` | MP | `Emitter::is_finished` | services | – |
| `func_800BA2C4` | MP | `Emitter::free` | services | – |
| `func_800BA3FC` | Wp | `EmitterSettings::set_asset` | services | `ParticleWorld::set_emitter_asset` |
| `func_800BA568` | W,Wp | `EmitterSettings::set_max_y` | services | – |
| `func_800BA670` | MP,MPp | `EmitterSettings::set_asset_type_from` | services | – |
| `func_800BA714` | MP | `EmitterSettings::set_sphere_radius_range` | services | – |
| `func_800BA7C4` | W,Wp | `EmitterSettings::set_start_size_range` | services | – |
| `func_800BA7FC` | W,Wp | `EmitterSettings::set_end_size_range` | services | – |
| `func_800BA994` | W | `EmitterSettings::set_velocity_cone` | services | – |
| `func_800BABB8` | MP,MPp,W,Wp | `particles::script::run_script` | services | `ParticleWorld::run_particle_script` |
| `func_800BBCB8` | MPp,Wp,T,Tp | `particles::script::create_from_script` | services | `ParticleWorld::create_from_script` |
| `func_800BBD18` | MP | `particles::script::run_script_then_update` | services | – |
| `func_800BC358` | MP | `particles::draw::draw_emitter` | services | – |
| `func_800C3868` | MP | `SoundSources::set_pitch_curve` | services | – |
| `func_800C4350` | MP | `SoundSources::run_script` | services (bound <E: Environment, R: RomSource) | `SoundWorld::run_sound_script` |
| `func_800C4AF0` | MP,MPp | `SoundSources::play_script` | services (bound <E: Environment, R: RomSource) | `SoundWorld::play_sound_script` |
| `func_800C4B64` | MP,T | `SoundSources::set_default_pitch` | services | `SoundWorld::set_default_pitch` |
| `func_800C4B70` | T | `SoundSources::set_default_volume` | services | `SoundWorld::set_default_volume` |
| `func_800C8A98` | MPp,W,Wp | `LightList::allocate` | services | – |
| `func_800C8CB8` | MPp,W,Wp | `LightList::set_position` | services | – |
| `func_800C8D4C` | MPp | `LightList::set_radii` | services | – |
| `func_800C8E54` | W,Wp | `LightList::set_radii_pair` | services | – |
| `func_800C8E84` | MPp,W,Wp | `LightList::set_color` | services | – |
| `func_800C8FE0` | MPp | `LightList::set_lit` | services | – |
| `func_800CE88C` | T | `subsystems::timers::enable_timer` | services (bound TimerState) | – |
| `func_800CE8D8` | T | `subsystems::timers::start_timer` | services (bound TimerState) | – |
| `func_800CEAD0` | T | `subsystems::timers::timer_expired` | services (bound TimerState) | – |
| `func_800D0B68` | T | `collectibles::registry::collected_state` | services (bound CollectibleServices) | `CollectiblesWorld::collected_state` |
| `func_800D10D4` | MP,W | `collectibles::registry::spawn_collectible_now` | services (bound CollectibleServices) | `CollectiblesWorld::spawn_collectible_now` |
| `func_800D1254` | T | `collectibles::registry::move_collectible` | services (bound CollectibleServices) | `CollectiblesWorld::move_collectible` |
| `func_800D2498` | MP,W,T | `subsystems::ui::show_counter` | services (bound UiState + UiWorld) | `UiWorld::show_counter` |
| `func_800D2770` | W | `Counters::set_now` | services | `UiWorld::reset_counters` |
| `func_800D395C` | MP,MPp,W,T | none on main (`bt_game` forwards `not_ported!`: a runtime gap) | services | `SessionWorld::in_replay_mode` |
| `func_800D674C` | MP | `cache::aged::kind_of_table_type` | services | `ModelWorld::cached_asset` |
| `func_800D8FF8` | MP,MPp,W,Wp,T,Tp | `FrameTime::delta` | services | `EngineWorld::frame_time` |
| `func_800D9078` | MP,W,Wp,T,Tp | `FrameTime::step_timer` | services | `EngineWorld::frame_time` |
| `func_800D90A4` | W,T | `FrameTime::step_timer_or_expire` | services | `EngineWorld::frame_time` |
| `func_800DA298` | MP,MPp,W,Wp,T,Tp | `GameFlags::get` | services | `ProgressWorld::progress_flag` |
| `func_800DA524` | MP | `GameFlags::clear` | services | `ProgressWorld::clear_progress_flag` |
| `func_800DA544` | MP,W,T | `GameFlags::set` | services | `ProgressWorld::set_progress_flag` |
| `func_800DBEFC` | MP | `ModelPoints::get` | services | `HitWorld::model_point` |
| `func_800DC128` | W,Wp | `Rng::next_int_in` | services | `EngineWorld::rng_mut` |
| `func_800DC178` | MP,MPp,W,T | `Rng::next_float_in` | services | `EngineWorld::rng_mut` |
| `func_800DC298` | MPp,W | `Rng::chance` | services | `EngineWorld::rng_mut` |
| `func_800DE448` | MP,MPp | `ModelDraw::draw` | services | `ModelRenderWorld::draw_model` |
| `func_800DF410` | MP | `DrawSettings::set_env_alpha` | services | `ModelRenderWorld::set_env_alpha` |
| `func_800DF41C` | MPp | `DrawSettings::set_bone_matrix_variant` | services | `ModelRenderWorld::set_bone_matrix_variant` |
| `func_800DF47C` | MPp | `DrawSettings::set_pre_draw_hook` | services | `ModelRenderWorld::set_pre_draw_hook` |
| `func_800DF660` | MP,W | `DrawSettings::set_render_callbacks` | services | – |
| `func_800DF720` | MP,W | `DrawSettings::set_packed_vertices` | services | `ModelRenderWorld::set_packed_vertices_of` |
| `func_800DF72C` | MP | `DrawSettings::set_bone_matrices` | services | `ModelRenderWorld::set_bone_matrices` |
| `func_800DF738` | MP | `DrawSettings::set_point_buffer` | services | `ModelRenderWorld::set_point_buffer` |
| `func_800DF744` | MP,MPp,W,T,Tp | `DrawSettings::set_part_selector` | services | `ModelRenderWorld::set_part_selector` |
| `func_800DF818` | MP | `DrawSettings::set_vertex_block` | services | `ModelRenderWorld::set_vertex_block` |
| `func_800DF830` | MP | `DrawSettings::set_render_mode` | services | `ModelRenderWorld::set_render_mode` |
| `func_800DFBE0` | MP | `BonePose::scale` | services | – |
| `func_800DFF2C` | MPp | `BonePose::set_rotation` | services | – |
| `func_800E0AFC` | T | `BoneOverrideList::add` | services | `ModelRenderWorld::add_bone_override` |
| `func_800E0B8C` | T | `BoneOverrideList::add` | services | `ModelRenderWorld::add_bone_override` |
| `func_800E0C20` | T | `BoneOverrideList::add` | services | `ModelRenderWorld::add_bone_override` |
| `func_800E15CC` | T | `subsystems::camera::shakes::start_shake` | services (bound CameraState + EngineWorld) | `CameraWorld::start_shake` |
| `func_800E1610` | MPp | `subsystems::camera::shakes::start_shake_at` | services (bound CameraState + EngineWorld) | `CameraWorld::start_shake` |
| `func_800E3980` | Wp | `View::position` | services | `ViewWorld::camera_position` |
| `func_800EA600` | Tp | `subsystems::collision::set_marker_hit_hook` | services (bound CollisionState) | – |
| `func_800EA614` | Tp | `subsystems::collision::clear_marker_hit_hook` | services (bound CollisionState) | – |
| `func_800EC398` | T,Tp | `actors::framework::markers::prop_position_f32` | direct | – |
| `func_800EC75C` | Wp | `actors::framework::markers::bounds` | services (bound ActorWorld + ModelWorld) | `FrameworkWorld::marker_bounds` |
| `func_800F497C` | MP,W,T | `Drone::reset_walk` | services | – |
| `func_800F49A8` | MP,T | `Drone::set_pass_through` | services | `PlayerWorld::set_drone_byte_04` |
| `func_800F49D4` | MP,W,T | `Drone::set_on_arrival` | services | `PlayerWorld::set_drone_on_arrival` |
| `func_800F4A58` | MP,T | `actors::player::state_machine::drone::walk_to` | services (bound DroneBounds + PlayerPositionWorld) | – |
| `func_800F4AC0` | W | `actors::player::state_machine::drone::walk_to` | services (bound DroneBounds + PlayerPositionWorld) | – |
| `func_800F54E4` | MP,MPp,W,T | `Players::main` | services | `PartyWorld::main_player` |
| `func_800F54F0` | Wp | `Buttons::controller` | services | `PlayerInputWorld::controller_of` |
| `func_800F5A00` | W,Wp | `Player::position` | services | `PlayerWorld::player_position_of` |
| `func_800F5BF0` | Wp | `actors::player::api::queries::add_aim_offset` | services (bound PlayersState) | `PlayerWorld::add_aim_offset` |
| `func_800F608C` | MP,W,T | `actors::player::state_machine::requests::force_state` | services (bound SendBounds) | `StateMachineWorld::force_state` |
| `func_800F6438` | W,Wp,T | `actors::player::api::queries::is_present` | services (bound PlayersState) | `PlayerWorld::is_present` |
| `func_800F64A4` | MP,MPp,Wp | `actors::player::api::queries::has_transformation_in` | services (bound PlayersState) | `PlayerWorld::has_transformation_in` |
| `func_800F6D24` | Wp | `Player::is_locked` | services | `PlayerWorld::is_locked` |
| `func_800F7B9C` | Wp | `actors::player::state_machine::send_interrupt` | services (bound PlayersState + StateTableWorld) | `StateMachineWorld::send_interrupt` |
| `func_800F7BC8` | Wp | `actors::player::state_machine::requests::send_interrupt_from` | services (bound SendBounds) | `StateMachineWorld::send_interrupt_from` |
| `func_800F8294` | MP,W,T | `actors::player::lifecycle::place` | services (bound PlayersState + LifecycleWorld + CameraWorld) | `PlayerWorld::place` |
| `func_800F82D4` | MP,W,T | `Player::set_control_lock` | services | `PlayerWorld::set_control_lock` |
| `func_800F8300` | MP | `Player::set_control_lock_at` | services | `PlayerWorld::set_control_lock_at` |
| `func_800F8B88` | Wp | `Party::mode` | services | `PartyWorld::party_mode` |
| `func_800FC660` | T | `Music::start_track_at` | services | `MusicWorld::start_track` |
| `func_800FDC28` | MP,W,T | `Music::set_theme_phase` | services | – |
| `func_800FFA88` | W,Wp,T,Tp | `Framework::mark_marker_for_deletion` | direct | – |
| `func_800FFAB0` | MP,MPp,Wp,T | `Framework::mark_for_deletion` | direct | – |
| `func_80100094` | MP,MPp,W,T | `Actor::local_data` | direct | – |
| `func_80100120` | T | `actors::framework::manager::run_first_update` | services (bound ResourceWorld) | – |
| `func_80100AC4` | MP,W | `VertexInstances::packed_buffer` | services | `ModelRenderWorld::set_packed_vertices_of` |
| `func_80101010` | MP | `MessageReplies::set_vector` | direct | – |
| `func_80101038` | MPp | `MessageReplies::vector` | direct | – |
| `func_80101074` | MP,W | `MessageReplies::set_pointer` | direct | – |
| `func_80101080` | T,Tp | the reply pointer register; with `func_80106790` the exploder of the message in flight | services | `BreakServices::exploder_of_message` (`bt_game_content`) |
| `func_8010108C` | Tp | `actors::framework::messages::send_message` | direct | – |
| `func_8010114C` | MPp,W,Wp | `actors::framework::messages::send_to_marker` | direct | – |
| `func_80101180` | MP,W,T | `actors::framework::messages::send_to_actor_id` | direct | – |
| `func_801015D0` | MPp,W | `actors::framework::model_draw::standard_pre_draw` | services (bound DrawWorld) | – |
| `func_801017D0` | MP | `actors::framework::model_draw::pre_draw_by_message` | services (bound ResourceWorld) | – |
| `func_80101808` | MP | `actors::framework::model_draw::draw_with_hook` | services (bound DrawWorld) | – |
| `func_80101870` | MPp,W,Wp,T,Tp | `actors::framework::model_draw::set_standard_draw` | descriptor slot (std draw); a call is a services method (bound DrawWorld + ManagerWorld) | – |
| `func_801018A4` | W | `actors::framework::model_draw::draw_with_message_setup` | services (bound DrawWorld + ManagerWorld) | – |
| `func_80101934` | MP | `actors::framework::model_draw::run_draw_mode` | services (bound ActorWorld + EngineWorld + ModelRenderWorld) | – |
| `func_80101CDC` | MP | `actors::framework::animation::playback::set_duration` | services (bound AnimationWorld) | – |
| `func_80101DDC` | MP,W,T | `actors::framework::animation::playback::is_stopped` | services (bound AnimationWorld) | – |
| `func_80101E14` | MP,W,T | `actors::framework::animation::playback::has_passed` | services (bound AnimationWorld) | – |
| `func_80101F24` | MP,W | `actors::framework::animation::playback::timer` | services (bound AnimationWorld) | – |
| `func_80101FDC` | MPp,W,Wp,Tp | `actors::framework::animation::playback::start_animation` | services (bound AnimationWorld + EngineWorld) | – |
| `func_801020DC` | MP | `actors::framework::animation::playback::set_smooth_transition` | services (bound AnimationWorld) | – |
| `func_801022E4` | W | `actors::framework::animation::playback::animation_id` | services (bound AnimationWorld) | – |
| `func_80102320` | W,T | `actors::framework::animation::playback::timer_within` | services (bound AnimationWorld) | – |
| `func_80102424` | MP,W,T | `actors::framework::animation::playback::play_animation` | services (bound AnimationWorld + EngineWorld) | – |
| `func_8010262C` | T | `actors::framework::animation::posing::bone_overrides_of` | services (bound ActorWorld + ModelRenderWorld) | – |
| `func_80102780` | MPp | `Actor::rotation_angles` | direct | – |
| `func_80102B2C` | MPp | `Actor::turn_yaw_by` | direct | – |
| `func_80102B6C` | MPp | `Actor::turn_pitch_by` | direct | – |
| `func_80102BF8` | MP | `actors::framework::rotation::turn_yaw` | services (bound ActorWorld + EngineWorld) | – |
| `func_80102CA4` | MPp | `Actor::pitch_reached` | direct | – |
| `func_80102CCC` | MPp | `Actor::yaw_reached` | direct | – |
| `func_80102CF4` | MP,W | `Actor::facing_target` | direct | – |
| `func_80102D78` | MP,MPp,W | `actors::framework::rotation::yaw_towards` | direct | – |
| `func_80102EC0` | Tp | `actors::framework::body::do_nothing` | descriptor slot (the top piece's update) | – |
| `func_80102FDC` | MP,MPp,W,Wp,T | `Actor::set_scale` | direct | – |
| `func_80103110` | Tp | `Actor::set_active` | direct | – |
| `func_8010347C` | MPp | `actors::framework::metrics::prepare_model_override` | services (bound ActorWorld + ModelWorld + ModelRenderWorld) | – |
| `func_801039E4` | MP | `actors::framework::model::model_of` | services (bound ResourceWorld) | `FrameworkWorld::model_of` |
| `func_80103AA0` | T | `actors::framework::model::cached_model_of` | services (bound ActorWorld + ModelWorld) | `FrameworkWorld::cached_model_of` |
| `func_80103CDC` | MP | `actors::framework::vertices::vertices_for` | services (bound ActorWorld + ModelWorld + ModelRenderWorld) | `FrameworkWorld::vertices_for` |
| `func_80103D48` | MP | `actors::framework::model::set_model_hold` | services (bound ActorWorld + ModelWorld) | – |
| `func_80103D70` | MP | `actors::framework::model::set_model_hold` | services (bound ActorWorld + ModelWorld) | – |
| `func_80103DFC` | W | `actors::framework::metrics::model_centre` | services (bound ActorWorld + ModelWorld) | `FrameworkWorld::model_centre` |
| `func_80103EAC` | Wp | `actors::framework::metrics::scaled_model_radius` | services (bound ActorWorld + ModelWorld) | – |
| `func_801040A8` | MP | `actors::framework::metrics::bone_matrices_of` | direct | – |
| `func_801040D0` | MPp | `BonePose::identity` | services | – |
| `func_80104130` | MP | the framework's `shared_points: ModelPointsHandle` (`actors::framework::state`) | direct | – |
| `func_80104248` | MP | `AnimationPool::of_actor` | services (bound AnimationWorld) | – |
| `func_80105834` | MP,MPp,W,Wp,T,Tp | `subsystems::paths::follower::follow_path` | descriptor slot (alternative update) | – |
| `func_80106790` | MP,MPp,W,T,Tp | `Actors::of_marker` | direct | – |
| `func_80107C2C` | MP,MPp,W,Wp,T,Tp | `actors::framework::spawn::construct_actor` | descriptor slot (std spawn) | – |
| `func_80108474` | MP,T | `actors::framework::spawn::spawn_at_point` | direct | – |
| `func_801084B0` | W,T | `actors::framework::spawn::spawn_at_actor` | direct | – |
| `func_80108528` | MP,W,T | `actors::framework::spawn::spawn_at_point` | direct | – |
| `func_80108B04` | MP,W,T | `actors::framework::spawn::defer_message` | services (bound DeferredWorld) | – |
| `func_80108ED0` | MP,MPp,W,Wp,T,Tp | `subsystems::combat::damageable_handlers` | descriptor slot: `handlers: Some(HandlersRef::DAMAGEABLE)` | – |
| `func_80109F08` | W,T | `LifecycleFlags::ignore_hit_sources` | direct | – |
| `func_80109FB8` | Tp | `actors::framework::handlers::set_target_of` | direct | – |
| `func_80109FE8` | MP,W | `actors::framework::handlers::set_handlers_enabled` | direct | – |
| `func_8010A3E8` | Wp | `Actor::set_collision_scale` | direct | – |
| `func_8010A570` | MP,W,Wp,T,Tp | `actors::framework::markers::set_collidable` | direct | – |
| `func_8010A590` | MP,W,T,Tp | `actors::framework::markers::set_collidable` | direct | – |
| `func_8010A5B0` | W | `actors::framework::markers::set_collidable` | direct | – |
| `func_8010A73C` | Tp | `actors::framework::draw::draw_nothing_with_model` | descriptor slot (the top piece's draw) | – |
| `func_8010A800` | MPp,W | `actors::framework::markers::set_draw_layer` | direct | – |
| `func_8010A85C` | MP,W | `BehaviourFlags::set_draw_mode` | direct | – |
| `func_8010B990` | MPp,W,Wp,Tp | `subsystems::physics::steps::move_actor` | services (bound StepsEnv) | `PhysicsWorld::move_actor` |
| `func_8010C3A8` | MP | `subsystems::physics::steps::move_actor_scaled` | services (bound StepsEnv) | `PhysicsWorld::move_actor_scaled` |
| `func_8010CD28` | MP,T | `actors::framework::player_sense::yaw_to_player` | direct | – |
| `func_8010D09C` | MPp | `actors::framework::player_sense::predicted_position` | services (bound PlayerWorld + EngineWorld) | – |
| `func_8010D248` | T | `PlayerSense::noticeable` | direct | – |
| `func_8010D290` | W | `actors::framework::player_sense::first_player_outside_transformations` | services (bound PlayerWorld + PartyWorld) | – |
| `func_8010D5DC` | T | `actors::framework::player_sense::forward_player_notice` | direct | – |
| `func_8010D640` | W | `actors::framework::player_sense::player_or_camera_position_in_play` | services (bound ActorWorld + PlayerWorld + CutsceneWorld + ViewWorld) | – |
| `func_8010D930` | Tp | `ChannelPool::play` | services (bound <E: Environment, R: RomSource) | `HitWorld::play_in_channel` |

Called directly in `bt_core::math` (no services method): `func_800136E4` `trig::normalize_degrees`; `func_800138D0` `trig::cos_degrees`; `func_80013970` `trig::sin_degrees`; `func_800D93A0` `quaternion::from_euler_degrees_yxz`; `func_800EE780` `vec3::add`; `func_800EE7F8` `vec3::copy`; `func_800EEAD4` `vec3::distance`; `func_800EEB40` `vec3::distance_squared`; `func_800EEB9C` `vec3::set_xz_direction`; `func_800EEBF0` `vec3::set_direction_from_angles`; `func_800EEC30` `vec3::set_direction`; `func_800EEF94` `vec3::length`; `func_800EF04C` `vec3::add_assign`; `func_800EF1B8` `vec3::add_assign_xz_direction`; `func_800EF214` `vec3::add_assign_direction`; `func_800EF334` `vec3::scale_assign`; `func_800EF368` `vec3::set_length`; `func_800EF5A0` `vec3::rotate_xyz`; `func_800EF6A8` `vec3::rotate_zxy`; `func_800EFA4C` `vec3::set`; `func_800EFB24` `vec3::subtract`; `func_800EFD24` `vec3::clear`; `func_800EFD4C` `vec3::clear_short`; `func_800EFE50` `geometry::lerp`; `func_800F0064` `geometry::is_point_in_circle_xz`; `func_800F10B4` `scalar::remap_clamped`; `func_800F12D4` `scalar::remap_cosine_eased`; `func_800F13C4` `scalar::fmod`; `func_800F15F8` `scalar::approach`; `func_800F18FC` `angle::pitch_and_yaw_between_points`; `func_800F1A88` `angle::pitch_and_yaw_of_vector`; `func_800F1DF4` `angle::yaw_between_points`; `func_800F1F38` `angle::turn_towards`; `func_800F1FF0` `angle::turn_towards_damped`; `func_800F20BC` `angle::is_angle_within`; `func_800F2F60` `color::scale_int_rgb`; `func_800F3214` `color::lerp_int_rgb`; `func_800F3780` `curve_lookup::evaluate`; `mlAbsF` `scalar::abs_f32`.


## 1. Summary

Mr. Patch (0x13C) waits in the big top until Banjo-Kazooie walk in
(after Conga's `WALK_IN`, or at once in the replay, or placed on a
retry); the lights come on, he talks, the fight starts. He wanders
between home points, throws balloon bombs (the number by phase), calls
helpers once, and loses air: every burst patch shrinks him (scale
1.4 × 0.85 per burst) and opens an air stream with its loop sound;
twelve bursts deflate him, the jiggy appears. In the ending parade he
only plays a state. The shape: one kind with `MrPatch` (block 0), the
expression (block 1), `Motion` local; the update runs the air, the
expression, the intro phases, the HUD, then the state's step; the
message hook splits by message into helpers.

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. `S` = the actor's state, `B` the
block. Trap points are float-to-int conversions (§6.1 `truncate_to_i32`).

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chinflatableboss_entrypoint_0` | – | – | – | the descriptor (§6.1) |
| C2 | `func_8080000C`; first update | B, local word 4, `visible`, draw mode | clears flags 1, 2, 4, 3, 5; `BEATEN` and no parade → `DEFLATED`, the title card (`show_map_intro_text(true)`), delete, return; scale 1.4; toggle, throws; radius 0.35; marker solid off; three model points := position; 12 × C36 intact; two territories (`_subaddieDll_10`, G2); C12; draw mode 2; the expression (`_suexpression_7`); the two prop lists (`kit::marker::props_of_id_and_selector`, ≤ 20 records in the block, the callee's limit 40: the port keeps at most 20 and reports a list past them, D-W5-79); the arena points (`kit::marker::props_of_id` 0x3DA, the callee's limit 40 records, not the caller's 20; three records, matched by selector 0x32..0x34; a record past the third panics "mr patch: arena prop past the three records"; P1-11, Q-5b8-8); phase `RETRY` / `WAITING`, `NONE` without Banjo-Kazooie in the party; parade → draw mode 1, S 18 / 19 by the credits' shot, return; retry → `start_retry`; replay → `start_replay`; else `visible` off, the title card | – | each branch; the props' count 0..3 (O5, Q-5b8-8) |
| C3 | `func_80800408`; on remove | – | the expression's release; the 12 patch emitters and the jet freed | – | emitters none / some |
| C4 | `func_808004A0`; update | – | C24; the expression's update; C32; C34; `update_state` (S 2, 4, 6..13, 15, 18; §6.2); C31 | – | each S and one other |
| C5 | `func_80800A98`; message hook | many | §6.3 | – | each message of §6.3; default 0 |
| C6 | `func_80800F84`; many | B, collidable, `visible` | `play_animation`; S 11 throws from the table by C19; 13 `shrink_from` := scale; 14 shot (0x2B, 0x30), say `DEFEATED`, not collidable; 16 `visible` off; animation speed 0.8 for the talk states | – | each S of the switch and one other |
| C7 | `func_808010BC`; C5 (`STRUCK`) | flag 5, behaviour 30 | flag `HIT_HINT_SHOWN` unset and the struck section (`Marker::contact_kind`, §0.2) 3..14 intact → say `HIT_HINT`, set the flag, `talk_latched` on | – | section 2, 3, 14, 15; intact / burst |
| C8 | `func_80801164`; C5 (`SHOT`) | B | section 3..14 not burst: C29 (point), sound, C9, C14 anchor, C23 stream into the patch's emitter, C36 burst, C6 12, `hit_once`; C20 left 11 → flag 5, say `HALF_BURST`, shot (0x2D, 0x20), bit 30; left 0 → flag 0, shot (0x29, 0x30) | – | sections as C7; left 12, 11, 1, 0 |
| C9 | `func_808012EC`; C8 | – | two particle scripts at the point with the radius × 0.4 and × 0.6 | – | **trap points** (two s16 conversions) |
| C10 | `func_80801418`; C5 (`PRE_DRAW`) | `kind_latch`, `frame_flag` | asset hold, expression pre-draw (`_19`), C31's radius unless latched, render settings, part selectors 3..17 from `parts`; `frame_flag` set, latch cleared | – | latch both ways |
| C11 | `func_80801554`; draw | model points | draw with the pre-draw message; `frame_flag` → the three model points; S < 16 → shadows (bones 12, 26, the body; `light_mode`, §0.2); the emitters drawn | **Draws** the model, shadows, emitters | S 15, 16; flag both ways |
| C12 | `func_8080183C`; C2, C4 | `territory_toggle`, `next_home`, local destination | toggle; a random point of the territory (`_subaddieDll_12`) as `next_home` x, z, y kept; the destination a random offset 0..1000 | – | toggle both ways |
| C13 | `func_80801904`; C8 | – | `anchor_high` for patches 3..5, else `anchor_low` | – | patch 2, 3, 5, 6; [D] the C's `int` |
| C14 | `func_80801958`; C5 | B, behaviour 30 | by text: `ARRIVAL` nothing; `INTRO` the intro text, then as `RETRY`: S 4, shot (3, 0x20); `FIGHT` → C33; `HALF_BURST`, `HIT_HINT` bit 30 off; `DEFEATED` smooth off, scale × 4, S 15, radius, shot (11, 0x38); `REPLAY_DIED` restart / leave replay; animation speed 0.8 | – | each text and one other |
| C15 | `func_80801AD8`; C5 (`DIALOG_STEP`) | – | `HALF_BURST` → defer 0 | – | [D] no result |
| C16 | `func_80801B04`; C4 (S 6, 8) | local, yaw, `walk_speed`, `go_home_next`, timer | yaw to the destination, speed approaches 200/s, turn, `move_actor_scaled` (`func_8010C3A8`, the step of mode 5 of his move table; the curve); within 400: `go_home_next` → S 7, destination := `next_home`, cleared, timer 4..6; not `hit_once` → S 9, timer 6..8; else S 10 | – | distance 399/401; each branch |
| C17 | `func_80801C7C`; C19, C26 | – | (12 − C18) / 2 | – | [D] the C reads the caller's register; left 0..12 |
| C18 | `func_80801CB4`; many | – | patches not burst | – | 0..12 |
| C19 | `func_80801D38`; C5 (`AFTER_LOOP` 1) | balloon | `spawn_at` 0x13D at `head` with the scale (none → panic "mr patch: balloon spawn failed", P1-11's guard, `inflatableboss.c`:967); partner; its ids 8..0 := C18; its timer from the flight table by C17 | – | phases 0..6 |
| C20 | `func_80801DE0`; C5 (`AFTER_LOOP` 0) | – | helpers 0x13E (appear effect 0x22) and props 0x36E at each `helper_points` record with its yaw; flag `HELPERS_SEEN` first time → shot (8, 0x30), else release and C21 | – | **trap point** (the record's float yaw to int); records 0..20 |
| C21 | `func_80801EA0`; C5, C20 | – | 0x234 at each `prop_points` record (`appear_effect_now` 0x20, 2) | – | **trap point** as C20 |
| C22 | `func_80801F4C`; C5 (`AFTER_LOOP` 3) | – | the jiggy (5a-5 `spawn_collectible_now`) at the position 5000 up; shot tracking it (node 0x14, flags 0x438), target his marker | – | jiggy spawned or not |
| C23 | `func_80801FC0`, `func_8080200C`; C8, C4 | – | a particle stream between two points, scale × 0.75, the script | – | [D] no return: the callers store the emitter (§7) |
| C24 | `func_80802058`; C4 | emitters, loop sounds | per patch: burst → the stream follows the anchor, the loop sound on while ≥ 8 burst; the jet while the animation time < 0.43; the 3D argument from territory bit 0 | – | 7, 8 burst; time 0.42 / 0.44 |
| C25 | `func_80802264`; C4 | – | per listed time passed: a positional one-shot with pitch remapped over the index | – | count 0..5 |
| C26 | `func_808023B0`; C27, C29 | – | 1.4 × 0.85 per burst patch | – | 0..12 |
| C27 | `func_80802450`; C4 (S 13) | scale | lerp `shrink_from` → C26 by the animation time | – | time 0, 1 |
| C28 | `func_808024BC`; many | `walk_speed`, local speed, S | walk speed from the table by C17; speed 0; S 6 / 8 by `go_home_next`; animation speed first / current × 5 | – | phases |
| C29 | `func_80802590`; C5, C8 | – | the section's hit volume (`collision::hit_volumes::hit_sphere_place`, `func_800B0D80`): point and the distance as int; none → position, 0 | – | **trap point** (distance to int); found / not |
| C30 | `func_8080267C`; C4 | local word 4, `kind_latch` | when `visible`: radius := bone 3's x × scale; latch set | – | visible both ways |
| C31 | `func_8080272C`; C4 | B | phases: `ARRIVED` with `shot_ended` and `noticed` → first time flag 2, S 2, draw mode 1, shot (1, 0x20), `started`, theme 1; in S 4 → clear, unlock, walk to `arena_points[2]` (400), `LIGHTS`; `RETRY` in S 4 → `noticed`, unlock, walk, `LIGHTS` | – | each phase; flags both ways |
| C32 | `func_80802910`; C4, C14 | B, flags, collidable | theme 4, C38 release, reset main camera, C28, flags `FIGHT_RUNNING`, `RETRY`, unlock replay 0x25, unlock the player, `FIGHT`, collidable, marker solid | – | – (decomp comment wrong, Q-5b8-5) |
| C33 | `func_808029AC`; C4 | – | `FIGHT_RUNNING` and not `DEFLATED` → HUD item 0xEC := C18 | – | [D] no result; flags |
| C34 | `func_80802A00`; many | – | T-G1 start with his marker as track | – | – |
| C35 | `func_80802A2C`; C34 | `shot_held` | T-G1 start (§0.1) | – | held both ways |
| C36 | `func_80802AD8`; C2, C8 | `patches`, `parts` | the state; patches ≥ 9 set two part bytes, others one | – | patch 0, 8, 9, 11 |
| C37 | `func_80802A9C`; many | `shot_held` | T-G1 release (`main_release_pod(false)`) | – | held both ways |

Exceptions: O5 at C2 (the arena props: three records; data-driven by
the map's props, not through a pointer; the ROM's one map 0xF9 holds
exactly three props 0x3DA with the selectors 0x32, 0x33, 0x34, so the
match always finds one; a read past three panics; P1-11, Q-5b8-8). O6: C29 answers the point
and the int as a pair (the C's out-parameter and result); C13 answers
the point (the C's out-parameter). No O7 exception.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| data block 0 (0x4A0) | game state | `MrPatch` (T-P4) |
| data block 1 | game state | the expression (4a g1, R-view) |
| local words 0..7 | game state | `Motion` (R-motion), word 4 (`velocity.x`) the private view `body_radius`: main's `move_actor_scaled` leaves it (P2-08, Q-5b8-9 (a); plan check 5b-8) |
| `target_yaw` +0x54, `timer` +0x58 | game state | 4a's / 5-0's fields |
| `B_80803020` (12 points) | game state | `MrPatchContent::target_points`, named by `ReplyRef::MrPatchTargets` (P1-22, Q-5b8-6) |
| the descriptor, speed / throw / flight tables, step curve, squeak lists, sounds, particle and stream scripts | initialised data | the descriptor; `MrPatchData` (T-P7) |

Offsets checked: territories +0x00..+0x0F, home +0x10, model points
+0x1C..+0x3F, speeds +0x40, +0x44, arena points +0x48..+0x6B, the two
lists (count, ≤ 20 records of 0x18) +0x6C..+0x24F and +0x250..+0x433,
emitters and sounds +0x434..+0x477, part bytes +0x478..+0x486, patches
+0x487..+0x492, bytes +0x493..+0x49D.

## 4. Types

Declarations: `workers/p5/g5b8/src/mr_patch/mod.rs` (compiled).

- **T-P1 `states`** (`AnimationIndex` constants; names p).
- **T-P2 `IntroPhase(u8)`** `NONE` .. `FIGHT` (O2, seven values).
- **T-P3 `PatchState(u8)`** `INTACT`, `BURST` (O2).
- **T-P4 `MrPatch`** (`KindState`, `ShotHolder`; fields and offsets in
  the file). The two prop lists are `Vec<FoundProp>` (`kit::marker`'s
  record; count and records, ≤ 20; O1 the count is the length).
  Emitters `Option<EmitterId>`, loop sounds `Option<SourceId>`. Fixed: fields and
  types; names (p).
- **T-P5 `body_radius`** (a private view over `Motion::velocity.x`,
  local word 4; main's `move_actor_scaled` leaves it; P2-08, Q-5b8-9).
- **T-P6 `MrPatchContent`**, **T-P7 `MrPatchData`**.
- Constants (p): `ids` (0x13C, 0x13D, 0x13E, 0x36E, 0x234, 0x34D,
  0x46E), `flags` (temporary 0..5, `BEATEN` re-exporting the global
  `MR_PATCH_BEATEN` 0x9C (P2-27), `RETRY` 0x17F, `HELPERS_SEEN` 0x6AC),
  `texts` (0x1082..0x1087, 0x10CC, 0xCEB); 0x0A imported as
  `conga::messages::WALK_IN` (5c-5's, P1-01); the jiggy 0x17, the HUD item 0xEC, the speaker
  0x3A, the replay entry 0x25.

## 5. Functions (ids F…)

`<W>` is `MrPatchWorld` (`MrPatchServices`, §0.1). Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chinflatableboss_entrypoint_0` | `mr_patch_info`, `mr_patch_entry` | ported | C1 |
| F2 | `func_8080000C` | `first_update` + `set_up_points`, `start_retry`, `start_replay` | split (94 lines) | C2 |
| F3 | `func_80800408` | `on_remove` | ported | C3 |
| F4 | `func_808004A0` | `update` + `update_state` | split (143) | C4 |
| F5 | `func_80800A98` | `on_message` + `on_shot_end`, `on_walk_in`, `answer_target_points` | split (142) | C5 |
| F6 | `func_80800F84` | `set_state(world, actor, AnimationIndex)` | ported | C6 |
| F7 | `func_808010BC` | `on_struck(world, actor, attacker)` | ported | C7 |
| F8 | `func_80801164` | `on_shot(world, actor, attacker)` | ported | C8 |
| F9 | `func_808012EC` | `burst_particles(world, actor, &Vec3, radius)` | ported | C9 |
| F10 | `func_80801418` | `pre_draw` | ported | C10 |
| F11 | `func_80801554` | `draw` | ported | C11 |
| F12 | `func_8080183C` | `pick_next_home` | ported | C12 |
| F13 | `func_80801904` | `patch_anchor(world, actor, patch) -> Vec3` | ported (O6) | C13 |
| F14 | `func_80801958` | `on_dialog_ended(world, actor, text)` | ported | C14 |
| F15 | `func_80801AD8` | `on_dialog_step(world, actor, text)` | ported | C15 |
| F16 | `func_80801B04` | `wander` | ported | C16 |
| F17 | `func_80801C7C` | `attack_phase -> usize` | ported | C17 |
| F18 | `func_80801CB4` | `patches_left -> usize` | ported | C18 |
| F19 | `func_80801D38` | `throw_balloon` | ported | C19 |
| F20 | `func_80801DE0` | `call_helpers` | ported | C20 |
| F21 | `func_80801EA0` | `spawn_arena_props` | ported | C21 |
| F22 | `func_80801F4C` | `spawn_jiggy` | ported | C22 |
| F23 | `func_80801FC0` | `emit_stream(…, script)` | merged with F24 (§6.7) | C23 |
| F24 | `func_8080200C` | `emit_stream(…, script)` | merged with F23 | C23 |
| F25 | `func_80802058` | `update_air` | ported | C24 |
| F26 | `func_80802264` | `squeak(world, actor, low, high, &[f32])` | ported | C25 |
| F27 | `func_808023B0` | `full_scale -> f32` | ported | C26 |
| F28 | `func_80802450` | `shrink` | ported | C27 |
| F29 | `func_808024BC` | `next_attack` | ported | C28 |
| F30 | `func_80802590` | `section_point -> (Vec3, i32)` | ported (O6) | C29 |
| F31 | `func_8080267C` | `update_body_radius` | ported | C30 |
| F32 | `func_8080272C` | `update_intro` | ported | C31 |
| F33 | `func_80802910` | `start_fight` | ported | C32 |
| F34 | `func_808029AC` | `update_hud` | ported | C33 |
| F35 | `func_80802A00` | `shot(world, actor, node, PodFlags)` | ported | C34 |
| F36 | `func_80802A2C` | `boss_shot::start` | merged (T-G1) | C35 |
| F37 | `func_80802A9C` | `boss_shot::release` | merged (T-G1) | C37 |
| F38 | `func_80802AD8` | `set_patch_state(world, actor, patch, PatchState)` | ported | C36 |

38 originals: 31 ported, 3 split, 4 merged (F23 with F24; F36, F37 into
T-G1 with the other bosses' copies).

## 6. The cut

### 6.1 The descriptor

| update | alt. | draw | remove | handlers | first update | spawn | message | blocks |
|---|---|---|---|---|---|---|---|---|
| F4 | `follow_path` (hook) | F11 | F3 | `Some(HandlersRef::DAMAGEABLE)` | F2 | std | F5 | block 0 `MrPatch`, block 1 the expression |

### 6.2 The update (F4) and the first update (F2)

`update`: C24, the expression's update (block 1), C31, C33, then
`update_state`: S 2 (two squeak lists; stopped → say `INTRO`, S 3,
speed 0.8), 4 (one squeak list; at 0.5 flag `LIGHTS_ON`; stopped →
retry: C32, else say `FIGHT`, S 5), 9 (face the player, turn; timer →
C12, C28, yaw to the destination), 10 (face, turn; facing within 8 →
S 11), 6 and 8 (behaviour bit 30 off → C16), 7 (timer → C28), 11
(face; at three times: a sound with remapped pitch at `head`; defer 1
with timer 1 and a throw used; the end with no throw left → C12, C28),
12 (at 0.25 a sound; stopped → S 13), 13 (C27; stopped → C18 = 0 → S 14,
else C28), 15 (the deflate sound by time; at a time the jet stream from
bone 7 to `anchor_low` into `jet`; a sound; stopped → theme 0, flag
`DEFLATED`; replay → S 16, C37, leave replay; else flag `BEATEN`,
defer 3, S 16), 18 (squeaks; stopped → S 19), `_ => {}`; last C30.

`first_update`: the checks and the set-up of C2 in order; the props'
reading in `set_up_points`; the retry start (player forced, placed at
`arena_points[1]`, locked at his position, walk, camera snap, flag 2,
shot (0x22, 0x20), say `RETRY`, S 3, draw mode 1) in `start_retry`;
the replay start (`visible`, `WALKING_IN`, the walk with the notice
callback to `arena_points[0]`, shot (0x2F, 0x20)) in `start_replay`.

### 6.3 The message hook (F5)

| Message | Helper | Reply |
|---|---|---|
| `SHOT_END` | `on_shot_end`: node 0x14 → S 17, shot (0x31, 0x10), `door::messages::OPEN` to the door 0x46E; 0x31 → not held, delete; 3 → retry ? nothing : shot (0xC, 0x20); 0xA → not held; 0xC, 0x19, 0x22 → `shot_ended`; 8 → defer 2, shot (0xA, 0x10) | 4 after a new shot, else 3 |
| `DIALOG_ENDED` | C14 | 1 |
| `DIALOG_STEP` | C15 | 1 |
| `AFTER_LOOP` | by the argument: 0 C20, 1 C19, 2 C21, 3 C22 | 1 for 0..2, the C's value for 3 |
| `PLAYER_NOTICE` | inline: `WALKING_IN` → `ARRIVED`, walk to `arena_points[1]` (300), shot (0x19), say `ARRIVAL`, `door::messages::CLOSE` to the door; else `noticed`, lock the player at his position | 1 |
| `STRUCK` | C7 | 1 |
| `SHOT` | C8 | 1 |
| `TARGET_STAND_POINT` | inline: `head` into the vector register | 1 |
| `conga::messages::WALK_IN` (5c-5's, P1-01) | `on_walk_in`: `visible`, `WALKING_IN`, walk (running), to `arena_points[0]` (300), shot (0x2F) | 1 |
| `ACTIVATED` | inline: `music_pending` → theme 1 | 1 |
| `PLAYER_DIED` | inline: replay → say `REPLAY_DIED` | 1; 0 outside the replay |
| `PARTY_DEFEATED` | inline: theme 0, S 5 | 1 |
| `PRE_DRAW` | C10 | 1 |
| `TARGET_POINTS` | `answer_target_points`: needs `frame_flag`; each intact patch's C29 point into `target_points`; the reply pointer `ReplyRef::MrPatchTargets` (P1-22) | the count; 0 without `frame_flag` |

## 7. Idioms

- C23 [D]: the two stream functions return no value in the C; the
  update stores what the particle call left in the result register (the
  new emitter) into `jet` and the patch's emitter. The port returns the
  emitter; the porter confirms from the assembly.
- `parts` holds the selectors 3..17 (index − 3); C36 writes two bytes
  for patches 9..11 (the C's index arithmetic, kept with the table of
  §4's doc).
- The squeak lists, walk speeds, throws and flight times are ROM tables
  read by index (§8); the C's float bit patterns as animation times are
  `f32` constants.

## 8. Names

- N1 **patch**: one of the twelve hit sections 3..14 (index = section −
  3); **burst** a patch hit by a shot.
- N2 **phase** (`IntroPhase`): the walk-in before the fight;
  **attack phase** (C17): (12 − patches left) / 2, indexing the tables.
- N3 **home point**: a random point of a territory, two territories
  alternate (`territory_toggle`).
- N4 **air stream**: the particle stream of a burst patch or the jet.

## 9. For the specification and the adapter

- Stub results: `ending_cutscene_runs`, the replay, every flag of C2
  both ways; the credits' shot 0x36 and another; the props' count 0..3.
- Bands: the wander's 400 (C16), burst counts 7/8 (C24), patches left
  12, 11, 1, 0, animation times around the listed marks.
- `TARGET_POINTS`' reply pointer is checked through
  `ReplyRef::MrPatchTargets` (P1-22, Q-5b8-6); the runner compares the
  static buffer's points.
- [D]: C13, C15, C17, C23, C33 are K&R without a result or with a
  register argument; the specification does not read those results.
- DEVIATIONS rows (P1-11): C19 "mr patch: balloon spawn failed" (the C
  writes through the spawn's result unchecked, `inflatableboss.c`:967);
  a guard never hit. C2 "mr patch: arena prop past the three records"
  (the C reads one record past the count when no selector matches; the
  ROM's map always matches, Q-5b8-8); a guard never hit. C2 "mr
  patch: prop list past twenty records" (the C writes every match of
  the two searches into twenty records; D-W5-79, the porter checks the
  map in P1-11_CHECKS form); a guard never hit.

## 10. Considered and rejected

- **Two functions for the two streams**: rejected; they differ only in
  the script (§6.7), merged with both aliases.
- **A `MrPatchLocal` struct**: rejected while `step_motion`'s mode 5
  leaves word 4 (R-motion; word 4 a view); it is P2-08's fallback if
  the mode writes the word (Q-5b8-9).
- **A `[MarkerPoint; 20]` array with a count**: rejected; a `Vec` with
  the length as the count (O1), capacity 20.

## 11. Open questions

- **Q-5b8-8 (this unit; O5).** The first update asks `props_with_id`
  for up to 20 props 0x3DA into a three-record buffer on the stack, and
  its matching loop reads one record past the count when no selector
  matches. The argument is data-driven (the map's props), not reached
  through a pointer. Options: (a) narrow to the ROM's map (three props,
  selectors 0x32..0x34) and limit the read to three; (b) keep the C's
  overflow. Recommendation: (a); planned as (a), `arena_points` three.
  **Answered (2026-12-12, P1-11):** (a), after the check in
  `P1-11_CHECKS.md`: the callee's limit is 40, not 20 (it ignores the
  caller's); Mr Patch's one map holds exactly three props 0x3DA
  (selectors 0x32, 0x33, 0x34), so the match always finds one; the port
  reads three records and a read past three panics (C2, §9).
- **Q-5b8-9 (this unit, against 4b's `step_motion`).** Word 4 of the
  local is his body radius; in `Motion` it is `velocity.x`. If mode 5
  of `step_motion` writes the velocity, the view breaks. Options: (a)
  keep `Motion` with the view (the porter checks 4b's mode table); (b)
  an own local struct with `Motion`'s first words. Recommendation: (a)
  if mode 5 leaves the velocity, else (b); planned as (a).
  **Answered (2026-12-12, P2-08):** the O3 view over `Motion`'s word if
  `step_motion`'s mode 5 leaves it, else his own local struct; the
  porter checks 4b's mode table (§3, T-P5).
  *Plan check 5b-8:* main settles the condition: mode 5 is
  `move_actor_scaled` (MoveSteps row 0, selector 5), which scales and
  restores `speed` only, and the forward step reads `Motion` without
  writing it; `velocity.x` survives, so option (a) holds.

## 12. Checks

- [x] The C of every function read in full; all 38 in §5 once
      (`cover.sh`).
- [x] Contract complete; stops and wraps "none" unless the row says.
- [x] Bands for the thresholds in §9.
- [x] Every integer closed set or flag cites O1/O2 (T-P2, T-P3, the
      lists' counts).
- [x] O6 outputs: C13, C29.
- [x] Types grepped (§0.3).
- [x] Long functions split (F2, F4, F5).
- [x] Repeated blocks: the streams (F23/F24), the boss shot (T-G1).
- [x] No values of initialised data; no quoted C.
- [x] `cargo check` passes.
- [ ] Not checked: the assembly of the K&R functions ([D] rows).
      `_capod_14`'s argument is settled by main (`keep_view: false`,
      Q-5b8-4's plan check note).

## Group report

### Per unit

| Unit | Planned | Ported | Split | Merged | Deferred | Dropped | O6/O7 exceptions | Questions | Compiled |
|---|---:|---:|---:|---:|---:|---:|---|---|---|
| `mr_patch` | 38 | 31 | 3 | 4 | 0 | 0 | O6 C13, C29; O5 C2 | Q-5b8-8, -9 | yes |
| `mr_patch_parts` | 25 | 25 | 0 | 0 | 0 | 0 | none | Q-5b8-13 | yes |
| `lord_woo_fak_fak` | 33 | 28 | 3 | 2 | 0 | 0 | none | Q-5b8-10 | yes |
| `lord_woo_fak_fak_parts` | 21 | 21 | 0 | 0 | 0 | 0 | none | Q-5b8-14 | yes |
| `targitzan` | 33 | 29 | 2 | 2 | 0 | 0 | O6 C19 (the hit-test hook's signature) | Q-5b8-11, -12 | yes |
| `targitzan_parts` | 14 | 14 | 0 | 0 | 0 | 0 | none | (Q-5b8-5) | yes |

164 functions: 148 ported, 8 split (the eight originals over 80 lines),
8 merged (the boss shot's six copies into two functions; Mr. Patch's two
streams into one), none deferred or dropped. No O7 exception. Not
checked in any unit: the assembly of the K&R functions (marked [D] in
the rows), the register argument of `_capod_14` (Q-5b8-4).

Paths: `claude-workspace/wave5/plans/5b-8/{mr_patch, mr_patch_parts,
lord_woo_fak_fak, lord_woo_fak_fak_parts, targitzan,
targitzan_parts}.md`; declarations in `workers/p5/g5b8/src/`.

### For the group

- **Shared types:** `group.rs` (base bundle `BossWorld`, global message
  names, stand-ins), T-G1 `boss_shot::{start, release}` with
  `ShotHolder`, `PodFlags::REPLACES_HELD` (P, L1 names it; P2-32),
  `ReplyRef` (two variants, P1-22), `MarkerPoint` (the marker records).
  *Plan check 5b-8:* `group.rs`, `BossWorld` and the stand-ins are not
  ported (§0.1 "Services"); T-G1 is `mr_patch::boss_shot` with
  `BossShotServices`; the flag is main's `PodFlags::LETTERBOX_IN_AT_ONCE`;
  `MarkerPoint` is main's `kit::marker::FoundProp`; the `ReplyRef`
  variants are M1.
- **Answers applied (2026-12-12):** see the progress note; every
  Q-5b8 id carries an Answered or Settled line after its question.
- **Against interface plans:** Q-5b8-1 (5-0's messages; 5c-5),
  Q-5b8-2 (stage F, 4a g1: fields; joins Q-5a4-11), Q-5b8-3 (4a's kit,
  4d), Q-5b8-4 (4d L1), Q-5b8-5 (the mapping), Q-5b8-6 (stage F, joins
  Q-5b4-2), Q-5b8-7 (5c-5, 4b-4's flags), Q-5b8-10 (the registry: actor
  0x298), Q-5b8-11 (5b-1 and the owner of kind 0x112), Q-5b8-13 (4b-4,
  4b: the balloon's hold flag), Q-5b8-14 (4c: interrupt ids and the
  transformation mask). Unit-only: Q-5b8-8, -9, -12.
- **Open questions:** 14 (Q-5b8-1 to Q-5b8-14).
- **Consistency with 5b-1..5b-6, 5c-5:** 5b-3's projectiles (`Motion`
  with O3 views), 5b-4/5b-6's group pattern, 5b-2's message names;
  5c-5's receiving side: `WALK_IN` per receiver, `MR_PATCH_ARENA_DOOR`
  as `ids::ARENA_DOOR`, `RETRY_BOSS_MR_PATCH` as `flags::RETRY`; the
  flag 0x9C name differs (Q-5b8-7).

### Documents of §3

Read for this group (the sections the planner brief names): stage F's
decision record (D-27) and 5-0's interface plan with its answers;
`PORTING_GUIDE.md` §3, §6 to §8; `VERIFICATION.md` §3, §4;
`REVIEW_CRITERIA.md` §4, §5; the plans of 4a..4d for the callees named
in §0.3 (through their scratch crates' declarations); 5b-1, 5b-2..5b-6
and 5c-5's `small_talkers.md` for the shared patterns; the survey and
near-copy inputs. The C of all ten TUs in full. This run was continued
after a context cut; the record does not confirm a full read of
ARCHITECTURE's decision log or of every mapping entry's `asm_review`
(the mapping's assignment was checked through the survey, Q-5b8-5).

### Not done

Nothing of the scope. One boundary slip: two one-line field edits in
the scratch crate were made with `sed -i` from Git Bash on the WSL path
(`balloon_bomb.rs`, `bubble.rs`, both in the scratch crate); the files
compile and were checked.
