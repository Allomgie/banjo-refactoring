# Plan: `actors::npc::{jolly_roger, merry_maggie}` (from `ch/jollyroger.c`, decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Presentation +0x78 bits 23..20 are the live accessor `PresentationFlags::kind_index` / `set_kind_index` (PS-1); read `kind_presentation_field` as that accessor (Q-61-10, Q-62-6).

> **Plan check 5c-5 (2026-12-22):** §2 names every original in full (tool check); names aligned to main at `29b3c97` (record `claude-workspace/wave5/coord/plancheck/PC_5c-5.md` §4): `Message::DIALOG_AIM_YOURSELF` (0x52), `Message::DIALOG_FRAME_SHOT` (0x57), `drawn_this_frame`, the flag views as 4a named them, and the other calls listed there; items missing on main are in its §5, open points in its §6 (not answered here).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Progress note (group planner 5c-5, updated 2026-11-21).**
> - Cut into 11 units (§0.1). **All 11 plans written** (2026-11-21):
>   `jolly_roger`, `pawno`, `jrl_captains`, `cheato`, `king_jingaling`,
>   `master_jiggywiggy`, `bill_and_dilberta`, `mayahem_hosts`,
>   `stony_and_ssslumber`, `madame_grunty`, `small_talkers`; the scratch
>   crate passes `cargo check` with all of them. The group report is the
>   last section of this file. **Done.**
> - TUs read in full: all 18 (`amazongoldhordeofficial`, `amazonstadiumguard`,
>   `blackeye`, `captainblubber`, `conga`, `eato`, `friendlystonehead`,
>   `jadesnake`, `jollyroger`, `kingjinjo`, `loggo`, `madamegrunty`,
>   `masterjiggy`, `mine/prospector`, `pawnbroker`, `prisonbits`, `squits`,
>   `stoneballcoa`), including the other groups' parts of the shared TUs.
> - §3 documents read in full: the three briefs, the stage F record, 5-0's
>   interface plan, QUESTIONS_W4_W5, ARCHITECTURE (family pattern §4.3,
>   §4.12, §4.14 and the decision log), PORTING_GUIDE §3, §6–§8 and the
>   cited RULES, VERIFICATION §3–§4, REVIEW_CRITERIA §4–§5; 5a-1's
>   `door.md`, `ice_key_vault_door.md`, 5a-5's `collectibles.md`, 4a g3's
>   `talk_control.md` (§1–§5), 5b-2's `minjo.md` §0.
> - Nothing left in scope.
> - **Answers applied (2026-12-12):** P1-01, P1-03 (Q-5c5-4: §0.4, the
>   units' message modules), P1-02 (0x49), P1-04 (Q-5c5-1: §0.5, F-S3
>   `speaker`, F-S4 `after`, the phase-3 note), P1-06 (flag 0, Q-5c5-5),
>   P1-17 (Q-5c5-2, Q-5c5-3: §0.3, §0.6), P1-24 (D7, every unit), P2-01
>   (Q-5c5-6, `jrl_captains.md`; `add_items` in every unit), P2-17
>   (Q-5c5-9, `stony_and_ssslumber.md`), P2-27 (`small_talkers.md`), P2-35
>   (D5 dropped, `master_jiggywiggy.md`), P3-02, P3-03, P3-14; open: none.

## 0. The group (5c-5, talkers and traders)

248 functions in 18 TUs, about 7,100 lines: the NPCs that talk, trade and
hand out rewards. Every TU is read in full. This section holds what all
units share; each unit's plan refers to it.

### 0.1 The cut

