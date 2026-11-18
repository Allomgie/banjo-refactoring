# Plan: `player::states::drone` and six of its modes (from `bs/drone.c`, `bs/drone/{look,fired,suckunder,waitbabykaz,falldie,jump}.c`, decomp `dd255b2`)

## Progress note (group S1)

- **Cut (fixed for the group, §6 of each plan):**

| # | Unit (plan) | Modules | Fns | C lines |
|---|---|---|---|---|
| 1 | `drone.md` | `states::drone` (root) and `::look`, `::fired`, `::suck_under`, `::wait_clockwork_kazooie`, `::fall_die`, `::jump` | 33 | 368 |
| 2 | `drone_walks.md` | `states::drone::{goto, bitten, slide, bubbled}` | 41 | 529 |
| 3 | `drone_transform.md` | `states::drone::{transform, vanish}` | 30 | 442 |
| 4 | `rest.md` | `states::rest` | 28 | 301 |
| 5 | `die.md` | `states::die` (`ba/sudie.c`, `bs/die.c`), `states::choke_die`, `states::crash_out` | 36 | 486 |
| 6 | `walk.md` | `states::walk` | 29 | 531 |
| 7 | `stand.md` | `states::{stand, turn, twirl}` | 25 | 502 |
| 8 | `jump.md` | `states::{jump, splat, ow, rebound}` | 35 | 589 |
| 9 | `ledge_hang.md` | `states::ledge_hang` | 40 | 495 |
| 10 | `climb.md` | `states::climb` | 19 | 224 |
| 11 | `state_hook.md` | `player::states` (root): `state_hook` | new | – |

  316 functions (`g4d.py parts`; function lines 4,467 of 5,975 file lines). `CALLEES.md`
  (this directory) maps every callee outside the group to its Rust item; the unit plans cite it.
- **Read in full:** the C of all 28 TU parts (K&R definitions read raw, `cf.py` skips them),
  the mapping entries of all 28 (`m4c.py`), the getter rows of `core2/1E76360.c`.
