# Plan: world::environments::grunty_industries::tannoy (from ch/mrtannoy.c, decomp FORK)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Progress note (group 5d-1).** Cut: U1 `tannoy` (this plan, with the
> group's shared sections §0), U2 `electromagnet`, U3 `wall_crushers` (+
> `conveyor_belt`), U4 `quality_control` (+ `quality_control_sparks`), U5
> `lamps` (+ `fans`, `smoke`), U6 `toxic_pools` (+ `trash_compactor`), U7
> `cloud_cuckooland` (`lake`, `rainbow`; the jelly castle is 5a-2's).
> Read in full: all 15 TUs of the group (166 functions); the mapping
> entries; the planner brief, the common and the group brief; 5-0 (§3 to
> §8, the answers); 5a-1 `door.md`, `lobby_door.md`; 5a-2 `switch.md`,
> `switch_sets.md`, `mumbo_pad.md` (the parts named); 5d-4
> `isle_o_hags.md` (Q-5d4-2, Q-5d4-3); 5c-10 `twinkly_packing.md` (Q-5c10-13);
> 4d L5 `mumbo_magic.md` (the table, §1, §7); the documents of the brief's
> §3. Done (2026-12-12): U1 to U7, plans and declarations;
> `cargo check` of `workers/p5/g5d1` clean; the group report (§13).
> Nothing left in scope.
> Answers applied (2026-12-12): Q-5d1-1 to Q-5d1-5 (P1-07, P1-03,
> P1-16, P2-16, P1-10), P1-01/P1-02 (the message names), P1-17 (the L1
> demands), P1-21 with P4-08 (`OffsetField`, `ScaleAlpha`), P4-04 (the
> stand-ins' owners), P1-24; `cargo check` of `g5d1`: see
> `wave5/APPLY_A.md`. Open: none.

## 0. The group's shared sections

### 0.1 The cut into units (preferred)

| Unit | Plan | Modules | TUs | Functions | Lines of C |
|---|---|---|---|---:|---:|
| U1 | `tannoy.md` | `grunty_industries::tannoy` | `mrtannoy.c` | 1 | 11 |
| U2 | `electromagnet.md` | `grunty_industries::electromagnet` | `factory/magnet.c` | 30 | 1,158 |
| U3 | `wall_crushers.md` | `grunty_industries::wall_crushers`, `::conveyor_belt` | `factory/empspell.c`, `factory/trashbelt.c` | 22 | 1,090 |
| U4 | `quality_control.md` | `grunty_industries::quality_control`, `::quality_control_sparks` | `toxicroombits.c`, `toxicroomprops.c`, `factory/sparkroom.c` | 39 | 1,273 |
| U5 | `lamps.md` | `grunty_industries::lamps`, `::fans`, `::smoke` | `factory/light.c`, `factory/prop.c`, `factory/smoke.c` | 26 | 808 |
| U6 | `toxic_pools.md` | `grunty_industries::toxic_pools`, `::trash_compactor` | `factory/toxicpools.c`, `trashcompactor.c` | 25 | 773 |
| U7 | `cloud_cuckooland.md` | `cloud_cuckooland::lake`, `::rainbow` | `fantasy/lakebits.c`, `rainbow.c` | 21 | 752 |
| – | (5a-2 `small_triggers.md` F22, F23) | `interactables::crash_mat` (N-6, Q-5-8) | `jellycastle.c` | 2 | 52 |

Why: U3 holds both belts (the vertex-instance set they share, F-B1);
U4 is one room (flags 0x1BD, 0xA04, 0x1BC, cutscene 0x41); U5 the
room-less machinery; U6 the two GI rooms with a switch of the library
and a door; U7 the other world. The tannoy is its own module (5-0 §5.2).

### 0.2 Conventions of all units (fixed unless marked)

- **Kinds** as 5-0 K1 to K7: `kind!` entries per getter (`<kind>_entry`,
  `<kind>_info`), hooks generic over one bundle per module (K3), R-reach
  (K4): the kit and the framework direct, spawns through
  `FrameworkWorld`, other core modules through their service traits.
  Hooks follow K5 (read into locals, call, write back in a short borrow;
  look the actor up again after a send, a spawn, a delete).
- **State numbers** are `AnimationIndex` constants in a `<kind>_state`
  module per kind [O2]; a `match` over them ends in an arm that does
  nothing, as the C's `switch` without `default`.
- **Integers kept in float fields** (Q-5-4, T26): the electromagnet's
  and the spark room's loop handles in the top byte of `target_yaw` or
  `target_pitch` are read and written through `word_of` /
  `float_of_word` with a byte view per kind (`loop_handle_in_target_yaw`),
  never as a float.
- **Neutral views** (5d-4's names): lifecycle bit 20 `kind_latch`, bit
  19 `kind_latch_2` (P1-17's name; was `kind_flag_19`), bit 16 `visible`; +0x6C bits 8..0 `kind_value`;
  behaviour bits 15..7 the variant; +0x7C bit 12 `frame_flag`; +0x78
  bits 31..24 the environment zone (4a N21). **New (L1 demand):**
  activity +0x7C bit 15 (the lamp's set-up latch, U5) and +0x79 bits 7..4
  (the belt's spawn countdown, U4): neutral accessors `activity_bit_15`,
  `presentation_nibble` on stage F's words; the kinds name their views
  (both in P1-17's merged list; wave-4 change: work item W-3).
- **Messages** (P1-01, P1-03): the owners' names (5d-4 §0.2, 5a-2);
  0x0E is the global `POD_NODE_REACHED` (was `SHOT_STEP`), 0x49 4a
  group 2's `MAP_LOADED` (P1-02; was `CUTSCENE_STEP`), 0x9F
  `PARTY_DEFEATED` (was `SHOT_CANCELLED`: its sender is the player's
  death, `ba/sudie.c`, the same sender), 0x2A `RESOURCES_RELEASED` as
  is, 0x07 5a-2's `switch::messages::SWITCH_PRESSED`; this group's
  module constants (rule 2, this group the defining plan):
  `grunty_industries::messages::{SET_POWER (0x0A), PRODUCT_RESULT
  (0x34), POWER_DOWN (0x4F)}`, `cloud_cuckooland::messages::
  START_DRAINING` (0x36) and the lake's own 0x0C
  `lake::messages::POD_SHOT_STEP` (P) (not 5a-2's `DEFER_QUERY`).
- **Timer expiry hooks** (APPLY_DECISIONS #15): `FACTORY_MAGNET` (6) and
  `FACTORY_EMP_SPELL` (7), declared in U2 and U3; the hooks take only
  `world` (5a-1's `waterfall_timer_expired`).
- **The Mumbo effect** (4d L5, R-object): the kind keeps `MagicEffect` in
  data block 0 (`KindBlock`), takes it out per call and stores it back;
  `create_magic_effect` / `free_magic_effect` work on the block (U2, U3).
- **Vertex kernels** (`_glid_entrypoint_0` with an overlay callback) are
  `LeafKernel` variants run by `run_leaf_kernel`, joining 5d-4's Q-5d4-3:
  this group adds `ScaleAlpha` (U5 lamp, U5 fan), `SetYellowOffsetY` (U7
  lake), `FadeAlongX` (U7 rainbow), `OffsetField` (U6 valve: 5b-4's
  variant; was `OffsetY`, P4-08). As planned (P1-21: callbacks that need
  only values read before the call). P4-08: `ScaleAlpha` (the fans) and
  5a-4's `FanBladeAlpha` (a `MeshVisitor`) may be one callback; the
  porter checks it and keeps one form, on G3's side by what it reads.
- **ROM content** (R-1.10): every particle script, sound script, point
  and colour of initialised data is a field of the module's
  `<Module>Data` (K6); overlay data the code writes is content state
  (U3's bolt points, U4's flash centre).

### 0.3 Shared items

- F1 `tannoy::announce` (this plan), called by U2, U3, U4, U6 and by
  5a-1, 5a-2, 5a-4, 5b-2, 5c-9, 5c-10.
- F-B1 `conveyor_belt::BeltSegments<const N>` (U3), used by U3 twice.
- `TimerExpiry` constants (U2, U3); messages (§0.2, P1-03).

## 1. Summary

The tannoy's jingle: one free function that plays the chime and asks
the cutscene subsystem to play a lower second voice of the same sound a
moment later. No state, no kind. Fourteen GI TUs call it before a
Mr. Tannoy dialog.

## 2. Contract (ids C…)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chmrtannoy_entrypoint_0` (13 TUs, about 30 calls; no argument) | – | `SoundWorld::play_with_pitch_and_volume` (`func_800C3FC0`), then `CutsceneWorld::play_sound_later` (`func_800C9BB4`) | none in F1 (the callee converts its value to thousandths; with the literal the conversion cannot stop) | the literals as code | none | – | – | – |

## 3. State

None.

## 4. Types

`TannoyWorld` (K3 bundle, blanket impl): `SoundWorld + CutsceneWorld`
[fixed: P1-07; 5-0 §5.2 changes].

## 5. Functions

| Id | Original | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chmrtannoy_entrypoint_0` | `pub fn announce<W: TannoyWorld>(world: &mut W)` | pub fn | C1 | fixed (5-0 §5.2: path, name, `world` only; the bound `TannoyWorld`, P1-07) |

## 6. The cut

One file `grunty_industries/tannoy.rs`.

## 7. Idioms

None.

## 8. Names

N1 `announce` (5-0); N2 `TannoyWorld`.

## 9. For the specification and the adapter

Two stubs in order, their arguments logged (`i32, f32, i32`;
`f32, i32, f32, i32`); nothing else. The specification of F1 has no
inputs.

## 10. Considered and rejected

- **A `const` sound-cue pair** (the mapping's note): the literals are
  code, the two calls are the function.
- **Keeping `TimerWorld`** (5-0): the callee is not `subsystems::timers`
  but 4b-4's cutscene module (`func_800C9BB4`, F128's method form).
- **5a-2's `CrusherWalls` made public for U3** (Q-5d1-4 (a), the
  planner's recommendation): against P2-16; the owner gives access
  functions and the type stays private.
- **Skipping the depot fan's volume call on other maps** (Q-5d1-5 (a),
  the planner's recommendation): against P1-10; the placement is the
  evidence, and outside it the port stops.

## 11. Open questions

- **Q-5d1-1 (against 5-0 §5.2; touches Q-5c10-13).** 5-0 fixes
  `announce<W: SoundWorld + TimerWorld>`. The delayed voice is
  `func_800C9BB4`, which 4b-4 plans in `subsystems::cutscene` as the R-up
  method `CutsceneWorld::play_sound_later` (the free function F128 takes
  `EngineWorld + SoundWorld`). Blocks F1's bound and every caller's
  bundle. Options: (a) the bound `SoundWorld + CutsceneWorld`, as the
  bundle `TannoyWorld`; callers keep `announce(world)` and name
  `TannoyWorld` (or `CutsceneWorld`) in their bundles; (b) keep 5-0's
  `TimerWorld` and have `TimerWorld` re-export the method. Recommendation
  (a); the call `announce(world)` and the path stay as 5-0 and Q-5c10-13
  ask. Planned as (a).
  **Answered (2026-12-12, P1-07):** (a): the bound `SoundWorld +
  CutsceneWorld` as the bundle `TannoyWorld`; the call and the path stay;
  5-0 §5.2 changes and the callers' bundles name `TannoyWorld`.
- **Q-5d1-2 (message names; joins Q-5a2-5 and 5d-4 §0.2).** Numbers the
  group's kinds receive or send that no plan names, with working names
  by use: 0x0A `SET_POWER` (argument on/off: lamps, the magnet's spark;
  **5a-2 calls 0x0A `MUMBO_CAST`**: one number, two uses, a neutral name
  is needed), 0x0E `SHOT_STEP` (a step of a pod shot, U4), 0x2A
  `RESOURCES_RELEASED` (U3, U4's spark room), 0x34 `PRODUCT_RESULT`
  (U4), 0x36 `START_DRAINING` (U7), 0x4F `POWER_DOWN` (U2, U5), 0x9F
  `SHOT_CANCELLED` (U6). 0x0C is 5a-2's `DEFER_QUERY`; the lake uses it as
  a pod shot's step (U7): the same question. Recommendation: the
  coordinator merges the lists; the plans use the working names.
  **Answered (2026-12-12, P1-03):** by P1-01's rule: 0x0A, 0x34, 0x4F,
  0x36 are this group's module constants (`SET_POWER`, `PRODUCT_RESULT`,
  `POWER_DOWN` in `grunty_industries::messages`, `START_DRAINING` in
  `cloud_cuckooland::messages`); 0x0E the global `POD_NODE_REACHED`; 0x2A
  `RESOURCES_RELEASED`; 0x9F `PARTY_DEFEATED` (sender the player's death,
  `ba/sudie.c`); 0x0C the lake's module constant `POD_SHOT_STEP` (P)
  (§0.2).
- **Q-5d1-3 (against 5a-2 F23, joins Q-5d4-2 and Q-5a2-3).** The trash
  compactor's switch (U6) is a `LinkedSwitch` member except that its
  press arm does not call the library (as the HFP bridge's switch).
  Options as Q-5d4-2: (a) a field `library_on_press: bool`; (b) own hooks.
  Recommendation (a); planned as (b) until 5a-2 adds the field. The spark
  room's light switch (U4) and the toxic water switch (U6) do more than
  N-3 allows: N-2 members with hooks of their own.
  **Answered (2026-12-12, P1-16):** (a): the compactor's switch is a
  `LinkedSwitch` with `library_on_press: false` (5a-2 T4, F23); the
  light switch and the toxic water switch stay N-2 members with hooks of
  their own.
- **Q-5d1-4 (against 5a-2 `switch_sets.md` T2).** The EMP controller (U3)
  reads and writes the wall crushers' `CrusherWalls::blend` (local word 7)
  and sets their state numbers (R-other). Options: (a) 5a-2 makes
  `CrusherWalls` and a `crusher_state` module `pub` and U3 uses them;
  (b) an accessor pair on 5a-2's module (`crusher_blend`, `set_crusher_blend`).
  Recommendation (a), provisional.
  **Answered (2026-12-12, P2-16):** against the planner: (b): 5a-2's
  module gives `crusher_blend`, `set_crusher_blend` and
  `set_crusher_state`; `CrusherWalls` stays private (§10).
- **Q-5d1-5 (behaviour, [G]).** The depot fan's volume (U5 `fans`, C18)
  is set only on maps 0x10F and 0x110; on any other map the C passes an
  uninitialised local to `set_default_volume`. The kind is placed only
  on those two maps as far as the mapping shows. Options: (a) the port
  skips the volume call on other maps and a DEVIATIONS row records it;
  (b) a panic (unreachable). Recommendation (a), provisional; the
  specification draws only the two maps.
  **Answered (2026-12-12, P1-10):** against the planner: the placement
  walk of the ROM first (as Q-5a1-14); when it confirms the fan only on
  0x10F and 0x110, a panic with a unique message and a DEVIATIONS row
  marked as a glitch candidate; were it placed elsewhere, a fixed value
  with a DEVIATIONS row (`lamps.md` C18, §9; §10).

Addendum to Q-5d1-3: the compactor switch's press arm returns no value
(a [D] reply left in a register); under (a) or (b) the port returns the
library's "handled" value, recorded in DEVIATIONS. (Applied with P1-16:
5a-2's F23 replies 1 on that arm; the row is in `toxic_pools.md` §9.)

## 12. Checks

- [x] 1 function, 1 F id; stop points and wraps filled.
- [x] No type duplicated (grep: `services.rs` stand-ins, 4b-4's `play_sound_later`).
- [x] Declarations compile (`src/environments/grunty_industries/tannoy.rs`).
- [ ] Not checked: 4b-4's final signature of `play_sound_later` (the
      stand-in follows its plan's F128 order: delay, sound, value, extra).

## 13. Group report

**Status: done.** 164 of the group's 166 functions planned in seven
units. The jelly castle's 2 functions are 5a-2's (`small_triggers.md` F22 and F23).
Declarations for all units compile in `workers/p5/g5d1`: `cargo check` is
clean. Plans in `claude-workspace/wave5/plans/5d-1/`.

### Per unit

| Unit | Plan | C lines | Plan lines | Planned | Merged | Split / new helpers | Deferred / dropped | O6 / O7 exceptions | Questions | Compiled | Not checked |
|---|---|---:|---:|---:|---|---|---|---|---|---|---|
| U1 | `tannoy.md` | 11 | 185 (with §0, §13) | 1 | – | – | – | none | Q-5d1-1, -2, -3, -4, -5 (all group questions are kept here) | yes | 4b-4's final `play_sound_later` signature |
| U2 | `electromagnet.md` | 1158 | 193 | 30 | – | `with_effect` (idiom); views F28 | – | none | uses 1, 2 | yes | the ROM tables' row counts |
| U3 | `wall_crushers.md` | 1090 | 196 | 22 | the two belts' segment arms → F-B1 `BeltSegments<N>` | F9a `corner_spark` (4 repeated blocks, O7 checked), `arm_after_dialog`, `crushers` | – | none | uses 2, 4 | yes | which C view of the bolt word the step uses (assembly) |
| U4 | `quality_control.md` | 1273 | 206 | 39 | – | `update_zap`; views F-v1, F-v2 | – | none | uses 2, 3 | yes | implicit float-to-int stores; `paces` row count |
| U5 | `lamps.md` | 808 | 143 | 26 | F10 + F20 may merge into one `scale_alpha` (preferred, the porter decides) | `alarm` | – | none (C7's out-array is returned: O6 applied) | Q-5d1-5; uses 2 | yes | whether the two kernels are bit-identical |
| U6 | `toxic_pools.md` | 773 | 141 | 25 | – | `catch_late_entry`, `move_slab`; views F-v | – | none | uses 2, 3 | yes | implicit stores in the press update |
| U7 | `cloud_cuckooland.md` | 752 | 143 | 21 | – | `height_at` (three repeated conversions, O7) | – | none | uses 2 | yes | that `lakebits` (the `fantasy` overlay) belongs to Cloud Cuckooland only |

U2 and U3 run to about a sixth of their C, not a tenth. The extra length is
their contract tables, which have 27 and 22 rows. U1 is long because it
carries §0.

### For the group

- **Cut, modules (all `world::environments`):**
  - `grunty_industries::{tannoy, electromagnet, wall_crushers, conveyor_belt, quality_control, quality_control_sparks, lamps, fans, smoke, toxic_pools, trash_compactor}`
  - `cloud_cuckooland::{lake, rainbow}` (a new directory module)
  - Functions and lines per unit: §0.1.
- **Shared items:**
  - F1 `announce` (bound `TannoyWorld`, Q-5d1-1).
  - F-B1 `conveyor_belt::BeltSegments<const N>` (U3 trash belt, U3 EMP corridor).
  - `TimerExpiry` 6 and 7 (`FACTORY_MAGNET`, `FACTORY_EMP_SPELL`), per APPLY_DECISIONS #15.
  - The group's message names (Q-5d1-2).
  - New `LeafKernel` variants: `ScaleAlpha`, `SetYellowOffsetY`, `FadeAlongX`, `OffsetField` (5b-4's, was `OffsetY`, P4-08).
- **Questions against the interface plan and other groups** (all answered 2026-12-12, §11):
  - Q-5d1-1: 5-0 §5.2's `TimerWorld` bound; touches Q-5c10-13 and every caller in 5a-1, 5a-2, 5a-4, 5b-2, 5c-9, 5c-10.
  - Q-5d1-2: message names; the 0x0A clash with 5a-2's `MUMBO_CAST`.
  - Q-5d1-3: the 5a-2 `LinkedSwitch` field, joining Q-5d4-2.
  - Q-5d1-4: 5a-2's `CrusherWalls` made public.
  - Q-5d1-5 is behaviour only.
- **L1 demands on 4a's neutral views:**
  - `activity_bit_15` (the lamp latch);
  - `presentation_nibble` (+0x79 bits 7..4, the QC belt's countdown).
- **DEMAND stand-ins the porters need named by their owners**, all in `src/standin_5d1.rs` (P4-04: the coordinator names each owner, the owner's name wins at port time; work item W-20):
  - `VertexInstanceWorld` (bt_render instances)
  - `SplineRef` / `spline_at`
  - `electric_zap` (5c)
  - `push_out_of_volume`, `floor_height -> Option<f32>`, `hold_for_cutscene` (4c)
  - the kit names (finds, markers, fade, deflect, rain, bubbles)
- **Documents read in full:** the list in the progress note at the top of this plan.
- **Not done:** nothing in scope. Not done by rule: no gate and no test run.