| Unit (plan) | Modules (mapping targets) | TUs | Functions | Lines (C) |
|---|---|---|---|---|
| `jolly_roger.md` (this) | `jolly_roger` (13), `merry_maggie` (6), the helper `jolly_roger::dialog_shot` (no originals of its own; §0.5) | `jollyroger.c` (the inn door is 5d-3's) | 19 | 560 |
| `pawno.md` | `pawno` (15), `pawno::shop_item` (4), `pawno::prop` (4) | `pawnbroker.c` | 23 | 606 |
| `jrl_captains.md` | `captain_blackeye` (13), `captain_blubber` (9) | `blackeye.c`, `captainblubber.c` | 22 | 959 |
| `cheato.md` | `cheato` (21) | `eato.c` | 21 | 491 |
| `king_jingaling.md` | `king_jingaling` (12), `king_jingaling::throne_room_prop` (5) | `kingjinjo.c` | 17 | 604 |
| `master_jiggywiggy.md` | `master_jiggywiggy` (14) | `masterjiggy.c` (the glow is 5d-4's) | 14 | 330 |
| `bill_and_dilberta.md` | `bullion_bill` (16), `dilberta` (21) | `mine/prospector.c`, `prisonbits.c` (the code lock is 5d-2's) | 37 | 950 |
| `mayahem_hosts.md` | `gold_horde_official` (16), `stadium_guard` (10), `kickball_coach` (6) | `amazongoldhordeofficial.c`, `amazonstadiumguard.c`, `stoneballcoa.c` | 32 | 975 |
| `stony_and_ssslumber.md` | `stony` (15), `ssslumber` (8) | `friendlystonehead.c`, `jadesnake.c` | 23 | 705 |
| `madame_grunty.md` | `madame_grunty` (15) | `madamegrunty.c` (the tent door is 5a-1's) | 15 | 350 |
| `small_talkers.md` | `conga` (10), `loggo` (6), `squits` (9) | `conga.c`, `loggo.c` (the breakable is 5a-3's), `squits.c` | 25 | 640 |

Sum: 248 functions. The cut follows likeness of kind and the shared
helpers: the JRL traders share `dialog_shot` (§0.5) and the held item;
Bill and Dilberta are one module of two TUs (the mapping's `dilberta`
target spans `prospector.c` and `prisonbits.c`); the three Mayahem hosts
are the three sub-game hosts of the temple.

All modules are `bt_game_content::actors::npc::<module>` (the mapping's
`bt_game::…` paths, D-14: content). The family pattern is ARCHITECTURE
§4.3 and §4.12 (kinds over the kit, the dialog camera and the pod); 5-0
§6 counts "the NPCs with a dialog and a reward" as **not a family**. The
one shared shape this group found, the hand-copied dialog-shot helpers,
is §0.5 and question Q-5c5-1.

### 0.2 Conventions (5-0 §3 applied; every unit)

- **Kinds** (K2): a module per kind with `<kind>_entry()` and
  `<kind>_info()` (doc alias of the overlay's getter). Standard hook
  values as 5-0 §3.3 lists them: the spawn hook `construct_from_argument`
  (`func_80107C2C`), the draws `set_standard_draw` (`func_80101870`) and
  `draw_with_message_setup` (`func_801018A4`), the alternative update
  `PathWorld::follow_path` (`func_80105834`), the empty update
  (`func_80102EC0`), the handlers getter `func_80108ED0`.
- **Hooks** (K3, K5): `fn name<W: <Kind>World>(world: &mut W, actor:
  ActorIndex, …)`; each module declares `pub trait <Kind>World` as a
  bundle with a blanket impl over the service traits it reaches (K4).
  Locals are read into Rust locals, the calls made, stores written back;
  stores the original makes before a stop point stay before it.
- **State number** (Q-5-9 (a)): the territory's bits 15..10 as
  `AnimationIndex` constants of the module, named by meaning; a `match`
  over the state ends with a do-nothing arm (the other values of the 64).
- **Local blocks** (K1): the 0x20 bytes at +0x18 as a `KindState` struct
  per kind (R-local); data blocks (+0x82) as the kit's types where the kit
  owns them (`ItemExchange`, the expression, `SubGame`), else a struct of
  the module (R-block).
- **Data** (K6): ROM tables as `<Module>Data` in `Content::npc` (field per
  module; values loaded by `bt_game`); an initialised variable the code
  writes is **state** in `Content::npc` whose initial value the loader
  sets (named per unit). No values of initialised data in the plans.
- **Integers in floats** (T26, Q-5-4): `word_of` / `float_of_word`.
- **Dialog ids, flags, items, actor ids** are code literals: named
  constants of the module (`texts::…`, `flags::…`), the types of their
  owners (`GameFlag`, `ItemId`, `ActorId`, `CollectibleRef`).

### 0.3 Flag views and fields the group touches (R-bit, L1)

| Where | Bits | View | Owner | Units |
|---|---|---|---|---|
| lifecycle +0x64 | 20 | `kind_latch()` / `set_kind_latch(bool)` (P3-19) | 5-0 | maggie ("noticed"), cheato (music latch), madame grunty, master jiggywiggy, ssslumber (pod taken), stony, guard |
| | 19 | `kind_latch_2()` / `set_kind_latch_2(bool)`, the neutral accessor in 4a's flag table (P1-17) | 4a (P1-17) | jolly ("laughed"), king jingaling's prop, the code lock (5d-2), cheato, the gold horde official ("walk started") |
| | 16 | `visible()` / `set_visible(bool)` | 4a g3 | jolly (message 0x6E) |
| ids +0x6C | 8..0 | the nine-bit neutral field (P3-19): `ActorIds::kind_value()` / `set_kind_value(u32)` on main | 5-0 | cheato and king jingaling (the shot phase), blackeye (the dialog rotation), ssslumber (the jiggy's travel count), squits (the mode), the throne prop |
| | 20..9 | `actor_id()` | F | jolly (the framing by kind) |
| territory +0x70 | 15..10 | the state number | 5-0 | every kind |
| | 31..25 | `territory_group()` (stored plus one) | 4a g3 | dilberta in prison (the random point) |
| behaviour +0x74 | 30 | `BehaviourFlags::talk_latched()` / `set_talk_latched(bool)`, the framework's name on main (D-W5-8; was `kind_behaviour_bit`, plan check 5c-5; 5c-2, 5c-3, 5c-4, 5c-9 use it too) | 4a (P1-17) | blackeye ("talking"), the kickball coach (set beside the state) |
| | 15..7 | `placement_value()` (the variant) | 4a g2 | stony, the kickball coach, blubber |
| presentation +0x78 | 23..20 | `PresentationFlags::kind_index()` / `set_kind_index(u32)` on main (PS-1; was `presentation_bits_23_20`) | 4a (P1-17) | blubber |
| | 13 | no single-bit accessor on main: bit 13 is the high bit of `PresentationFlags::blink_state()` (bits 13..12); dilberta's private view `already_placed` reads `blink_state() & 0b10`, its doc naming bit 13; no core item (PC-5c5-4, D-W5-80; was `presentation_bit_13()`) | 4a (P1-17) | dilberta in GGM (first update) |
| activity +0x7C | 12 | `ActivityFlags::drawn_this_frame()` (was `frame_flag()`) | F | jolly, ssslumber, bill |
| components +0x94 | 30 | `ComponentFlags::skips_frustum_test()` / `set_skips_frustum_test(bool)` (a constructor option; the framework's name on main, D-W5-8; was `components_bit_30()`); each kind's private view | 4a (P1-17) | jolly (cleared while laughing), loggo (set on 0x91, cleared each frame) |
| actor +0x3C | – | `partner` (Q-5-5) | 5-0 | king jingaling, pawno, blubber |
| actor +0x58 | – | `timer` (T25) | 5-0 | madame grunty, master jiggywiggy, squits, king jingaling |
| actor +0x50, +0x54 | – | `target_pitch`, `target_yaw` as words (T26) | 5-0 | madame grunty (the roll's row) |
| marker +0x28 | 9 | `set_collidable(bool)` (`func_8010A570` false, `func_8010A590` true, `func_8010A5B0` the value) | 4a g3 | loggo |
| | 13 | `MarkerPacked::marker_bit_13()` / `set_marker_bit_13(bool)` on main (byte +0x2A bit 5; was `marker_bit_13_at_28()`, P1-17, with 5a-2's Q-5a2-8); stony's private view `awake` | 4a (P1-17) | stony ("awake", the model part) |

Decided (P1-17, Q-5c5-2, Q-5c5-3): every bit or field above without an
owner's name is one neutral accessor named by position in 4a's flag
table (stage F's words; wave-4 change: part A's work item), and each kind
wraps a private view named by its use (D1, P3-19). An owner may give a
meaning-name in the 4a plan check; the accessor names here are
position names, and 4a's spelling wins.

### 0.4 Messages the group reads or sends (P2-18: the senders' names)

| Id | Name | Owner | Notes |
|---|---|---|---|
| 0x05 | `pawno::messages::SOLD` (a module constant; the global 0x05 is 4d T1's `TARGET_DETONATE`, another meaning, so the module constant stays and its doc names the shared id: P1-01, P1-03; PC-5c5-3, D-W5-81) | this group (pawno, the sender) | pawno to his shop item |
| 0x07, 0x08 | `door::messages::OPEN`, `door::messages::CLOSE` | 5a-1 | madame grunty to her tent door (`MADAME_GRUNTY_TENT_DOOR`, 5a-1); conga to Mr. Patch's arena door (0x46E, 5b-8) |
| 0x0A | `conga::messages::WALK_IN` (no global name: P1-01, P1-03; Conga is the sender, so her module declares it and 5b-8's Mr. Patch imports it) | this group (conga) | conga to Mr. Patch (0x13C, 5b-8), whose handler walks the player into the arena |
| 0x0B | `SHOT_END` | 5a-1 | the pod's end of a shot; the argument is the shot; replies 3 or 4 (loggo replies 3 and talks on shot 6) |
| 0x0D | `Message::RELEASE_HELD` (the catalogue's name on main; the sender is 5a-5's collectible registry, `collectibles.md` C20: a collectible spawned with a parent reports to it; plan check 5c-5: the catalogue wins, D-W5-35, D-W5-75; was `collectibles::messages::RELEASE_HELD` (P)) | 5a-5 | ssslumber |
| 0x0E | `POD_NODE_REACHED` (global, P1-03; the pod is the sender) | 5b-2 | the pod's node-camera step; blubber |
| 0x1F | `PRE_DRAW` | 4a g1 | blackeye, king jingaling, the kickball coach |
| 0x20 | `OPTION_EVENT` (W4, L4's name; P1-03) | 4d L4 | cheato |
| 0x3F | `STRUCK` | 4a g3 | king jingaling |
| 0x2E, 0x2F | `DIALOG_ENDED`, `DIALOG_STEP` | 4a g3 | argument (4a g3 F19): the dialog in the high half, the answer in the low half; the kinds read both halves as `i16` |
| 0x30 | `DIALOG_CHOICE` (W4; not 5b-2's `COUNT_QUERY`, P1-03) | 4a g3 | master jiggywiggy answers with a number |
| 0x31 | module constants (P1-01, P1-03: no dialog sender, a meaning per sender): the glow's `jiggywiggy_world_open_effect::messages::DIALOG_CLOSED` to master jiggywiggy, declared by its sender (5d-4); Dilberta's to Bill at her arrival, `dilberta::messages::DIALOG_CLOSED` (this group, the sender) | 5d-4; this group | master jiggywiggy, bill |
| 0x32 | `PLAYER_NOTICE` | 4a g3 | maggie, master jiggywiggy |
| 0x3D | `AFTER_LOOP` | 4a g2 | the deferred message (`defer_message`): pawno, bill, blubber, gold horde |
| 0x3E, 0x40 | `TOUCHED`, `SHOT` | 4a g3 | loggo |
| 0x49 | `MAP_LOADED` (P1-02; sent per actor after the automatic spawns, the cutscene id as argument) | 4a g2 (N47) | dilberta |
| 0x52 | `DIALOG_AIM_YOURSELF` (the catalogue's name; was `DIALOG_CAMERA`, plan check 5c-5) | 5a-5 | the dialog camera asks for the framing |
| 0x57 | `DIALOG_FRAME_SHOT` (global, P1-03; on main under this name, was `DIALOG_SHOT`, plan check 5c-5) | the catalogue (wave 4) | the dialog camera asks the owner for a shot: low half the shot, high half the variant; replies 2 (taken) or 1 |
| 0x6E | `DANCE` (the jukebox's name, the sender; P1-03, Q-5d3-5); **not on main** (plan check 5c-5, PC_5c-5 §5): the first of 5d-3's jukebox unit and this unit to land adds it to the catalogue, the other imports it (PC-5c5-7, D-W5-82) | 5d-3 | jolly |
| 0x29, 0x2A | `RESOURCES_ACQUIRED`, `RESOURCES_RELEASED` | 4a | dilberta |
| 0x90, 0x91 | `EXPLODED`, `STOOD_ON_TALK` (the catalogue's name for 0x91, D-W5-5; was `PLAYER_ON`) | 4d L5, 4a | loggo |
| 0x95 | `ACTIVATED` | 4a | every kind with an expression or a spawn-time choice |

Decided (P1-01, P1-03, Q-5c5-4): a number with one meaning from one
sender has one name in stage F's `Message`; a number with several
meanings has module constants `<module>::messages::NAME`, declared by the
sending module if it is in wave 5, else by the receiver's, and imported
by every receiver of that sender; a wave-4 sender's name is never
replaced. This group declares `pawno::messages::SOLD`,
`conga::messages::WALK_IN` and `dilberta::messages::DIALOG_CLOSED`, and
imports `Message::RELEASE_HELD` (the catalogue, plan check 5c-5) and
`jiggywiggy_world_open_effect::messages::DIALOG_CLOSED` (5d-4).

### 0.5 The shared helper `actors::npc::jolly_roger::dialog_shot` (R-param, Q-5c5-1)

> **Plan check 5c-5:** the helper lives at `actors::npc::jolly_roger::dialog_shot` (file `actors/npc/jolly_roger/dialog_shot.rs`; a submodule of `jolly_roger`, so the heading names only the two mapped kinds: the helper has no originals of its own and no mapping target): the former path `actors::npc::dialog_shot` lay directly under the family prefix (PC-5c5-1, D-W5-80, §11). 5b-5's Klungo spiral (U5) and the other groups' users import it from there (D-W5-66; `PC_5c-5.md` §8). F-S1 keeps `-> ShotPhase`; a caller that needs the original's "was a shot running" result (the spiral) takes `phase != ShotPhase::IDLE` before the call (PC-5c5-2, D-W5-80).

ARCHITECTURE §4.12 lists the dialog camera as "copied by hand into
several NPCs". In this group five TUs carry the same four helpers around
the pod (4d L1) and the dialog camera (4d L3), and a fifth one, the
answer to `DIALOG_FRAME_SHOT`:

| Helper | jolly / maggie | pawno | bill | cheato | king jingaling |
|---|---|---|---|---|---|
| end the shot | `80800E30` | `80800AA8` | `80800970` | `80800CC0` | `80800C18` |
| focus the dialog camera | `80800E6C` | `80800AE4`¹ | `808009B0`¹ | `80800D08`¹ | `80800C60`¹ ² |
| start a node shot | `80800F3C` | `80800B88`¹ | `80800A64`¹ | – | `80800CFC`¹ |
| start a fixed shot | `80800FBC` | – | – | – | – |
| answer `DIALOG_FRAME_SHOT` | `80800DD8` | `80800A50` | `80800910` | `80800C64` | `80800BBC` |

Cheato and King Jingaling keep the phase in the ids word's nine bits
(`kind_value`, §0.3); their wrappers read it into a `ShotPhase` and write
it back, as the C's stores keep the other seven bits of the half-word.
² King Jingaling's focus calls his own framing function (`80800B28`,
which also answers `DIALOG_AIM_YOURSELF`) where the others call the three
dialog-camera setters; that function makes the same three calls after
pure reads (the animation id, a moved point), so the wrapper picks the
framing and the position as `80800B28` does and passes them to F-S2
(`king_jingaling.md`).

Checked against the C of each TU (`pawno.md`, `bill_and_dilberta.md`).
¹ The copies of pawno, bill, cheato and king jingaling have no arm for
phase 3 (they do nothing), where jolly's treat 3 like 1 (focus) and like
2 (node shot). No kind of **this group** stores 3 in its own phase (the
phase is written only by these helpers and by Bill's `ACTIVATED`, with
0, 1 and 2, and the blocks start zeroed), so for these kinds the
difference is not observable (PORTING_GUIDE §6.7) and the copies merge;
the adapter keeps those entries to phases 0 to 2 (each unit's §9).
Corrected (P1-04, Q-5c1-1 (a)): phase 3 **is** written elsewhere: 5c-3's
Tiptup stores 3 through F-S4 (`after: HELD`) and 5c-1's Humba through
her own fixed shot, so `HELD` is a phase in use, not a dead value; the
merge above holds because each kind's phase is its own.

What the copies share is the same statements up to three things: where
the phase is kept (the local block's word 4 for jolly, maggie and pawno;
data block 0's word 4 for bill; the ids word's nine bits for cheato and
king jingaling), the pod owner's number (a code literal per kind) and the
framing row (the kind's ROM row) with the position. None of the statements between the
phase's read and its store can stop (the pod's and the dialog camera's
entry points take integers and pointers; no conversion), so the phase is
a value in and a value out (K5: read into a local, call, write back).

```rust
/// The phase of a kind's dialog shot [O2: the helpers switch on 0 to 3
/// and do nothing for the rest].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ShotPhase(pub i32);
impl ShotPhase {
    pub const IDLE: Self = Self(0);
    /// A node or fixed camera shot of the kind runs.
    pub const SHOT: Self = Self(1);
    /// The dialog camera frames the kind.
    pub const FRAMED: Self = Self(2);
    /// Read by the helpers like `SHOT` (focus) and like `FRAMED` (node
    /// shot); written by F-S4 with `after: HELD` (5c-3's Tiptup) and by
    /// 5c-1's Humba, by no kind of this group (P1-04).
    pub const HELD: Self = Self(3);
}
/// What differs between the copies (one `const` per kind).
#[derive(Clone, Copy, Debug)]
pub struct ShotParams { pub owner: PodOwner }

// Plan check 5c-5 (2026-12-22): the narrow services trait of 5-0 §3.5
// (erratum above, rule 19/19a), replacing the bundle `PodWorld +
// DialogCameraWorld + ActorWorld` (`DialogCameraWorld` is the pod's
// sub-camera trait, not the dialog camera's). The pod's facades (bound
// `PodWorld`) and the dialog camera's (bound `DialogCameraBounds`) do not
// fit in `ActorWorld`, so each callee is a method with the port item's
// name and signature (as `stop_n_swop.rs` and `signpost.rs` declare the
// dialog-camera ones); a user's own `<Family>Services` takes this trait
// as a supertrait. The method list is what the five helpers call.
pub trait DialogShotServices: ActorWorld {
    /// `camera::pod::main_enter_pod` (`capod_entrypoint_2`).
    fn main_enter_pod(&mut self, target: Option<MarkerId>, owner: PodOwner, flags: PodFlags) -> bool;
    /// `camera::pod::main_leave_pod` (`capod_entrypoint_3`).
    fn main_leave_pod(&mut self, keep_view: bool) -> i32;
    /// `camera::pod::main_start_node_camera` (`capod_entrypoint_6`).
    fn main_start_node_camera(&mut self, track: Option<MarkerId>, node: i32, flags: PodFlags) -> i32;
    /// `camera::pod::main_set_dialog_shot` (`capod_entrypoint_7`).
    fn main_set_dialog_shot(&mut self, shot: i32, variant: i32);
    /// `camera::pod::main_set_pod_camera_kind` (`capod_entrypoint_8`).
    fn main_set_pod_camera_kind(&mut self, kind: PodCameraKind);
    /// `camera::pod::main_start_fixed_camera` (`capod_entrypoint_20`).
    fn main_start_fixed_camera(&mut self, track: Option<MarkerId>, node: i32, flags: PodFlags) -> i32;
    /// `dialog::camera::dialog_camera_takes` (`gcdialogcamera_entrypoint_0`; bound `DialogCameraBounds`).
    fn dialog_camera_takes(&mut self, shot: Shot) -> bool;
    /// `dialog::camera::set_shot_scaled` (`gcdialogcamera_entrypoint_3`).
    fn set_shot_scaled(&mut self, framing: &[f32; 4], scale: f32);
    /// `dialog::camera::set_shot_position` (`gcdialogcamera_entrypoint_4`).
    fn set_shot_position(&mut self, position: &Vec3);
    /// `dialog::camera::set_shot_direction` (`gcdialogcamera_entrypoint_5`).
    fn set_shot_direction(&mut self, direction: &Vec3);
    /// `dialog::camera::place_at_player` (`gcdialogcamera_entrypoint_8`).
    fn place_at_player(&mut self);
}

/// F-S1. `80800E30_chjollyroger`, `80800AA8_chpawnbroker`,
/// `80800970_chmineprospector`, `80800CC0_chcheato`, `80800C18_chkingjinjo`.
pub fn end_shot<W: DialogShotServices>(world: &mut W, phase: ShotPhase) -> ShotPhase;
/// F-S2. `80800E6C_chjollyroger`, `80800AE4_chpawnbroker`,
/// `808009B0_chmineprospector`, `80800D08_chcheato`, `80800C60_chkingjinjo`.
pub fn frame_for_dialog<W: DialogShotServices>(world: &mut W, actor: ActorIndex,
    phase: ShotPhase, params: &ShotParams, framing: &[f32; 4],
    position: &Vec3, shot: Shot) -> ShotPhase;
/// F-S3. `80800F3C_chjollyroger`, `80800B88_chpawnbroker`,
/// `80800A64_chmineprospector`, `80800CFC_chkingjinjo`. `speaker`: the
/// marker the node shot follows; `None` the kind's own (P1-04; this
/// group's callers pass `None`, 5c-2's dad and Mrs Boggy and 5c-3's
/// Bovina pass theirs).
pub fn start_node_shot<W: DialogShotServices>(world: &mut W, actor: ActorIndex,
    phase: ShotPhase, params: &ShotParams, node: i32, flags: PodFlags,
    speaker: Option<MarkerId>) -> ShotPhase;
/// F-S4. `80800FBC_chjollyroger`. `after`: the phase stored once the
/// shot starts (P1-04; jolly passes `SHOT`, 5c-3's Tiptup `HELD`).
pub fn start_fixed_shot<W: DialogShotServices>(world: &mut W, actor: ActorIndex,
    phase: ShotPhase, params: &ShotParams, node: i32, flags: PodFlags,
    after: ShotPhase) -> ShotPhase;
/// F-S5. `80800DD8_chjollyroger`, `80800A50_chpawnbroker`,
/// `80800910_chmineprospector`, `80800C64_chcheato`,
/// `80800BBC_chkingjinjo`: whether the dialog camera takes the shot
/// (reply 2) and, if the kind is not framed yet, F-S2 with shot 2,
/// variant 1 (the caller passes F-S2's arguments through `frame`).
pub fn answer_dialog_shot<W: DialogShotServices>(world: &mut W, phase: ShotPhase,
    shot: Shot, frame: impl FnOnce(&mut W) -> ShotPhase) -> (i32, ShotPhase);
```

`position` is F-S2's argument because the copies differ there: jolly,
maggie, pawno and cheato pass the actor's position, bill the local
block's point, king jingaling a point his framing function picks. All
five kinds' copies merge (20 originals: jolly 5, pawno 4, bill 4, cheato
3, king jingaling 4). Decided for the other groups (P1-04): the copies of
the same shape call this helper (5c-2's alien dad and Mrs Boggy with the
`speaker`, 5c-3's Tiptup with `after`, Bovina's node shot, 5b-5's
Klungo's spiral); copies stay where the shape differs: Bottles' family's
focus (5c-3), the race camera (5c-8), Mingy's helpers (5b-5) and the
"heggy shape" (5c-4's heggy, 5c-9's saucer, 5c-10's Pot o' Gold and
trash can, 5c-11's Mr. Fit).

Each original keeps an entry point: a thin wrapper in its kind's module
(read the phase, call F-S*, write the phase) that carries the original's
`#[doc(alias)]`; the shared functions name the originals in prose only
(one alias per original).

Rejected: one options struct with a variant per kind (5-0 §6, R-lib: no
options that enumerate members); a phase passed as `&mut` into the actor
(the world is borrowed by the calls).

### 0.6 Demand of the group (R-up)

| Item | Original | Owner | Planned as | Units |
|---|---|---|---|---|
| D1 | lifecycle bit 19 | 4a's flag table (P1-17; wave-4 change: part A's work item) | `kind_latch_2()` / `set_kind_latch_2(bool)` (decided) | jolly, cheato, king jingaling's prop |
| D2 | ids bits 8..0 | 5-0 (P3-19) | `kind_value()` / `set_kind_value(u16)` | §0.3 |
| D3 | behaviour bit 30, presentation 23..20 | 4a's flag table | **on main** (plan check 5c-5): `BehaviourFlags::talk_latched()` / `set_talk_latched(bool)` (D-W5-8), `PresentationFlags::kind_index()` / `set_kind_index(u32)` (PS-1) | blackeye, kickball coach, blubber |
| D4 | components bit 30, presentation bit 13 | 4a's flag table | components bit 30 **on main** as `ComponentFlags::skips_frustum_test()` / `set_skips_frustum_test(bool)` (D-W5-8); presentation bit 13 has no single-bit accessor: dilberta's private view over `blink_state()`'s high bit, no core item (PC-5c5-4, D-W5-80); the kinds' private views | jolly, loggo, dilberta |
| D5 | the sujiggy entry points 8, 13, 14, 21 (2 is 4d L4's `WorldTable::row(world).cost`) | 5c-11 (`subsystems::minigame::jiggywiggy_challenge`, by the mapping) | **dropped** (P2-35, Q-5c5-7 settled by P3-14): no trait; master jiggywiggy calls 5c-11's free functions `start_challenge`, `challenge_result_pending`, `finish_challenge -> ChallengeOutcome`, `all_worlds_opened` directly (`master_jiggywiggy.md`) | master jiggywiggy |
| D6 | `func_800D2498` with the jiggy counters | 4b `UiWorld::show_counter` | as planned (no new demand) | master jiggywiggy |
| D7 | `CollectiblesWorld` (`D0A9C`, `D0B68`, `D0BD4`, `D1000`, `D0634`, `D119C`, `D1A04`, `D175C`, `D1824`, `D035C`) | 5a-5 | as 5a-5 names them (`collectibles.md`): `D0A9C` is `is_spawned`, `D0B68` `collected_state` (P1-24); `show_item`/`use_item` are `add_items(item, 0)` and `add_items(item, -1)` (P2-01) | all traders |
| D8 | progress flag 0 | `subsystems::progress` (P1-06) | **not on main** (plan check 5c-5, `PC_5c-5.md` §5 M1): one `GameFlag` constant for flag 0 in an `impl GameFlag` block (main's form; P1-06 named it `progress::FLAG_0`), its doc listing every reader, named `GameFlag::FLAG_0` (by position) and added by the first unit that lands (PC-5c5-8, D-W5-82); each kind's local alias by its use (P1-06; flag 0 is set: P3-02) | jolly, blackeye |

### 0.7 The group's questions

Q-5c5-1 to Q-5c5-5 are in §11 of this plan; the units continue the
numbers in their plans: Q-5c5-6 (`jrl_captains.md`), Q-5c5-7
(`master_jiggywiggy.md`), Q-5c5-8 (`bill_and_dilberta.md`), Q-5c5-9
(`stony_and_ssslumber.md`). The group report (end of this file) lists
all.

## 1. Summary

Jolly's inn in JRL: **Jolly Roger** (kind 0x360), the innkeeper who sells
a room for two doubloons and, after Maggie is rescued, has a jiggy for
the player; **Merry Maggie** (the TU's second kind), who waits in the big fish and
walks home on a path when the player notices her. 19 functions, plus the
group's helper `dialog_shot` (§0.5), which takes five of them as entries
of a shared form. The inn's door (kind 0x36A, four functions) is 5d-3's.

## 2. Contract (ids C)

Jolly's local block: the sound point (+0x18, a copy of the position) and
the shot phase (word 4, +0x28). Maggie's: the shot phase (word 4) only.
Jolly's data block 0 is `ItemExchange` (4a g3), data block 1 the
expression of both. "Phase" is F-S's `ShotPhase`. No row has a stop
point, a wrap or a random draw unless it says so.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chjollyroger_entrypoint_0`, `chjollyroger_entrypoint_1` | – | – | the descriptors (`jolly_roger_info`, `merry_maggie_info`) | – | the registry's rows | – |
| C2 | `func_80800024_chjollyroger` (jolly's update) | point, state, bit 19, components bit 30, block 0 | expression (block 1); unless flag 0 or a cutscene: `add_items(DOUBLOONS_ITEM, 0)` (the show form, P2-01); `update_expression`; animation 0x155 → look pause; point := position; `drawn_this_frame` and `place_shadow_at_bone(3, 1.5, point)` → `keep_out_of_cylinder(point, 250, 0, 80, 10)` (4d L9 F2; the mask as `KeepOutMask`). By state: 1 C7 (greeting texts, animation 2); 3 C7 (rescued texts, 5); none and the animation past 0.999: bit 19 set → clear; else flag 0xC3 and `chance(0.35)` → state 4, bit 19; 4 stopped → 3, else C7 (rescued, 6); then C6; 6 past 0.999 → 5; 7, 8: `model_centre`, `ItemExchange::update` → dialog 0x1004 and state 5 or 2 by flag 0xC0; 9 C6. Last: components bit 30 := animation ≠ 0x155 | the flag tested is flag 0: `progress::FLAG_0` through jolly's local alias `HIDE_DOUBLOON_COUNTER` (P1-06, D8); flag 0 is set by the demonstrations and others (P3-02), so both branches are reached | states 1..9, others | the random draw is `chance` (one draw only when 0xC3 is set) | – |
| C3 | `func_808002E8_chjollyroger` (first update) | state, block 0 | a cutscene → state 9; else flag 0xC0 → 4; `ItemExchange::init(DOUBLOON_MODEL, -1, 3)`, `set_count(2)` | the radius -1 is stored as `i16` (4a g3 C16) | – | – | – |
| C4 | `func_80800370_chjollyroger` (jolly's message hook) | state, `visible` | `SHOT_END`: shot 1 → `set_input_frozen_of(main, false)`; flags 0xC2 and 0x41 both clear → C13(3, 1), dialog 0x1002, reply 4; else C12, state 3, reply 4. Shot 3 → dialog 0x1043 or 0x1042 by 0xC0, reply 3; other shots reply 3. `DIALOG_ENDED` → C5. `DIALOG_AIM_YOURSELF` → `set_shot_scaled(jolly's framing, scale)`. `DIALOG_FRAME_SHOT` → C11 with the argument's halves (**the high half unsigned**). `ACTIVATED` → `acquire_expression(1, model 0x55)`, look limits (60, 20), range 1000. `DANCE` (0x6E, the jukebox's, P1-03) → `visible := argument == 0`. Others reply 0 | the shot's case 3 falls into the default (reply 3) [kept] | shots 1, 3, other | – | – |
| C5 | `func_80800624_chjollyroger` (dialog ended) | state, block 0 | 0x1002: answer > 0: fewer than 2 doubloons → 0x1005; the player is Banjo-Kazooie (0x201) → C14(13, 0), 0x1041; else 0x1225; answer ≤ 0 → 0x1003. 0x1041: `ItemExchange::begin`, state 8 or 7 by 0xC0. 0x1004: `send_to_actor_id(INN_DOOR, OPEN)`, C13(3, 16). Else by 0xC0: rescued texts' role 1: jiggy 0x24/1 not collected → freeze input, C13(1, 32), `spawn_collectible(jiggy, None, 1, None)`; role 1 (collected) and 2: flags 0xC2, 0x41 clear → 0x1002; else `set_dialog_camera(100, 0)`, `clear_dialog_choice`; then C12, state 3. Greeting texts: role 1 or 2 → as before; C12, state 1 | the dialog is the argument's high half, the answer its low half, both as `i16` (C4 splits them) | roles 0..3; the two branches' fall-through | – | – |
| C6 | `func_8080056C_chjollyroger` | point | `play_one_shot_at_any(point, sound row, times row)` | – | – | – | the result is dropped |
| C7 | `func_8080059C_chjollyroger` (approach) | `Content` rules' `animation` (state) | animation := the argument; `approach_by_form(position, rules, texts)`; a dialog → `role_of_dialog`; not `OTHER_FORM` → C13 (3, 0); true | – | dialog none, each role | the rules record is state | – |
| C8 | `func_80800930_chjollyroger` (maggie's update **and** alternative update) | latch, state | `keep_out_of_cylinder(position, 230, 0, 100, 10)`; expression update. 1: the player is Banjo-Kazooie and within 0x4B0 (noticeable) → state 2, C13(1, 0x220), a walk target 250 ahead along yaw + 20, the drone walk (`reset`, byte 1, arrival `forward_player_notice` with the marker, `walk_to(target, 250)`). 2: latch → C9. 4: `play_footsteps(actor, None)` [`func_80105230`, 5b-1's name], `follow_path_to_end` [`func_80105854`], `at_path_end` [`func_80105A5C`] (4b g2 F41, F45): set 0xC0, clear 0xC3, C12. 5: `approach_by_form(position, maggie's rules, maggie's texts)` | `func_8010CA74`'s radius is an integer | – | – | – |
| C9 | `func_80800CC4_chjollyroger` (greet) | state | `main_player`, transformation in 0x200 → dialog 0x1054, else 0xFFB (options 6); state 3 | K&R: the actor's marker and position through the array | – | – | – |
| C10 | `func_80800D28_chjollyroger` (maggie's dialog ended) | state | 0xFFB or 0x1054: state 4, `set_path_speed(350)` [`func_80105A9C`; K&R: the float passed as its bits, which the ABI delivers as the float], `set_snap_to_floor` [`func_80105BAC`, 4b g2 F50], `set_control_lock(main, 0)`, C13(4, 0x30); else state 5 | K&R | – | – | – |
| C11 | `func_80800DD8_chjollyroger` | phase | F-S5 | – | phase 2 and not | – | – |
| C12 | `func_80800E30_chjollyroger` | phase | F-S1 | the leave call passes a second argument it does not read [D] | – | – | – |
| C13 | `func_80800E6C_chjollyroger` | phase | F-S2 with jolly's or maggie's framing by `actor_id() == JOLLY_ROGER` | – | phases 0..3, other | – | – |
| C14 | `func_80800F3C_chjollyroger`, `func_80800FBC_chjollyroger` | phase | F-S3 with `speaker: None`, F-S4 with `after: SHOT` (P1-04) | the pod's extra fourth argument is not read [D] | phases 0..3 | – | – |
| C15 | `func_80800AEC_chjollyroger` (maggie's first update) | – | rescued := 0xC0 or a cutscene; map 0xED: not rescued → delete, else state 7 (cutscene) or 5; map 0xF8: rescued → delete | – | the two maps, another map | – | – |
| C16 | `func_80800BA0_chjollyroger` (maggie's message hook) | latch | `DIALOG_ENDED` → C10; `PLAYER_NOTICE` → latch, `set_control_lock_at(main, 1, position)`; `DIALOG_FRAME_SHOT` → C11 with the argument's halves (**the high half arithmetic**); `DIALOG_AIM_YOURSELF` → maggie's framing; `ACTIVATED` → expression with model 0x56 | the high half: jolly shifts unsigned, maggie signed [kept per hook] | arguments with bit 31 set | – | – |
| C17 | `func_80800DB8_chjollyroger` (on remove of both) | – | `release_expression(1)` | – | – | – | – |

Exceptions: none to O6/O7. O9: no stop points.

## 3. State (ids T)

- **T1 `JollyRogerContent`** (`Content::npc.jolly_roger`): `rules:
  ApproachRules` — the approach rules record that C7 writes (its
  `animation`) before each use; the loader sets its initial value from
  the ROM. Its symbol `D_80801448`, the written byte `D_80801456`.
- Tables (`JollyRogerData`, loaded by `bt_game`, read-only): jolly's
  greeting and rescued texts (`[FormDialog; 7]` each), maggie's rules
  (`ApproachRules`) and texts (`[FormDialog; 7]`), the two framings
  (`[f32; 4]`), jolly's sound row and its times (`SoundDesc`,
  `[f32; 3]` up to the end mark).

## 4. Types (ids T)

```rust
// jolly_roger.rs
/// T2. Jolly's local block (R-local; 0x20 bytes, the rest unread).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct JollyRogerLocal {
    /// The sound and deflection point (+0x18): the position, copied each frame.
    pub point: Vec3,
    pub unread_24: u32,
    /// +0x28.
    pub shot: ShotPhase,
}
impl KindState for JollyRogerLocal {}
/// T3. Maggie's local block: the phase at +0x28 (R-local; the words before it unread).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MerryMaggieLocal { pub unread_18: [u32; 4], pub shot: ShotPhase }
impl KindState for MerryMaggieLocal {}

pub mod states {   // jolly_roger::states (AnimationIndex)
    // GREETING 1, IDLE 3, LAUGHING 4, ROOM_SOLD 5, POINTING 6,
    // TAKING_DOUBLOONS 7, TAKING_DOUBLOONS_RESCUED 8, CUTSCENE 9
}
pub mod maggie_states {
    // WAITING 1, NOTICED 2, TALKING 3, WALKING_HOME 4, HOME 5, CUTSCENE 7
}
```

Catalogue: `JollyRogerLocal`, `MerryMaggieLocal`, `JollyRogerContent`,
`JollyRogerData`, `ShotPhase` (`actors::npc::jolly_roger::dialog_shot`), `ShotParams`.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chjollyroger_entrypoint_0` | `jolly_roger::jolly_roger_info<W>()` (with `jolly_roger_entry`) | ported | C1 | fixed |
| F2 | `chjollyroger_entrypoint_1` | `merry_maggie::merry_maggie_info<W>()` | ported | C1 | fixed |
| F3 | `80800024` | `jolly_roger::update` | ported | C2 | fixed |
| F4 | `808002E8` | `jolly_roger::first_update` | ported | C3 | fixed |
| F5 | `80800370` | `jolly_roger::on_message` | ported | C4 | fixed |
| F6 | `80800624` | `jolly_roger::dialog_ended(world, actor, dialog: i32, answer: i32)` | ported | C5 | fixed |
| F7 | `8080056C` | `jolly_roger::play_counter_sound` | ported | C6 | preferred |
| F8 | `8080059C` | `jolly_roger::approach_with_animation(world, actor, texts: TextSet, animation: u8) -> bool` | ported | C7 | preferred |
| F9 | `80800930` | `merry_maggie::update` | ported | C8 | fixed |
| F10 | `80800AEC` | `merry_maggie::first_update` | ported | C15 | fixed |
| F11 | `80800BA0` | `merry_maggie::on_message` | ported | C16 | fixed |
| F12 | `80800CC4` | `merry_maggie::greet` | ported | C9 | preferred |
| F13 | `80800D28` | `merry_maggie::dialog_ended` | ported | C10 | fixed |
| F14 | `80800DB8` | `jolly_roger::release_expression_on_remove` (both descriptors) | ported | C17 | fixed |
| F15 | `80800DD8` | `jolly_roger::answer_dialog_shot` → F-S5 | merged (§0.5) | C11 | fixed |
| F16 | `80800E30` | `jolly_roger::end_shot` → F-S1 | merged | C12 | fixed |
| F17 | `80800E6C` | `jolly_roger::frame_for_dialog` → F-S2 (picks the framing) | merged | C13 | fixed |
| F18 | `80800F3C` | `jolly_roger::start_node_shot` → F-S3 | merged | C14 | fixed |
| F19 | `80800FBC` | `jolly_roger::start_fixed_shot` → F-S4 | merged | C14 | fixed |

19 originals, 19 entry points; F15 to F19 are thin wrappers (read the
phase, call the shared function, write the phase) and carry the alias.
`TextSet` is `{ Greeting, Rescued }` (the two tables of C7's callers).

Bundles: `JollyRogerWorld`, `MerryMaggieWorld` over `ActorWorld`,
`ContentWorld`, `ProgressWorld`, `CutsceneWorld` (4d L2's
`ending_cutscene_runs` for `glcutDll_20`), `CollectiblesWorld`,
`PlayerWorld`, `DialogWorld`, `ApproachWorld`, `ExchangeWorld`,
`ExpressionWorld`, `ShadowWorld`, `DeflectWorld` (4d L9), `PathWorld`,
`DialogShotServices`, `EngineWorld`.

## 6. The cut

`jolly_roger.rs` (F1, F3 to F8, F14 to F19), `merry_maggie.rs` (F2, F9
to F13), `jolly_roger/dialog_shot.rs` (F-S1 to F-S5, §0.5; module
`jolly_roger::dialog_shot`, D-W5-80). Maggie calls jolly's
F14 to F19 (one TU's shared functions; the module of the first kind
holds them).

## 7. Idioms

- C2's tail: `set_skips_frustum_test(animation != LAUGH_ANIMATION)` through
  jolly's private view over 4a's neutral accessor (P1-17, Q-5c5-2).
- C4/C16's halves: `Shot { shot: argument & 0xFFFF, variant: ((argument
  as u32) >> 16) as i32 }` for jolly, `argument >> 16` for maggie.
- C5's switch with fall-through becomes two helpers (`offer_room`,
  `after_choice`) with the fall-through as a call; order of calls kept.

## 8. Names (ids N)

N1 `DOUBLOONS_ITEM` (0x4E), `DOUBLOON_MODEL` (0x4E4), `INN_DOOR`
(0x36A), `JOLLY_ROGER` (0x360), `LAUGH_ANIMATION` (0x155). N2 flags:
`MAGGIE_RESCUED` (0xC0; P2-27: one constant beside `GameFlag`, shared with 5d-3's jukebox, modules re-export it; **not on main**, `PC_5c-5.md` §5 M2: the first of this unit and the jukebox's to land adds it, the other imports it; PC-5c5-7, D-W5-82), `ROOM_TAKEN_ONCE` (0xC2; with 0x41 the other
form), `MAGGIE_AWAY` (0xC3); `HIDE_DOUBLOON_COUNTER`, jolly's alias of
`progress::FLAG_0` (P1-06). N3 pod owner `JOLLY_ROGER_SHOT` (0x10).

## 9. For the specification and the adapter

- The rules record is a `[[state]]` block at its symbol (written byte
  +0x0E); the tables are `[[rom]]`.
- C4 and C16: entries with arguments whose bit 31 is set (the shifts
  differ).
- C2: `Rng::chance` is a stub only reached with flag 0xC3.
- F15 to F19: one specification entry per original; the shared functions
  are compared through them (PORTING_GUIDE §6.7).

## 10. Considered and rejected

- Passing jolly's rules with the animation as a copy (no state): the
  written byte is observable as memory between calls (the record stays
  written).
- One hook for maggie's update and alternative update: they are the same
  function in two slots; one `fn` in both fields of the descriptor.
- `SET_HIDDEN` for 0x6E (the receiver's name): replaced by the jukebox's
  `DANCE` (P1-03).
- `SHOT_STEP` for 0x0E: replaced by the global `POD_NODE_REACHED` (P1-03).
- 0x0A as a constant of the receiver (`mr_patch::messages::…`, Q-5c5-4's
  recommendation): the sender's module declares it,
  `conga::messages::WALK_IN` (P1-01 rule 2).
- One `DIALOG_CLOSED` for all of 0x31: a module constant per sender
  (P1-03).
- The trait `JiggywiggyChallengeWorld` (D5): dropped for 5c-11's free
  functions (P2-35).

## 11. Open questions

- **Q-5c5-1** (against 5-0 §6): the hand-copied dialog-shot helpers as
  one R-param helper `actors::npc::jolly_roger::dialog_shot` (§0.5; path by D-W5-80) with the phase as
  a value, the pod owner and the framing as parameters. (a) as planned;
  (b) every kind keeps its copies (the shared parts as private helpers
  per module). Recommendation (a); the copies in other groups
  (`potogoldgame` 5c-10, `mayafarmer`) would call it. `ShotPhase::HELD`
  (3) is read but written by no kind of this group: kept as a value.
  **Answered (2026-12-12, P1-04):** (a), widened by two values: F-S3
  gains `speaker: Option<MarkerId>`, F-S4 gains `after: ShotPhase`, the
  phase-3 note is corrected (other groups write 3), and copies of
  another shape stay their kinds' own (§0.5).
- **Q-5c5-2**: components bit 30 (+0x94, the byte's bit 6), a constructor
  option by 4a's table, is written by jolly (each frame) and loggo (set on
  `STOOD_ON_TALK`, cleared each frame). A neutral accessor like P3-19's
  (recommended), or a name by the meaning the resource set-up gives it.
  **Answered (2026-12-12, P1-17):** a neutral accessor by position in
  4a's flag table, `skips_frustum_test()` / `set_skips_frustum_test(bool)`,
  which jolly and loggo wrap in private views (§0.3, D4).
- **Q-5c5-3**: presentation bit 13 (byte +0x7A, bit 5), read by
  dilberta's first update in GGM ("already placed"): owner and name.
  **Answered (2026-12-12, P1-17):** 4a's flag table owns it as the
  neutral accessor `presentation_bit_13()`; dilberta reads it through a
  private view (§0.3, D4).
- **Q-5c5-4**: messages without a name in the plans: 0x05 (pawno to his
  shop item: sold), 0x0A (conga to Mr. Patch, 5b-8: walk the player into
  the arena; 5b-2 calls the id `PROJECTILE_LANDED`, Q-5b2-1), 0x0D
  (ssslumber: move the held jiggy out), 0x0E (blubber: the pod's
  node-camera step), 0x20 (cheato: 4d L4's option event), 0x31 (master
  jiggywiggy, bill; sent by dilberta: the dialog closed), 0x57 (the
  dialog camera's shot request), 0x6E (jolly: hide). Provisional names
  as §0.4; the senders' owners name them (P2-18). For 0x0A the id means
  something else per receiver; recommended: a constant per receiver
  module (`mr_patch::messages::…`), not one global name.
  **Answered (2026-12-12, P1-01):** P1-03's table by P1-01's rule:
  `POD_NODE_REACHED` (0x0E) and `DIALOG_FRAME_SHOT` (0x57) global, 0x20 L4's
  `OPTION_EVENT`, 0x6E the jukebox's `DANCE`; module constants declared
  by the sender: `pawno::messages::SOLD`, `conga::messages::WALK_IN`
  (0x0A, imported by Mr. Patch), `dilberta::messages::DIALOG_CLOSED` and
  the glow's own 0x31 (5d-4's
  `jiggywiggy_world_open_effect::messages::DIALOG_CLOSED`), 0x0D by 5a-5's
  collectible registry (`Message::RELEASE_HELD`, the catalogue's name since plan check 5c-5) (§0.4).
- **Q-5c5-5**: C2 tests progress flag 0 before showing the doubloon
  counter. Flag 0 is a literal of the C; whether flag 0 is ever set (if
  not, the counter shows always outside cutscenes) is a question for the
  progress owner (4b), not a change.
  **Settled (2026-12-12, P3-02):** answered by 5c-9: flag 0 is set (the
  demonstrations, Hoop Hurry, the Zubbas' nest), so the counter is hidden
  then; the flag is `progress::FLAG_0` with jolly's alias (P1-06, C2, D8).

Points of the plan check 5c-5 (`claude-workspace/wave5/coord/plancheck/PC_5c-5.md` §6):

- **PC-5c5-1**: the helper's path `actors::npc::dialog_shot` lies directly
  under the family prefix. Recommendation: `actors::npc::jolly_roger::dialog_shot`.
  **Answered (provisional, D-W5-80, 2026-12-22):** `actors::npc::jolly_roger::dialog_shot` (placement rule, as
  D-W5-76's `mr_patch::boss_shot`); applied in the heading, §0.5 and here.
- **PC-5c5-2**: 5b-5's spiral wraps F-S1 as `end_shot -> bool` (its
  original returns whether a shot ran), F-S1 returns `ShotPhase`.
  Recommendation: no API change. **Answered (provisional, D-W5-80, 2026-12-22):** F-S1 keeps `ShotPhase`; the
  spiral's wrapper answers `phase != ShotPhase::IDLE` (5b-5's plan notes it).
- **PC-5c5-3**: 0x05 as `pawno::messages::SOLD` beside the catalogue's
  `TARGET_DETONATE`. Recommendation: keep the module constant (meanings
  differ). **Answered (provisional, D-W5-81, 2026-12-22):** kept; its doc names the shared id (for the author with
  D-W5-65, D-W5-73).
- **PC-5c5-4**: presentation bit 13 has no single-bit accessor on main.
  Recommendation: a private view over `blink_state()`'s high bit.
  **Answered (provisional, D-W5-80, 2026-12-22):** as recommended (§0.3, D4; `bill_and_dilberta.md` C19).
- **PC-5c5-5 to PC-5c5-8**: `MR_PATCH_BEATEN` (Conga), `start_dialog` with
  `Option<&Vec3>` (madame grunty, 5b-5 U5), 0x6E `DANCE` and flag 0xC0
  (with 5d-3's jukebox), flag 0's constant. Recommendation: the first
  unit to land adds each; flag 0 as `GameFlag::FLAG_0`. **Answered (provisional, D-W5-82, 2026-12-22):** whichever
  unit lands first adds each item, the later ones import it (D-W5-78).
- **PC-5c5-9**: master jiggywiggy and 5d-4's glow (same TU) need each
  other (`say`; the glow's `DIALOG_CLOSED`). Recommendation: a stub module.
  **Answered (provisional, D-W5-82, 2026-12-22):** the first of the two units adds
  `jiggywiggy_world_open_effect` with only `messages::DIALOG_CLOSED`; the
  other imports it or fills the module (`master_jiggywiggy.md` §2).

## 12. Checks

- [x] every function of the unit has a row and an F id (19)
- [x] stop points: none (O9 not needed)
- [x] raw values and wraps named (the two shifts, flag 0)
- [x] state named (the rules record) with its initial value from the ROM
- [x] no values of initialised data, no quoted C
- [x] declarations in the scratch crate (`src/npc/jolly_roger.rs`,
      `dialog_shot.rs`); `cargo check` passed (group report)

## Group report

Group planner 5c-5 (talkers and traders), 2026-11-21. **Done**: all 248
functions of the 18 TUs are planned in 11 unit plans; nothing deferred,
nothing dropped, no scope left. The scratch crate
`workers/p5/g5c5` (stand-ins plus one module per mapping target) passes
`cargo check` with every unit (last run after the final edits: exit 0).
No test, gate or other build was run (brief).

### Per unit

| Unit (plan) | Planned | Merged | Split | Deferred | Dropped | O6/O7 exceptions | O9 stop points | Compiled |
|---|---|---|---|---|---|---|---|---|
| `jolly_roger.md` | 19 | 5 (F15..F19 thin wrappers over `dialog_shot`) | 0 | 0 | 0 | none | none | yes |
| `pawno.md` | 23 | 4 (F11..F14 wrappers) | 0 | 0 | 0 | none | C8 | yes |
| `jrl_captains.md` | 22 | 0 | 0 | 0 | 0 | none | C9, C10, C18, C19, C20 | yes |
| `cheato.md` | 21 | 3 (shot wrappers) | 0 | 0 | 0 | none | none | yes |
| `king_jingaling.md` | 17 | 4 (shot wrappers) | 0 | 0 | 0 | none | none | yes |
| `master_jiggywiggy.md` | 14 | 0 | 0 | 0 | 0 | none | C11 | yes |
| `bill_and_dilberta.md` | 37 | 6 (Bill's 4 shot wrappers; Dilberta's two idle-sound functions into one item) | 0 | 0 | 0 | none | C27 | yes |
| `mayahem_hosts.md` | 32 | 0 | 0 | 0 | 0 | none | C7, C30 | yes |
| `stony_and_ssslumber.md` | 23 | 0 | 0 | 0 | 0 | none | none | yes |
| `madame_grunty.md` | 15 | 0 | 0 | 0 | 0 | none (an unused pure computation in C10 may be left out, §6.7) | none | yes |
| `small_talkers.md` | 25 | 0 | 0 | 0 | 0 | none | none | yes |
| **Sum** | **248** | 22 | 0 | 0 | 0 | | | |

"Merged" counts originals whose body is shared: each keeps a thin
wrapper with its alias (`dialog_shot`, Q-5c5-1) or one item holds two
originals (Dilberta's sounds).

Open questions per unit (one line each):

- `jolly_roger`: Q-5c5-1 (the shared dialog-shot helper against 5-0 §6),
  Q-5c5-2 (components bit 30), Q-5c5-4 (message names), Q-5c5-5 (is
  progress flag 0 ever set).
- `pawno`: supports Q-5a5-1; adds 0x05 to Q-5c5-4.
- `jrl_captains`: Q-5c5-6 (the sign of `add_items` with 2 and −1); adds
  0x0E to Q-5c5-4; supports Q-5a5-1.
- `cheato`: adds 0x20 to Q-5c5-4.
- `king_jingaling`: none new.
- `master_jiggywiggy`: Q-5c5-7 (5c-11's `su/jiggy.c` entry points, D5);
  0x31 in Q-5c5-4.
- `bill_and_dilberta`: Q-5c5-3 (presentation bit 13), Q-5c5-8 (the
  prison Dilberta's getter is mapped to 5d-2); 0x31 from Dilberta in
  Q-5c5-4.
- `mayahem_hosts`: none new.
- `stony_and_ssslumber`: Q-5c5-9 (the jiggy's local words written by
  Ssslumber); the marker's bit 13 is 5a-2's Q-5a2-8; Q-5a5-1.
- `madame_grunty`: none new.
- `small_talkers`: none new; 0x0A (Conga to Mr. Patch) added to Q-5c5-4;
  Loggo's components bit 30 is Q-5c5-2.

All nine are answered or settled (2026-12-12): Q-5c5-1 P1-04, Q-5c5-2
and Q-5c5-3 P1-17, Q-5c5-4 P1-01 (with P1-03's table), Q-5c5-5 P3-02,
Q-5c5-6 P2-01, Q-5c5-7 P3-14 (P2-35), Q-5c5-8 P3-03 (P4-05), Q-5c5-9
P2-17; the decisions stand in each unit's §11 and body. The coordinator
items below are settled by these entries.

What could not be checked (per unit; behaviour is not run in planning):

- all units: the callees' Rust names and signatures come from the
  owners' plans and the port snapshot (several are planned, not ported);
  the scratch crate checks shapes against stand-ins only.
- `jolly_roger`: whether flag 0 is ever set (Q-5c5-5).
- `jrl_captains`: the sign of `func_800D175C` (Q-5c5-6).
- `cheato`: the meaning of 4d L4's message 0x20.
- `master_jiggywiggy`: the semantics of 5c-11's entry points (D5).
- `bill_and_dilberta`, `stony_and_ssslumber`: the meaning of the two
  unnamed bits (Q-5c5-3, Q-5a2-8).
- `stony_and_ssslumber`: the base of 4a's `first_passed` index against
  the C's hit number (the C tests its parity; §9 of that plan).
- `madame_grunty`: `func_800F4924`'s meaning (4c's interface says
  "change health by", 4b g4's stand-in "set health"; the plan takes the
  owner's, 4c). The calls without arguments ([D], C11, C12) were checked
  against the compiled original (oracle ELF disassembly, nothing
  quoted).
- `small_talkers`: what message 0x0A means to Mr. Patch beyond his
  handler (5b-8 has no plan yet); the name of attack kind 0xB.

### Group

- **Shared types and helpers**: `actors::npc::jolly_roger::dialog_shot` (`ShotPhase`,
  `ShotParams`, the shared functions F-S1..F-S5; jolly, maggie, pawno,
  bill, cheato, king jingaling; Q-5c5-1). Approach records written by the
  code are `Content::npc` state (jolly's rules, pawno's rules, Stony's
  and Conga's records); every TU's tables are `<Module>Data` in
  `Content::npc`. The kit's `ItemExchange` (4a g3) for the traders;
  5c-6's `SubGame` for Dilberta in prison and the gold horde official
  (observation in Q-5c5-1, no merge).
- **Questions against the interface plan (5-0)**: Q-5c5-1 (5-0 §6 counts
  these NPCs as no family; this group plans one shared helper),
  Q-5c5-2 and Q-5c5-3 (two bits without an owner or accessor; P3-19
  style recommended), Q-5c5-4 (provisional message names: 0x05, 0x0A,
  0x0D, 0x0E, 0x20, 0x31, 0x57, 0x6E), D1..D3 (P3-19's neutral
  accessors with planned names `kind_latch_2`, `kind_value`,
  `talk_latched`, `kind_presentation_field`). Q-5c5-8 is a mapping
  question (coordinator, with 5d-2).
- **Questions to other groups**: Q-5c5-6 and Q-5c5-9 to 5a-5; Q-5c5-7 to
  5c-11; supports Q-5a5-1 and Q-5a5-2 (5a-5), Q-5a2-8 (5a-2), Q-5b2-1
  and Q-5b2-3 (5b-2). Q-5c5-5 to 4b (progress).
- **The cut** (§0.1): 11 units, 23 modules (`jolly_roger`,
  `merry_maggie`, `dialog_shot`, `pawno` with `shop_item` and `prop`,
  `captain_blackeye`, `captain_blubber`, `cheato`, `king_jingaling` with
  `throne_room_prop`, `master_jiggywiggy`, `bullion_bill`, `dilberta`,
  `gold_horde_official`, `stadium_guard`, `kickball_coach`, `stony`,
  `ssslumber`, `madame_grunty`, `conga`, `loggo`, `squits`), 248
  functions, about 7,100 lines of C. The shared TUs' other parts stay
  with their owners: the inn door (5d-3), the glow (5d-4), the code lock
  (5d-2), the tent door (5a-1), Loggo's breakable (5a-3).
- **Plan files** (`claude-workspace/wave5/plans/5c-5/`): `jolly_roger.md`
  (with §0 and this report), `pawno.md`, `jrl_captains.md`, `cheato.md`,
  `king_jingaling.md`, `master_jiggywiggy.md`, `bill_and_dilberta.md`,
  `mayahem_hosts.md`, `stony_and_ssslumber.md`, `madame_grunty.md`,
  `small_talkers.md`.
- **§3 documents read in full**: the three briefs, the stage F record,
  5-0's interface plan, QUESTIONS_W4_W5, ARCHITECTURE (§4.3, §4.12,
  §4.14 and the decision log), PORTING_GUIDE §3, §6–§8 and the cited
  RULES, VERIFICATION §3–§4, REVIEW_CRITERIA §4–§5; 5a-1's `door.md`,
  `ice_key_vault_door.md`; 5a-5's `collectibles.md`; 4a g3's
  `talk_control.md` (§1–§5); 5b-2's `minjo.md` §0; all 18 TUs.
- **Scope not done**: none.

### For the coordinator

1. Q-5c5-8: decide the mapping of `chprisonbits_entrypoint_4` (move to
   `dilberta`, recommended) and tell 5d-2.
2. Forward Q-5c5-6 and Q-5c5-9 to 5a-5, Q-5c5-7 to 5c-11, Q-5c5-5 to 4b,
   the 0x0A note (Q-5c5-4) to 5b-8 when it plans Mr. Patch.
3. Q-5c5-1..4 and D1..D3 to the author / 5-0 with the other groups'
   P3-19 items.