- **§3 documents read as §3 names them:** the stage F record in full (§0 to §11; A1 to A7,
  I19, §4 for the planners, Q-F1 to Q-F17, the author's decisions) and D-27; the 4d interface
  plan in full (§1 to §12, the S1 rows of §5.2, §5.4, §5.5 closely; whole read completed
  2026-11-17 after the coordinator's follow-up, plans rechecked against it); 4c interface (§3.2, §5, §6.4, §7, §9,
  §11) and 4c-3 `machine.md`, `drone.md`, `answers.md`, `form_data.md`, `timers.md`,
  `helpers.md`, 4c-4 `movement_physics.md`, `collision*.md`, the 4c-2/-5/-6 rows CALLEES cites;
  PORTING_GUIDE §3, §6.1 to §6.8, §7, §8; ARCHITECTURE §4.2, §4.13, D-1 to D-27; VERIFICATION
  §3, §4 and "Overlay entries"; REVIEW_CRITERIA §4, §5; RULES R-1.10, R-2.3, R-4.3 to R-4.11,
  R-5.1, R-7.4; QUESTIONS_W4_W5 (Q-4d-1 to Q-4d-12); L6 `bounce.md` (the ROM-table form), L1 `first_person.md`, L8 `warps.md`, 4b-1 `scene_map.md`; 4c-2 `input.md`, `conditions.md`, `common.md`, `vitals.md`, `lifecycle.md` (C2, for `state_hook.md`), 4c-4 `movement_ground.md`, `movement_pose.md`, 4c-5 `animation.md`, `face.md`, `sounds.md`, 4c-6 `first_person.md` (the rows CALLEES cites).
- **Done:** `CALLEES.md`; units 1 (`drone`), 2 (`drone_walks`), 3 (`drone_transform`), 4 (`rest`), 5 (`die`),
  6 (`walk`), 7 (`stand`), 8 (`jump`), 9 (`ledge_hang`), 10 (`climb`), 11 (`state_hook`): plans and declarations, `cargo check` passes. Questions so far
  Q-4dS1-1 to Q-4dS1-13; T11 (`StateTables`) added for stand, ledge, climb.
- **Order (coordinator 2026-11-17: the shared states others call first):** `rest`, `die`,
  `walk`, `jump` (splat's `land_hard`, `jump_scratch_word`), `stand` (`stand_next_state`),
  then `drone_walks`, `drone_transform`, `ledge_hang`, `climb`, `state_hook`; declarations in
  `workers/p4d/s1/src` per unit, `cargo check` after each.
- **Next:** nothing: the group's scope is done (2026-11-17); the final report follows.
- **Answers applied (2026-11-18):** Q-4dS1-1 (P1-01: further overlays, §9 of every unit),
  -2 (P2-118), -3 and -10 (P3-26), -4 and -5 (P1-04), -6 (P1-07: `slip_requested`), -7 (P3-01),
  -8 (P1-05: `HAS_PECKED`), -9 (P1-03), -11 (P2-18), -12 (P2-145: the O5 statement in
  `climb.md` C1), -13 (P3-03); Q-4d-3's fallback in `state_hook.md` void (runner I21); Q-4d-7's
  evidence checked against the C (`drone_transform.md` §3). Open: none.
- L1, L2, L4, L7 are written now (coordinator, 2026-11-17): calls into them are planned
  against their plans.

## 0. For the whole group

### 0.1 Types and names the units share

| Id | Item | Where declared | Fixed |
|---|---|---|---|
| T1 | `DroneScratch(pub [u8; 0xC])`: `Player::drone_scratch`, +0x190 to +0x19B, replacing 4c's `unknown_190` (L1; 4c §3.2 gives it to the first toucher; only drone modes touch it: every `+0x190`..`+0x198` access of `src/` was read, the three other hits are other structs [A]). [O3: goto, fall-die, jump, dragged and slide keep different widths in the same bytes and a change of mode leaves them.] Byte order big-endian, as the original's memory, so the adapter copies the twelve bytes. Each mode reads it only through its get/set views, declared in its module | `states::drone` | fixed (storage), preferred (form) |
| T2 | `DroneModeEntry`: the mode table as an enum, `#[repr(u8)]`, the discriminant the original's row index | `states::drone` | fixed (R-4.3, 4d §4.1) |
| T3 | `DroneModesBounds`: one bundle for the root and all twelve modes (one family: `states::drone` and `states::drone::…`, R-states): `PlayersState + StateMachineWorld + PlayerStatesWorld + PlayerWorld + PartyWorld + AppearanceWorld + PlayerEffectsWorld + AbilitiesWorld + CameraWorld + PlayerInputWorld + TransitWorld + ActorWorld` (the last two for the goto's warp lock and the bubble's message) | `states::drone` | fixed (form) |
| T4 | `StepTimerId::DEATH` (9): the death's time | 4c-3's block, named by S1 (§7) | fixed |
| T5 | `PlayerFlagId::REST_FIRST_PERSON_LOOK` (0x18) | 4c's block, named by S1 (§7) | fixed |
| T6 | `PlayerFlagId::TRANSFORMING` (0x1B; the transform mode sets and clears it, 4c-2's `movement_class` reads it) and `TWIRLING` (0x29; the twirl sets and clears it, 4c's `1E68670` reads it): S1 decides on them, so S1 names them (4c §7) | 4c's block | preferred (names) |
| T7 | `Drone::bubble_struggle: f32` (+0x40), `Drone::bubble_duration: f32` (+0x44), replacing 4c-3's `unknown_40` (L1; only `bs/drone/bubbled.c` touches them) | 4c-3's `Drone` | fixed (L1), preferred (names) |
| T8 | Thin hooks of the family for 4c's default answers: `drone_answer_interrupt` (`func_80099B94`), `drone_answer_interrupt_later` (`func_80099AA8`) | `states::drone` | fixed (4d §4.1) |
| T9 | State-local step timers: each family declares its own module-private `const` for the timers 0, 1 and 10 by meaning (`SUCK_TIME`, `SLIDE_JUMP_LOCK`, `CHOKE_TIME` …); only 9 is shared | each family | preferred |
| T10 | `PlayerStatesWorld` additions (R-up, found by S1): `enter_rest_with(player, face_target: bool)`, `update_rest_with(player, face_target: bool) -> bool` (ledge's calls of `_bsrest_entrypoint_15`, `_19` with 0); `choose_walk_animation(player, speed: f32)` (`_bswalk_entrypoint_22`, 4c-3 `machine.md`'s demand) | 4d §5.2 (by this plan) | fixed (signatures) |
| T11 | `StateTables`: the S1 overlays' initialised tables, read from the ROM at run time (D-11, R-1.10; no values in the code): `stand: StandTables` (the two fidget sequences, `stand.md`), `sparkles: DroneSparkleScripts` (the particle scripts of the transform and vanish modes, `drone_transform.md`), `ledge: LedgeTables` (`ledge_hang.md`), `climb_sounds` (`climb.md`); beside them the other families' fields: S3's `tread_animations: TreadAnimations` (`s3/swim.md` T1), S4's `solo: SoloStateTables` (`s4/kazooie.md` T3), S5's `first_person: FirstPersonTables` (`s5/first_person.md` T9); held by the player states' root data and reached through `StateTablesWorld::state_tables(&self) -> &StateTables` (Q-4dS1-9, P1-03); loaded by `bt_game`'s loader | `actors::player::states` (root) | fixed (ROM content and holder, P1-03) |
| T13 | `StateClass` constants `LEDGE_CLASS` (2) and `CLIMB_CLASS` (0xA): the classes whose sessions S1's ledge and climb families run (`previous_is` / `next_is`, `state_class`); S1 names them (4c §7: the decider names) | 4c-3's `StateClass` | preferred (names) |

Interrupt codes S1 answers and 4c-3 has no name for (S1 names them, 4c §7; constants in 4c-3's
block): 0x70 `BUBBLE_POPPED`, 0x7B `BUBBLE_STRUGGLE`, 0x8F `END_WALK` (preferred). 0x87,
which the clockwork's wait forwards, is answered by T2: `CODE_87` until T2 names it.

### 0.2 The ten rows of the state table without a getter

`state_hook.md` §2 answers them: only 0x5A has a home in 4c (`PlayerStateId::REMOVED`, set by
4c-1's free); 0, 0x0B, 0x52, 0xD3, 0xD4, 0xD5, 0xE2, 0xE3 and the terminator have none.

### 0.3 Group questions (the units cite them)

- **Q-4dS1-1 (against 4d §9 and VERIFICATION "Overlay entries"): the runner loads one
  overlay.** Every overlay links at 0x80800000 and the runner loads the resident image plus
  one overlay (`image.rs`, `OVERLAY_BASE`); I14 resolves only that overlay's loader stubs. 122
  of S1's 316 functions call another overlay's function by its loader stub: 4c's `ba/timer`,
  `ba/data`, `ba/drone`, `ba/movegoto`, `ba/bounce`, `ba/fpctrl`, `ba/dust`, `ba/packctrl`
  (levels 1 to 3, which 4c §9 runs "for real under `allow`"), and S1's own calls between
  families (`ba/sudie`, `bs/rest`, `bs/walk`) and from the drone's root to its modes. In the
  Rust code a level-1 to 3 call is a direct call that cannot be logged as a stub, so the
  original side cannot run it and the port side cannot stub it. Blocks: the oracle of those
  122 functions, F1 to F4 here. Options: (a) a runner feature: load further overlays and
  relocate them as the game's loader does (the ELF has the relocations); (b) route every call
  into another overlay through a world method (one stub each; about 60 new methods of 4c's
  blocks, against 4c's R-player); (c) test those functions by unit tests only. Recommended:
  (a), it is the runner's gap and the design should not bend around it (brief §7). Calls are
  planned by R-states and 4c's levels.
  **Answered (2026-11-18, P1-01):** (a); the runner's step I20 loads further overlays at
  addresses of their own and resolves their loader stubs, so the 122 functions are tested by
  the oracle with their cross-overlay callees run for real (each unit's §9 names the overlays).
- **Q-4dS1-2 (against 4d §4.3, T13 and T16): the drone's and the vanish's memory names.**
  Reading `bs/drone/xform.c`: +0x32 is the phase that runs (stored on entering a phase, the
  update switches on it), not the next one; the placeholders +0x0C, +0x14, +0x1C, +0x30 are
  the spiral's speed, the sparkles' start size, the spiral's switch and the transformation
  the mode changes to (`wanted_transformation`). +0x2C is the height at the start
  (`Position::y`, read back through `set_y`): the interface's `start_height` stands (corrected
  2026-11-17; an earlier note here called it a yaw). `bs/drone/vanish.c`: +0x08, +0x0C, +0x10
  are the sparkles' time, speed and step countdown, +0x18 the phase; +0x14 is touched by
  nobody. Options: (a) rename `next_phase` → `phase`, name the placeholders `spiral_speed`,
  `sparkle_size`, `spiral_active: bool` (O1), `target_transformation`; `VanishMemory`
  `sparkle_time`, `sparkle_speed`, `sparkle_countdown`, `phase: VanishPhase`, +0x14 no field
  (O10); (b) keep `next_phase`. Recommended (a); L1 obliges the toucher to name the
  placeholders either way. Applied (a) in `drone_transform.md`.
  **Answered (2026-11-18, P2-118):** (a), S1's names: `phase`, `spiral_speed`, `sparkle_size`,
  `spiral_active`, `target_transformation`, and `VanishMemory`'s `sparkle_time`,
  `sparkle_speed`, `sparkle_countdown`, `phase: VanishPhase`, no field for +0x14.
- **Q-4dS1-3 (O5): `_bsdronelook_entrypoint_2`'s domain.** Its callers (`ba/egg/aim`,
  `ba/fpctrl`) pass a pitch the first person computes, any `f32`. No narrowing: the
  specification covers NaN and both infinities. Recorded for the author's list only; nothing
  to decide unless a narrowing is wanted.
  **Settled (2026-11-18, P3-26):** a note for the author's list; the pitch is not narrowed
  and the specification covers every `f32`.
- **Q-4dS1-9 (against 4d §4 and 4c-2 Q-4c2-6): where the S1 overlays' tables live.** `bs/stand.c`, `bs/drone/xform.c`, `bs/drone/vanish.c`, `bs/ledge.c` and `bs/climb.c` hold initialised byte, halfword and particle-script tables in their overlays' data (T11). Options: (a) one `StateTables` per world, loaded from the ROM with the player states (the root `actors::player::states` owns it, `StateTablesWorld` reads it); (b) each family loads its own at its first use. Recommended (a): the overlay data is constant and the oracle reads the same bytes; (b) adds a load order the original does not have.
  **Answered (2026-11-18, P1-03):** (a); one `StateTables` block owned by the root
  `actors::player::states`, loaded by `bt_game`'s loader, read through `StateTablesWorld`,
  one field per family (S1's `stand`, `sparkles`, `ledge`, `climb_sounds` beside S3's, S4's
  and S5's).
- The per-unit questions are `Q-4dS1-4` onward, in the units.

## 1. Summary

The drone state is the state every family enters when the game drives the player (walk to a
point, look, be sucked under, transformed, bitten, dragged, slide, jump, be fired, bubbled,
wait for the clockwork Kazooie, fall to death). `bs/drone.c` is a dispatcher: its four hooks
look the running drone request up in a sixteen-row table and call that mode's hook. This unit
plans the dispatcher with the table as `DroneModeEntry` plus a `match`, and the six small
modes. The modes are not states: no row of the state table, no getter.

## 2. Contract (C1 …)

| Id | Original | Reads / writes | Calls (in order) | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_bsdrone` (4 callers, the root's hooks) | the drone's mode | `Drone::mode` [D: called without arguments, a0 holds the player] | none | the row index as `s32` | none | every mode byte 0 to 0xFF | the player in a0 | – |
| C2 | `bsdrone_entrypoint_0` to `_3` (wrapped by 33 families through `PlayerStatesWorld`) | drone block | `Drone::take_request` (enter only); C1; the mode's hook through the table | a call through the NULL entries of row 5 (enter, update, exit): the console jumps to 0 | – | none | every mode | – | – |
| C3 | look `_0` exit, `_1` enter, `_2` pitch clamp, `_3` update, `_4` interrupt | animation, modes, physics, first-person block; `_2` none | CALLEES rows of `ba/fpctrl`, `func_800A4E94`/`4EC8`; `_3`: `set_state` | none | `_2` returns the float | none | `_2`: any `f32` (Q-4dS1-3) | – | – |
| C4 | fired `_0` exit, `_1` enter, `_2` interrupt, `_3` update | animation, knockback, yaw | `end_knockback` [D: no arguments], `start_knockback(2)`, `Yaw::set_ideal`, `apply_ideal`, `play_voice_with_volume` by transformation; `_3`: `knockback_landed`, `set_state(falling_state)` | none (the yaw's normalisation stops only on NaN) | – | none | transformations 0 to 0x13 | – | – |
| C5 | suck-under `_0` exit, `_1` enter, `_2` interrupt, `_3` update, `func_80800000` pull | timer 10, physics' velocity, keep position | `_3`: `count_down(10)` then `get(10)`, the pull or `set_velocity(None)` | none | – | none | timer 10 any `f32` | – | – |
| C6 | clockwork wait `_0` exit (empty), `_1` enter, `_2` interrupt, `_3` update | – | `_2`: `answer_interrupt`, `Players::slot_of(CLOCKWORK_KAZOOIE)`, `send_interrupt(CODE_87)` to it, `set_reply(2)`; `_3`: `set_state` | none | the slot's -1 test [O4: one test] | none | every interrupt code | the clockwork's slot | – |
| C7 | fall-die `_0` exit, `_1` enter, `_2` interrupt, `_3` update, `func_80800000` set stage | `drone_scratch` word 0 (stage) | `_1`: `announce_death`, the animation controller, modes, collision mode, `play_death_music`, `set_state_camera(5)`, `WorldBoundsCheck::set_enabled(0)`, shadow off, stage 0 then 1; `func_80800000`: `trigger_death` [D: no arguments] **before** the store; `_3`: `track_is_playing(death_track)` | none | the stage word [O2: `FallStage(i32)`] | none | stages 0 to 2 written; the update's switch has no default | word 0 of the scratch | – |
| C8 | drone jump `_0` step hook, `_1` exit, `_2` enter, `_3` interrupt, `_4` update | `drone_scratch` words 0, 1 (the animation's start and end); goto block | `_2`: `jump_profile` into words 0 and 1, `play_loop_starting_at`, modes, position, distance and yaw to `Drone::destination`, the goto set-up, `start_goto`, keep position 1; `_0`: `remap_clamped`, `set_animation_timer`, `distance_left` [D], `sin_degrees` | none | – | none | progress 0 to 1 from 4c-4 | the pointer to the step's position (4c-4's hook) | – |

C2: the NULL entries of row 5 panic with a message unique per script (author's rule: a call
through NULL faults on this console); interrupt's NULL is the original's own test, so `None` →
nothing. Glitch candidate: no request function of 4c-3 produces mode 5 [A: 4c-3 `drone.md`
F14's thirteen requests, read].

## 3. State

| What | Class | Becomes |
|---|---|---|
| `D_80800180_bsdrone` (16 rows, linker aliases `…184` to `…190`) | function-pointer table | `DroneModeEntry` + `drone_mode_hook` (T2) |
| player +0x190 to +0x19B | game state, shared by modes | `Player::drone_scratch` (T1) |
| everything else | 4c's blocks | – |

## 4. Types

```rust
/// T2. A row of the mode table. `of` gives `Goto` for every mode the table lacks, as the original's index 0.
#[repr(u8)]
pub enum DroneModeEntry { Goto, Look, SuckUnder, Transform, Unused5, Vanish, Bitten, Dragged,
    Slide, Jump, Fired, Bubbled, BubbledAgain, WaitForClockwork, FallToDeath }
/// T1. +0x190 to +0x19B of the player, big-endian as the original's memory [O3].
pub struct DroneScratch(pub [u8; 0xC]);
/// T12. The fall-to-death mode's stage (word 0 of the scratch) [O2: the update's switch tests 1 and 2 only].
pub struct FallStage(pub i32); // START 0, FALLING 1, DEAD 2
```

Catalogue (`mapping/types.toml`): `DroneModeEntry` ← `D_80800180_bsdrone` rows;
`DroneScratch` ← player +0x190; `FallStage` ← player +0x190 in `bs/drone/falldie.c`.

## 5. Functions (F …)

| Id | Original(s) | Rust item | Kind | C | f/p |
|---|---|---|---|---|---|
| F1 | `func_80800000_bsdrone` | `DroneModeEntry::of(mode: DroneMode) -> DroneModeEntry` | ported (the entry point: the adapter reads the mode) | C1 | fixed |
| F2 | `bsdrone_entrypoint_0`, `_1`, `_2`, `_3` | `drone_enter`, `drone_update`, `drone_exit`, `drone_interrupt` | ported; `PlayerStatesWorld`'s four drone methods forward to them | C2 | fixed |
| F3 | – (the table) | `drone_mode_hook<W>(entry, script) -> Option<StateHook<W>>` | new, unit test only | C2 | fixed |
| F4 | `func_80099B94` entry; `bsdronelook_entrypoint_4`, `bsdronebubbled_entrypoint_6` | `drone_answer_interrupt` | thin hook, merged duplicates (§6.7: identical bodies) | C3 | preferred (merge) |
| F5 | `func_80099AA8` entry; `bsdronefired_entrypoint_2`, `bsdronejump_entrypoint_3`, `bsdronebitten_entrypoint_2`, `_8` | `drone_answer_interrupt_later` | thin hook, merged duplicates | C4 | preferred |
| F6 | `bsdronejump_entrypoint_1`, `bsdronesuckunder_entrypoint_0` | `drone_release_position` (keep position 0) | merged duplicates | C5, C8 | preferred |
| F7 | `bsdronewaitbabykaz_entrypoint_0`, `bsdronebubbled_entrypoint_4`, `_7` | `drone_do_nothing` | merged empty hooks | C6 | preferred |
| F8 | look `_1`, `_3`, `_0` | `drone_look_enter`, `_update`, `_exit` | ported | C3 | fixed |
| F9 | `bsdronelook_entrypoint_2` | `clamp_look_pitch(pitch: f32) -> f32` (`PlayerStatesWorld::clamp_look_pitch` forwards) | ported, pure | C3 | fixed |
| F10 | fired `_1`, `_3`, `_0` | `drone_fired_enter`, `_update`, `_exit` | ported | C4 | fixed |
| F11 | suck-under `_1`, `_3`, `_2`, `func_80800000` | `drone_suck_under_enter`, `_update`, `_interrupt`, `pull_under` | ported | C5 | fixed |
| F12 | clockwork wait `_1`, `_3`, `_2` | `drone_wait_clockwork_enter`, `_update`, `_interrupt` | ported | C6 | fixed |
| F13 | fall-die `_1`, `_3`, `_0`, `_2`, `func_80800000` | `drone_fall_die_enter`, `_update`, `_exit`, `_interrupt`, `set_fall_stage(world, player, FallStage)` | ported | C7 | fixed |
| F14 | drone jump `_2`, `_4`, `_0` | `drone_jump_enter`, `_update`, `drone_jump_arc` (a `GotoStepHook<W>`) | ported | C8 | fixed |

33 functions: 31 ported or merged into F1 to F14, none deferred or dropped. Every hook has the
signature `fn(&mut W, PlayerSlot)` with `W: DroneModesBounds`; `drone_jump_arc` is
`fn(&mut W, PlayerSlot, &mut Vec3, f32)` (4c-4's `GotoStepHook`, O6 exception: the goto passes
its own position, D7). The scratch views: `fall_stage`/`set_fall_stage_word`,
`jump_animation_range`/`set_jump_animation_range` (words 0 and 1 as `f32`).

## 6. The cut

One file per mapping module: `states/drone.rs` (F1 to F7, T1 to T3), `drone/look.rs`,
`fired.rs`, `suck_under.rs`, `wait_clockwork_kazooie.rs`, `fall_die.rs`, `jump.rs`. No function
over 40 lines. The root calls the modes' hooks directly (same family, R-states; R-leaf: the
root's owner says so; Q-4dS1-1).

## 7. Idioms

- `drone_enter` takes the request before the look-up, as the original; the four hooks look the
  entry up each time (no cached entry: the request can change between frames).
- Clockwork wait's interrupt: three answers in a `match` over named codes; the 0x6B arm answers
  and ends, the HALT and three control codes answer nothing, the rest default-answers.
- Fall-die's update: stage `FALLING` asks the music, `DEAD` and others do nothing (two arms and
  a `_ =>` that names "every other stage: nothing, as the original's switch").
- `set_fall_stage` calls `trigger_death` before it stores, as the original (O7).
- `_badata_entrypoint_8` writes two floats straight into the player's +0x190, +0x194: in Rust
  `jump_profile` returns them and `set_jump_animation_range` stores both (O6; no stop between).

## 8. Names (N …)

N1 mode hooks `drone_<mode>_<script>` (`drone_look_enter`, `drone_fall_die_update`): unique
across the module tree. N2 `pull_under`, `set_fall_stage`, `drone_jump_arc`,
`drone_release_position`, `drone_do_nothing`. N3 vocabulary: **mode** (a row of the drone
table), **request** (4c's word for the mode wanted), **entry** (`DroneModeEntry`).

## 9. For the specification and the adapter

- One specification file per TU, overlay named. Specials: C1 every mode 0 to 0xF, 0x10, 0xFF;
  C2 row 5 for each script (enter/update/exit stop at address 0: the O9 case; interrupt does
  nothing); C3 `_2` at 180 and its neighbours, 292 and its neighbours, -65, 70, NaN, ±inf;
  transformations of the look's list and the others; first-person mode 3 and 2; C4 each
  transformation of the voice switch and one other; C5 timer 10 at 0, one delta above it; C6
  every listed code, 0x6B, 0x15, one other, the clockwork present and absent; C7 stage 1 with
  the track playing and stopped, stage 2, stages 0 and 3; interrupt 0x91 and one other; C8
  distance 100, 5000 and outside; arrived and not.
- Stubs (level 4, one each): `set_state`, `trigger_death`, `announce_death` (other family),
  `answer_interrupt*`, `send_interrupt`, `track_is_playing`, the camera's, `play_death_music`.
  Levels 1 to 3 run for real (Q-4dS1-1, P1-01): the specification names the callee overlays
  besides its own in `overlays` (runner I20; here `badrone`, `bafpctrl`, `badata`, `bamovegoto`
  and the modes' own `bsdrone*` overlays for C2's calls) and allows them with
  `"<overlay>:*"`; the relocated callees run for real, a pointer into them is compared as a
  reference. C2's NULL rows stay the O9 case.
- Adapter: the twelve scratch bytes as they are; the drone block from +0x54.
- Unit tests: `drone_mode_hook` names the expected hook for every entry and script.

## 10. Considered and rejected

- An enum with payload per mode for +0x190: rejected by O3 (a mode change keeps the bytes).
- `Option<DroneModeEntry>` for unlisted modes: the original maps them to goto (row 0); one
  behaviour.
- Calling the modes through `PlayerStatesWorld` (Q-4dS1-1 (b), one stub per cross-overlay
  call: `run_drone_mode`, and `die.md`'s `start_death_timed`, `in_deep_water_while_dying`):
  rejected by P1-01 (the runner loads further overlays).
- Skipping the NULL rows of mode 5 in Rust: the original faults; author's rule.

## 11. Open questions

Q-4dS1-1, -2, -3 (§0.3, each answered there). **Q-4dS1-4:** names T6, T7 and the three
interrupt codes are proposals to 4c-3 (the block owner declares them); assumed as written.
**Answered (2026-11-18, P1-04):** accepted as provisional (P) names; they go into 4c-3's
`StateId` / `InterruptId` and `PlayerFlagId` blocks with S1's first ported unit.

## 12. Checks

All of brief §10 ticked: every function once (33); stop points and wraps filled; bands in §9;
no table pointer (the drone block is a field); O2/O3/O4 cited; O6 exceptions named
(`drone_jump_arc`); no duplicate type (grep of `workers/p4c/*/src`, `workers/p4d/*/src`); no
function over 80 lines; no values of `D_80800180`. Declarations compile (`src/drone.rs`). Not
checked: whether any caller reaches mode 5 at run time (glitch candidate, C2).
