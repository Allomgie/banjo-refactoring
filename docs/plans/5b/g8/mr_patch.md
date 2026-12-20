# Plan: `actors::bosses::mr_patch` (Mr. Patch; from `ch/inflatableboss.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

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
> | `mr_patch.md` (this plan) | `mr_patch/mod.rs` | `inflatableboss.c` (0x13C) | 38 | 1376 |
> | `mr_patch_parts.md` | `mr_patch/{arena_door, balloon_bomb, spotlight}.rs` | `inflatablebossdoor.c`, `balloonbomb.c`, `spotlight.c` | 25 | 592 |
> | `lord_woo_fak_fak.md` | `lord_woo_fak_fak/mod.rs` | `anglerboss.c` without the lure light (0x45D) | 33 | 1382 |
> | `lord_woo_fak_fak_parts.md` | `lord_woo_fak_fak/{lure_light, bubble, door, flare}.rs` | `anglerboss.c` (lure, 0x45E), `anglerboss/{bubble, door, flare}.c` | 21 | 621 |
> | `targitzan.md` | `targitzan/mod.rs` | `statueboss.c` (0x447) | 33 | 1256 |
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

- **Modules** (K2): the mapping's, one directory per boss, one file per
  module (`mr_patch/mod.rs` with child files, as 5b-4 and 5b-6).
  Child items `pub(super)` where the parent calls them (p).
- **Data blocks:** each boss's block 0 is its own struct by the
  descriptor's size (`MrPatch` 0x4A0, `WooFakFak` 0x130, `Targitzan`
  0x1D4; R-zero), Mr. Patch's block 1 is the expression (R-view). The
  spotlight (0x3C) and the balloon (4) have small blocks. Views do not
  overlap (checked by offset in each plan's §3).
- **Local blocks:** kinds moved by `move_actor` / `step_motion` keep
  `Motion` (R-motion; 5b-3's pattern: O3 views for the words they use
  otherwise): Mr. Patch (`body_radius` over word 4 if `step_motion`'s
  mode 5 leaves it, else his own local struct; P2-08, Q-5b8-9), Lord
  Woo Fak Fak, the balloon, the bubble (`trap_time`, `presses`,
  `wobble_period`), the flare (`ring_angle`), the dart. The shield has
  its own `ShieldLocal` (R-local).
- **Cross-kind access** goes through the partner (5-0 Q-5-5) or the
  marker: the spotlight keeps Mr. Patch at +0x3C and reads his
  `body_radius` (R-other); the balloon keeps him; the bubble and the
  flare keep Lord Woo Fak Fak, he keeps the lure light and the mouth
  actor as markers in his block; his pre-draw reads the lure's light
  handle (+0x54, Q-5-4 word view, R-other); the dart sends `SHOT` to the
  shield and reads its hit count (R-other).
- **States** are `AnimationIndex` constants (`states::…`); every
  `match` on a state ends with `_ => {}`.
- **Descriptors** (each plan's §6.1): 5-0's slots with 5b-2's standard
  values (spawn `construct_from_argument` for `func_80107C2C`, handlers
  `damageable_handlers` for `func_80108ED0`, draw `set_standard_draw`
  for `func_80101870`, alternative update `follow_path` for
  `func_80105834`, the empty hook `do_nothing` for `func_80102EC0`).
  The three arena doors take 5a-1's `door::update`, `door::on_message`
  (5-0 T5).
- **Messages** are `Message` constants (§0.4); a hook replies 1 when
  handled, 0 otherwise, unless a row says.
- **Bundles** (K3): the group's base `BossWorld`
  (`workers/p5/g5b8/src/group.rs`, 5b-4's macros `bundle!`, `hooks!`);
  `MrPatchWorld` (+ expression, HUD, collectibles), `SpotlightWorld`,
  `WooFakFakWorld`, `LureLightWorld`, `FlareWorld` (+ lighting),
  `TargitzanWorld` (+ HUD, collectibles, exploders); the small kinds
  take `BossWorld`.
- **Data** (K6): `MrPatchContent`, `LordWooFakFakContent`,
  `TargitzanContent` in `Content::bosses` (`lib.rs` `Bosses`); one
  `…Data` struct per TU with its ROM tables (PORTING_GUIDE §8: tables
  stay tables, read at run time). Code literals (actor ids, text ids,
  flags, states) are named constants of their unit (`ids`, `flags`,
  `texts`, `states` modules).
- **Handles** of other actors are `Option<MarkerId>` (5b-4 §0.1).
- **T-G1. The boss shot** (`group::boss_shot`). All three bosses keep a
  "shot held" byte (Mr. Patch +0x49D, Lord Woo Fak Fak +0x12B,
  Targitzan +0x1CD) and the same pair of functions: *start* (a held shot
  is replaced: release first and or `PodFlags::REPLACES_HELD` into the
  flags; then 4d L1's `main_enter_pod_with_node_camera(track, target,
  node, flags)`; held) and *release* (held → `main_release_pod`, not
  held). The three copies differ only in the block offset of the byte
  and in which markers they pass (Mr. Patch and Lord Woo Fak Fak: the
  given track or their own marker, target their own; Targitzan: track
  his own, no target). One generic function each over the trait
  `ShotHolder` (§6.7: merged, every original an alias; the per-boss
  `shot(world, actor, node, flags)` keeps each boss's thin wrapper
  where the C has one). The near-copy list (`nearcopy_w5_coarse.txt`
  shape `d394e615`) pairs two of the three releases; the third is the
  same by reading.

### 0.2 Flag views and fields this group names or needs (R-bit, L1)

| Where | Bits / bytes | View | Owner | Readers / writers in the group |
|---|---|---|---|---|
| actor +0x18 (local) | words | `Motion` with O3 views (5b-3) | 4b / 5b-1 | Mr. Patch, Lord Woo Fak Fak, balloon, bubble, flare, dart |
| actor +0x18 (local) | words | `ShieldLocal` (R-local) | this group | shield |
| actor +0x3C | – | the partner (Q-5-5) | 5-0 | spotlight, balloon → Mr. Patch; bubble, flare → Lord Woo Fak Fak; the minions; the dart (what it bumped) |
| actor +0x50, +0x54 | – | `target_pitch`, `target_yaw` | 4a g1 | Mr. Patch, spotlight, Lord Woo Fak Fak |
| actor +0x54 | word | 5-0 T26's word view (Q-5-4): a light handle (lure, flare), the shield's hits | 5-0 | lure light, flare, shield; Lord Woo Fak Fak reads the lure's, the dart the shield's |
| actor +0x58 | – | `timer` (T25) | 5-0 | all bosses, spotlight, bubble (its age), dart, shield, lure |
| actor +0x9B | byte | `alpha` | 4a | Lord Woo Fak Fak (pre-draw), lure |
| lifecycle +0x64 | 16 | `visible` | 4a g3 | Mr. Patch, Lord Woo Fak Fak (lure), lure, mouth actor |
| | 17 | `pending_delete` | F | balloon |
| | 20 | `kind_latch` | 5-0 | Mr. Patch (radius), balloon (burst once), flare (homing) |
| ids +0x6C | 8..0 | 5-0's nine-bit accessor | 5-0 | balloon (patches left), flare and bubble (player slot) |
| territory +0x70 | 15..10 | the state | F | all |
| | 0 | `positional_sounds` (the actor's sounds are 3D) | 4a g1 | Mr. Patch, Lord Woo Fak Fak, the jiggy, flare, door |
| behaviour +0x74 | 30 | the neutral accessor by position (P1-17; a dialog of his runs) | 4a's flag table | Mr. Patch |
| | 17 | neutral accessor by position (P1-17; constructor-set; Targitzan clears it on the minions; Q-5b8-2) | 4a's flag table | Targitzan |
| | 15..7 | the variant (`placement_value()`) | 4a g2 | spotlight |
| | 3..0 | the draw mode | 4a g1 | all bosses |
| presentation +0x78 | 15..14 | the shadow's mode | 4a g1 | lure light |
| | 13..12, 11..9 | neutral accessors by position (P1-17; Q-5b8-2) | 4a's flag table | Lord Woo Fak Fak (state 11) |
| | 7..6 | neutral accessor by position (P1-17; 4a g1's resource set-up reads it; Q-5b8-2) | 4a's flag table | Lord Woo Fak Fak (writes 3), Mr. Patch (reads) |
| activity +0x7C | 12 | `frame_flag()` | F | all bosses, bubble |
| marker +0x10 | – | the skeleton (`func_801040A8`) | 4a | Targitzan's hit test |
| marker +0x18 | 20..17 | the struck hit volume: the neutral accessor by position (P1-17; 5a-4's `contact_kind`, Q-5a4-11, Q-5b8-2) | 4a's flag table | Mr. Patch, Lord Woo Fak Fak |
| marker +0x1E | three shorts | neutral accessor by position (P1-17; the bubble clears them every frame; Q-5b8-2) | 4a's flag table | bubble |
| marker +0x24 | 31..22 | the marker's kind (0 player) | F | bubble |

### 0.3 Demand of the group (R-up)

| Item | Original | Owner | Planned as | Units |
|---|---|---|---|---|
| G1 | the fields of §0.2 formerly unnamed | 4a's flag table (P1-17; wave-4 change) | neutral accessors by position, private views by use (Q-5b8-2) | all |
| G2 | kit entries without a 5-0 row: `_subaddieDll_entrypoint_10`, `_12`; `_subaddieskeleton_entrypoint_2`, `_3`; `_subaddieaudioloop_entrypoint_7`; `_subaddiefind_entrypoint_0`; `_subaddieaudioquick_entrypoint_1`; `_suexpression_entrypoint_7`, `_8`, `_10`, `_19`; `_subaddiecustomhits_entrypoint_0`; `_chbaddiesetup_entrypoint_5` with `_10` | 4a g1, g3; 4d | the plans' names into 4a's blocks as (P), 4a's names win (P2-24; wave-4 change) (Q-5b8-3) | all |
| G3 | the pod flag 0x2000 (a held shot replaced) | 4d L1 (`pod.md`, `PodFlags`) | `PodFlags::REPLACES_HELD` (P), named by L1 (P2-32; Q-5b8-4) | T-G1 |
| G4 | the reply of `TARGET_POINTS` naming content-held points | stage F (`ReplyRef`) | typed `ReplyRef` variants `ReplyRef::MrPatchTargets`, `ReplyRef::WooFakFakTarget` (P1-22; Q-5b8-6, with Q-5b4-2) | Mr. Patch, Lord Woo Fak Fak |

The units' other services are existing items of their owners, reached
through stand-in traits (`group.rs`): 4d's pod camera (L1
`main_enter_pod_with_node_camera`, `main_release_pod`), cutscene
director (`ending_cutscene_runs`), front end (`unlock_replay_entry`,
`leave_replay_entry`, `restart_replay_entry`), intro text
(`show_intro_text`, `spawn_intro_text`), credits (`_chcredits_1`),
exploders (L5: `explode`, `explode_model`, `set_exploder_speed`,
`_section`, `_radius`, `_dust`), light fader (`fade_out_light`), appear
effect (`appear_effect`, `appear_effect_now`), deflect (L9:
`deflect_cylinder`, `keep_out_of_cylinder`), bubble draw (`_chbubble_0`);
4a's `kit::talk` (`say`), `kit::find` (`first_of_id`), `kit::audio`,
`kit::fade`, `kit::skeleton` (`bone_position`), `kit::marker`
(`prop_of_id_and_selector`, `props_with_id`), `kit::custom_hits`, the
framework's animation, collision, spawn and message calls; 5a-1's door
library (`door::make_sliding`, `set_move_time`, `set_open_delay`,
`use_sound_preset`); 5a-5's collectibles (`spawn_collectible_now`,
`collected_state` (`func_800D0B68`, P1-24; Targitzan's C3), `move_collectible`); 5b-1's `walker::lift_sight_limit`;
4b's flags, music (`set_theme_phase`, `start_track`), HUD counter and
timer, `move_actor`, `step_motion`, camera shake, `reset_main_camera`;
4c's player API (`main_player`, `force_state`, `place`,
`set_control_lock(_at)`, the walk calls, `send_interrupt`,
`interrupt_player`, `controller_of`, `focus_position`).

Looked for existing types (grep inside WSL over the round-1 and 5b
scratch crates and the 4a..4d scratch crates, without `target/`;
`out/look.txt`, `out/pod.txt`, `out/kit.txt`): `PodFlags`, `LightId`,
`CollectibleRef`, `AppearFlags`, `CustomHits`, `HitTestHook`,
`DoorOptions`, `MarkerPoint`-like records (`prop_of_id_and_selector`'s
answer), `Motion`, `MoveResult`. Used, not declared again, except the
stand-ins `group.rs` copies for `cargo check`.

### 0.4 Messages the group reads or sends (P2-18: the senders' names; P1-01, P1-03)

| Id | Name | Owner | Readers / senders in the group |
|---|---|---|---|
| 0x06 | `TARGET_STAND_POINT` (4d T1, W4; reply vector) | 4d / 5a-3 | spotlight sends, Mr. Patch replies his head point |
| 0x07, 0x08 | `door::OPEN`, `door::CLOSE` (5a-1's module constants, P1-03) | 5a-1 (`door`) | all three bosses send to their doors; Targitzan's `OPEN` to the shield |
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
| 0x9C | `POSE_BONES` (global, P1-03) | 5b-3 (Q-5b3-1) | Targitzan |
| 0x9F | `PARTY_DEFEATED` (global, P1-03) | 5b-4 (Q-5b4-1) | all three bosses |
| 0xA2 | `TARGET_POINTS` (global, P1-03) | 5b-4 (Q-5b4-1, -2) | Mr. Patch, Lord Woo Fak Fak |

Text ids of `DIALOG_ENDED` / `DIALOG_STEP` (0x10xx, 0xFxx, 0xCEB) are not
messages; they are each unit's `texts` constants.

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
| C2 | `func_8080000C`; first update | B, local word 4, `visible`, draw mode | clears flags 1, 2, 4, 3, 5; `BEATEN` and no parade → `DEFLATED`, intro text seen, delete, return; scale 1.4; toggle, throws; radius 0.35; marker solid off; three model points := position; 12 × C36 intact; two territories (`_subaddieDll_10`, G2); C12; draw mode 2; the expression (`_suexpression_7`); the two prop lists (`prop_of_id_and_selector`, ≤ 20); the arena points (`props_with_id` 0x3DA, the callee's limit 40 records, not the caller's 20; three records, matched by selector 0x32..0x34; a record past the third panics "mr patch: arena prop past the three records"; P1-11, Q-5b8-8); phase `RETRY` / `WAITING`, `NONE` without Banjo-Kazooie in the party; parade → draw mode 1, S 18 / 19 by the credits' shot, return; retry → `start_retry`; replay → `start_replay`; else `visible` off, intro text seen | – | each branch; the props' count 0..3 (O5, Q-5b8-8) |
| C3 | `func_80800408`; on remove | – | the expression's release; the 12 patch emitters and the jet freed | – | emitters none / some |
| C4 | `func_808004A0`; update | – | C24; the expression's update; C32; C34; `update_state` (S 2, 4, 6..13, 15, 18; §6.2); C31 | – | each S and one other |
| C5 | `func_80800A98`; message hook | many | §6.3 | – | each message of §6.3; default 0 |
| C6 | `func_80800F84`; many | B, collidable, `visible` | `play_animation`; S 11 throws from the table by C19; 13 `shrink_from` := scale; 14 shot (0x2B, 0x30), say `DEFEATED`, not collidable; 16 `visible` off; animation speed 0.8 for the talk states | – | each S of the switch and one other |
| C7 | `func_808010BC`; C5 (`STRUCK`) | flag 5, behaviour 30 | flag `HIT_HINT_SHOWN` unset and the struck section (marker +0x18 bits 20..17, neutral accessor by position, P1-17; Q-5b8-2) 3..14 intact → say `HIT_HINT`, set the flag, bit 30 | – | section 2, 3, 14, 15; intact / burst |
| C8 | `func_80801164`; C5 (`SHOT`) | B | section 3..14 not burst: C29 (point), sound, C9, C14 anchor, C23 stream into the patch's emitter, C36 burst, C6 12, `hit_once`; C20 left 11 → flag 5, say `HALF_BURST`, shot (0x2D, 0x20), bit 30; left 0 → flag 0, shot (0x29, 0x30) | – | sections as C7; left 12, 11, 1, 0 |
| C9 | `func_808012EC`; C8 | – | two particle scripts at the point with the radius × 0.4 and × 0.6 | – | **trap points** (two s16 conversions) |
| C10 | `func_80801418`; C5 (`PRE_DRAW`) | `kind_latch`, `frame_flag` | asset hold, expression pre-draw (`_19`), C31's radius unless latched, render settings, part selectors 3..17 from `parts`; `frame_flag` set, latch cleared | – | latch both ways |
| C11 | `func_80801554`; draw | model points | draw with the pre-draw message; `frame_flag` → the three model points; S < 16 → shadows (bones 12, 26, the body; presentation 7..6 read through the neutral accessor by position, P1-17; Q-5b8-2); the emitters drawn | **Draws** the model, shadows, emitters | S 15, 16; flag both ways |
| C12 | `func_8080183C`; C2, C4 | `territory_toggle`, `next_home`, local destination | toggle; a random point of the territory (`_subaddieDll_12`) as `next_home` x, z, y kept; the destination a random offset 0..1000 | – | toggle both ways |
| C13 | `func_80801904`; C8 | – | `anchor_high` for patches 3..5, else `anchor_low` | – | patch 2, 3, 5, 6; [D] the C's `int` |
| C14 | `func_80801958`; C5 | B, behaviour 30 | by text: `ARRIVAL` nothing; `INTRO` the intro text, then as `RETRY`: S 4, shot (3, 0x20); `FIGHT` → C33; `HALF_BURST`, `HIT_HINT` bit 30 off; `DEFEATED` smooth off, scale × 4, S 15, radius, shot (11, 0x38); `REPLAY_DIED` restart / leave replay; animation speed 0.8 | – | each text and one other |
| C15 | `func_80801AD8`; C5 (`DIALOG_STEP`) | – | `HALF_BURST` → defer 0 | – | [D] no result |
| C16 | `func_80801B04`; C4 (S 6, 8) | local, yaw, `walk_speed`, `go_home_next`, timer | yaw to the destination, speed approaches 200/s, turn, `step_motion` (mode 5, the curve); within 400: `go_home_next` → S 7, destination := `next_home`, cleared, timer 4..6; not `hit_once` → S 9, timer 6..8; else S 10 | – | distance 399/401; each branch |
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
| C29 | `func_80802590`; C5, C8 | – | the section's hit volume (`func_800B0D80`): point and the distance as int; none → position, 0 | – | **trap point** (distance to int); found / not |
| C30 | `func_8080267C`; C4 | local word 4, `kind_latch` | when `visible`: radius := bone 3's x × scale; latch set | – | visible both ways |
| C31 | `func_8080272C`; C4 | B | phases: `ARRIVED` with `shot_ended` and `noticed` → first time flag 2, S 2, draw mode 1, shot (1, 0x20), `started`, theme 1; in S 4 → clear, unlock, walk to `arena_points[2]` (400), `LIGHTS`; `RETRY` in S 4 → `noticed`, unlock, walk, `LIGHTS` | – | each phase; flags both ways |
| C32 | `func_80802910`; C4, C14 | B, flags, collidable | theme 4, C38 release, reset main camera, C28, flags `FIGHT_RUNNING`, `RETRY`, unlock replay 0x25, unlock the player, `FIGHT`, collidable, marker solid | – | – (decomp comment wrong, Q-5b8-5) |
| C33 | `func_808029AC`; C4 | – | `FIGHT_RUNNING` and not `DEFLATED` → HUD item 0xEC := C18 | – | [D] no result; flags |
| C34 | `func_80802A00`; many | – | T-G1 start with his marker as track | – | – |
| C35 | `func_80802A2C`; C34 | `shot_held` | T-G1 start (§0.1) | – | held both ways |
| C36 | `func_80802AD8`; C2, C8 | `patches`, `parts` | the state; patches ≥ 9 set two part bytes, others one | – | patch 0, 8, 9, 11 |
| C37 | `func_80802A9C`; many | `shot_held` | T-G1 release | – | held both ways; Q-5b8-4 [D] |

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
| local words 0..7 | game state | `Motion` (R-motion), word 4 the O3 view `body_radius` if `step_motion`'s mode 5 leaves it; else his own local struct with `Motion`'s first words (P2-08, Q-5b8-9; the porter checks 4b's mode table) |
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
  the file). The two prop lists are `Vec<MarkerPoint>` (count and
  records, ≤ 20; O1 the count is the length). Emitters
  `Option<EmitterId>`, loop sounds `LoopSound`. Fixed: fields and
  types; names (p).
- **T-P5 `body_radius`** (O3 view over local word 4 if `step_motion`'s
  mode 5 leaves it; else a field of his own local struct; P2-08,
  Q-5b8-9).
- **T-P6 `MrPatchContent`**, **T-P7 `MrPatchData`**.
- Constants (p): `ids` (0x13C, 0x13D, 0x13E, 0x36E, 0x234, 0x34D,
  0x46E), `flags` (temporary 0..5, `BEATEN` re-exporting the global
  `MR_PATCH_BEATEN` 0x9C (P2-27), `RETRY` 0x17F, `HELPERS_SEEN` 0x6AC),
  `texts` (0x1082..0x1087, 0x10CC, 0xCEB); 0x0A imported as
  `conga::messages::WALK_IN` (5c-5's, P1-01); the jiggy 0x17, the HUD item 0xEC, the speaker
  0x3A, the replay entry 0x25.

## 5. Functions (ids F…)

`<W>` is `MrPatchWorld`. Fixed unless (p).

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
| F36 | `func_80802A2C` | `group::boss_shot::start` | merged (T-G1) | C35 |
| F37 | `func_80802A9C` | `group::boss_shot::release` | merged (T-G1) | C37 |
| F38 | `func_80802AD8` | `set_patch_state(world, actor, patch, PatchState)` | ported | C36 |

38 originals: 31 ported, 3 split, 4 merged (F23 with F24; F36, F37 into
T-G1 with the other bosses' copies).

## 6. The cut

### 6.1 The descriptor

| update | alt. | draw | remove | handlers | first update | spawn | message | blocks |
|---|---|---|---|---|---|---|---|---|
| F4 | `follow_path` | F11 | F3 | `damageable_handlers` | F2 | std | F5 | block 0 `MrPatch`, block 1 the expression |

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
| `SHOT_END` | `on_shot_end`: node 0x14 → S 17, shot (0x31, 0x10), `door::OPEN` to the door 0x46E; 0x31 → not held, delete; 3 → retry ? nothing : shot (0xC, 0x20); 0xA → not held; 0xC, 0x19, 0x22 → `shot_ended`; 8 → defer 2, shot (0xA, 0x10) | 4 after a new shot, else 3 |
| `DIALOG_ENDED` | C14 | 1 |
| `DIALOG_STEP` | C15 | 1 |
| `AFTER_LOOP` | by the argument: 0 C20, 1 C19, 2 C21, 3 C22 | 1 for 0..2, the C's value for 3 |
| `PLAYER_NOTICE` | inline: `WALKING_IN` → `ARRIVED`, walk to `arena_points[1]` (300), shot (0x19), say `ARRIVAL`, `door::CLOSE` to the door; else `noticed`, lock the player at his position | 1 |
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
  ROM's map always matches, Q-5b8-8); a guard never hit.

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
- [ ] Not checked: the assembly of the K&R functions ([D] rows) and
      `_capod_14`'s register argument (Q-5b8-4).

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
