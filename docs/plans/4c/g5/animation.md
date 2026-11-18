# Plan: `actors::player::appearance::animation` (`core2/baanim.c`; decomp `dd255b2`)

> **PROGRESS NOTE (group 4c-5; a resumed run starts here)**
>
> - **Answers applied (2026-11-18):** P1-09, P1-11, P1-13, P2-03 to P2-05,
>   P2-14, P2-71 to P2-73, P2-91 to P2-94, P2-97, P3-01, P3-25, P4-04,
>   P4-06 (`wave4/APPLY_B.md` §1); the crate follows (`cargo check` clean).
>   Then APPLY_DECISIONS #14 (`draw_model`: 4b's `offset` row holds until
>   the plan check reads the call; row of §0.3, Q-4c5-6, `backpack.md` C6,
>   the crate's `up.rs`). Open: none of the group's questions.
> - **State (2026-11-17, second pass):** all eleven unit plans written and
>   checked against the planner brief's §3 reading (below); the
>   declarations compile (`workers/p4c/g5`, `cargo check` clean). Nothing
>   of the scope is open.
> - **Second pass (the coordinator's follow-up):** §0.4 added (the
>   group's fixed rules for the specifications); stop points re-checked
>   against `PORTING_GUIDE` §6.1 and the callees' guards (the remaps of
>   `bt_core::math::scalar` guard an empty range: C4/C5 here, `footsteps`
>   C2, `pose` C10 and `effect_actors` C9 have no stop point); NULL reads
>   worded as stops of the console with a narrowed domain (Q-4c-9), not as
>   DEVIATIONS rows; O9 cited only for O6/O7/O8 exceptions; the deferred
>   calls on 4a group 2's `DeferredWorld` (`DeferredHook` with words), the
>   draw hooks on 4a group 3's `DrawHook`, the message hook on stage F's
>   `MessageHook`, the sounds on 4a group 1's `SoundWorld` plus
>   `SoundWorldAdditions`; `Footsteps` without `W`. Questions: Q-4c5-18
>   new; Q-4c5-14, -16, -17 withdrawn; Q-4c5-1 and -13 reworded.
> - **Cut** (359 functions; §0.1): `animation` (this file), `model`,
>   `model_draw`, `face`, `pose`, `backpack`, `invisibility`, `sounds`,
>   `footsteps`, `breath_and_dust`, `effect_actors`.
> - **Read in full:** the planner brief, both group briefs; 4c's
>   `INTERFACE.md` (the whole document, in the second pass); stage F's
>   record (`STAGE_F_RECORD.md`); `ARCHITECTURE.md`; `RULES.md`;
>   `PORTING_GUIDE` §3 and §6–§8 (with the parts read in the first pass);
>   `VERIFICATION` §3 and §4; `REVIEW_CRITERIA` §4 and §5 — each in the
>   sections the planner brief's §3 names. Of the 4a plans: group 1's
>   world traits (`SoundWorld`, `GfxWorld`, `ParticleWorld`, T-W7, T-W8),
>   group 2's deferred calls, group 3's `ActorInfo::draw`
>   (`g3/damage_targets.md`). Group 3's `machine.md` (the model of form),
>   group 2's `handover.md` N2 and `input.md` F19 (the rumble). **C read in full:** every function of
>   the group's 22 TUs (lists: `workers/p4c/g5/scripts/compact.txt`); the
>   callees outside the group by their heads, the short ones in full; the
>   assembly where a function has no C or the C reads an undefined local.
>   The mapping entries of the 22 TUs (`summary`, `rust_notes`,
>   `open_questions`; extracted to `scripts/mapping_g5.txt`). The existing
>   Rust by grep (the crates' `bt_render`, `bt_audio`, `bt_core`,
>   `bt_game_core::actors::framework` items the units use).
> - **Read by grep only (outside the planner brief's §3 list):** the 4a,
>   4b and 4d plans beyond the rows of the traits group 5 calls.
> - **Scripts** (`workers/p4c/g5/scripts/`): `compact.py` (the TU lists
>   with callers per group), `pertu.py` (aliases per TU and file),
>   `unitlines.py` (functions and lines of C per unit), `r.sh` (alias
>   counts), `fns.py`, `callers.py`, `callees.py`, `dis.sh` (assembly),
>   `body.py` (function bodies), `heads.sh` (the plans' headings),
>   `edit1.py`, `edit2.py` (the second pass's declaration edits).
> - **Next:** the author's answers to the open questions (Q-4c5-1 to -13,
>   -15, -18); then the porters, in the order of §0.1.

## 0. The group

### 0.1 The cut

| Unit, plan | Rust files (`actors/player/…`) | Originals | Functions | Lines of C |
|---|---|---|---|---|
| `animation` (this file) | `appearance/animation.rs` | `baanim.c` | 37 | 340 |
| `model` (`model.md`) | `appearance/model.rs` | `1E6B900.c` (75), `1E75B90.c`, `ba/preload.c` | 79 | 512 |
| `model_draw` (`model_draw.md`) | `appearance/model_draw.rs` | `1E6B900.c` (19) | 19 | 321 |
| `face` (`face.md`) | `appearance/face.rs` | `1E6A190.c`, `1E6E870.c`, `1E79FD0.c` | 43 | 315 |
| `pose` (`pose.md`) | `appearance/bone_overrides.rs`, `appearance/squash.rs`, `appearance/wobble.rs` | `1E71B00.c`, `ba/squash.c`, `ba/wobble.c` | 28 | 198 |
| `backpack` (`backpack.md`) | `appearance/backpack.rs` | `ba/ckpack.c`, `ba/packctrl.c` | 22 | 250 |
| `invisibility` (`invisibility.md`) | `appearance/invisibility.rs` | `ba/invisible.c` | 14 | 150 |
| `sounds` (`sounds.md`) | `effects/sounds.rs`, `effects/timer_alarm.rs`, `effects/cough.rs`, `effects/impact_shake.rs` | `1E76CC0.c`, `ba/alarm.c`, `ba/cough.c`, `ba/shake.c` | 51 | 482 |
| `footsteps` (`footsteps.md`) | `effects/footsteps.rs` | `1E7BFA0.c` (17) | 17 | 215 |
| `breath_and_dust` (`breath_and_dust.md`) | `effects/breath.rs`, `effects/dust.rs` | `1E6A730.c`, `ba/dust.c` | 27 | 339 |
| `effect_actors` (`effect_actors.md`) | `effects/shadow.rs`, `effects/freeze.rs`, `effects/feather_use.rs` | `1E7F6A0.c` (9), `ch/1pfreeze.c`, `ch/usefeather.c` | 22 | 241 |

Lines of C are the functions' own lines (`unitlines.py`), not the TUs'.
359 functions: the compact list's 355 and four the new list found (all in
`baanim.c`). The group brief's count of 327 is the mapping's older one.

Order (a unit calls the ones above it directly): `animation`, `model`,
`pose`, `face`, `model_draw`, `invisibility`, `backpack`, `sounds`,
`footsteps`, `breath_and_dust`, `effect_actors`. Files: the mapping's
module `appearance` is the private leaves `animation`, `model`,
`model_draw`, `face`, `bone_overrides`, re-exported by its root;
`backpack`, `invisibility`, `squash`, `wobble` are the mapping's own
submodules; `effects` holds the ten files of the four effect units.
`Players` gains two fields of group 5 (S1 `appearance: AppearanceData`,
S2 `effects: EffectsData`): the ROM tables of the units, loaded at run
time by `bt_game`'s loader (R-1.10), and the one word of state outside the
player (Q-4c5-11).

### 0.2 How the group's functions are reached — fixed (4c §5.1)

- **Inside `appearance` and inside `effects` a call is direct**: the
  units call each other's items as functions; a specification lists them
  under `allow`.
- **Levels 1 to 3** (block methods, `impl<W> Player<W>` methods,
  `Players` functions) are called directly by every module of the player.
- **Level 4 from another module:** `AppearanceWorld` (10 methods) and
  `PlayerEffectsWorld` (8 methods, 4c §5.2.1), plus the R-up additions per
  unit (§5 of each plan, "AW" or "EW" in the table). The method's name is
  the function's.
- **Bound bundles** (blanket-implemented, one per unit): `AnimationBounds`,
  `ModelBounds`, `FaceBounds`, `BoneOverrideBounds`, `BackpackBounds`,
  `InvisibilityBounds`, `SoundsBounds`, `AlarmBounds`, `FootstepsBounds`,
  `BreathBounds`, `DustBounds`, `ShadowBounds`, `FreezeBounds`,
  `FeatherBounds`, `ShakeBounds`.
- **Lifecycle steps** (4c §3.4; group 2's `run_step` dispatches to these
  items): each unit's §5 marks its steps "(init)", "(free)", "(update)"
  (for example `init_face_sequence`, `fade_in` and `init_dust` are init
  steps, `make_visible` a free step, `update_squash` an update step); the
  model's init and free call the backpack's (`model` C10, C11). The size
  and defragmentation functions of all 22 TUs (20) are dropped (D-20).
- **Lower crates calling group 5** (`bt_render::effects` calls
  `func_8008CA74`, `func_800A06E8`, `_babackpack_entrypoint_1`, `_2`,
  `_babackpack_get_scale`, `_bapreload_entrypoint_1`): R-lower, through a
  service trait of `bt_render` that the world implements by calling these
  items (demand on 4a, §0.3).

### 0.3 What the group asks of others by R-up

New methods or changes; each owner confirms the name.

| Callee | Asked of | Method |
|---|---|---|
| `func_800DFC20`, `DFF64`, `DFFA0`, `DFFDC` (bone poses) | 4a group 1, `PoseBuffers` | `PoseAccess::bone_pose_mut(pose) -> &mut BonePose` (Q-4c5-5) |
| `func_800DF47C` with a player | 4a group 1, `ModelRenderWorld` | `set_player_pre_draw_hook(hook, player)` (Q-4c5-4) |
| `func_800DE448` | 4a group 1 | `draw_model(…)` with the optional position and rotation as `Option<&Vec3>` (Q-4c5-6, P3-25: §E's form of Q-4b1-19); the pivot: 4b's row, `offset: Option<[f32; 2]>`, holds until 4c-5's plan check reads the call in the C and fixes the owner's row (APPLY_DECISIONS #14) |
| `func_800DF464`, `DF574`, `DF3E0`, `DF5D8`, `DF4CC`, `DF720` with `100AC4`, `8008C200`, `800DBEB0` | 4a group 1, `ModelRenderWorld` | `set_draw_distance_scale`, `set_lod_level`, `clear_part_selectors`, `set_env_colour`, `set_extra_rotation`, `set_packed_vertices_of_instance`, `build_bone_matrices`, `model_points_mut` |
| `func_800D62E4`, `D6CEC`, `B2354`, `E4BB8`, `E488C` | 4a group 1, model and asset worlds | `end_asset_use`, `free_asset`, `vertex_draw_radius`, `cancel_stream`, `step_stream` |
| `func_800A89F8`, `A88C4` | 4a group 1, `GfxWorld` | `current_pane() -> Option<usize>`, `bind_view(pane, view) -> Option<ViewHandle>` |
| `func_800A2540` | 4a group 1, `LightingWorld` | `prepare_player_light(query, tint, alpha)` |
| `func_800BA930`, `BA6B0`, `BA7C4`, `BA7FC`, `BA8F8`, `BA22C` | 4a group 1, `ParticleWorld` | `emitter_mut(id)`, `spawn_particles(id, count)` |
| the framework calls of the freeze and the feathers (`func_80108474`, `FFAB0`, `101FDC`, `103110`, `102FDC`, `101870`, `_subaddiefade_entrypoint_1`, `_chbaddiesetup_entrypoint_2`, `_5`) | 4a (actor framework) | `EffectActorWorld` (`effect_actors.md` §5); the two deferred spawns through 4a group 2's `DeferredWorld` (`DeferredCalls::push`; `spawn_shadow` and `spawn_feather` are `DeferredHook`s taking words); the draw hooks as 4a group 3's `ActorInfo::draw: Option<DrawHook<W>>` (`g3/damage_targets.md`) |
| the six calls of `bt_render::effects` into group 5 (§0.2) | 4a (`bt_render::effects`) | a service trait of `bt_render` (R-lower) |
| `func_800A8258` | `SessionWorld` (the coordinator gives `bt_game::session` an owner) | `game_timer() -> f32` (Q-4c5-8, P2-14) |
| `func_800A4C68`, `A5090`, `8010FFD8` of `A4C88` | 4b group 3, `CameraWorld` | `player_pane`, `player_first_person_view`, `player_camera_submerged` (Q-4c5-7; 4b-3 adds them, P4-06) |
| `func_800BEC1C`, `BEC28`, `_dbzone_entrypoint_4`, `_glzone_entrypoint_6` | 4b group 1 | `MapZoneWorld::{zone_set, zone_at, zone_visible}` (Q-4c5-9; 4b-1 adds the three-method trait in `world::scene`, P4-04) |
| `func_800C2E04` … `C4AF0` (25 sound calls) | 4a group 1, `SoundWorld` (4c §5.2.2) | `SoundWorld`'s own methods for `func_800C2FDC`, `C3058`, `C31DC`, `C3418`, `C3BDC`, `C4350`; the rest as `SoundWorldAdditions` (`up.rs`: `allocate_source`, the source setters, `stop_source`, `source_playing`, `play_positional`, `play_sound_script`), scripts by `SoundScriptRef` (T-W7) |
| `func_8009FC34`, `func_8009FBB0` | 4b (`subsystems::effects`) | `ripples_at_player(player, kind)`, `air_bubble_emitter(player, position, depth)` |
| `func_800E1610` | 4b group 3 (`shakes`) | `start_shake_at(axis, amplitude, decay, position)` |
| `_bsfirstp_entrypoint_0`, `_1` | 4d, `PlayerStatesWorld` | `first_person_arms`, `first_person_pose` |
| `_basnowball_entrypoint_5`, `_10`, `_bsvan_entrypoint_2`, `_bswasher_entrypoint_0` | 4d, `TransformationsWorld` (declared) | `snowball_size_for_health`, `spawn_snowball_debris`, `spawn_van_step_dust`, `spawn_washer_step_dust` (P1-11: the 4d interface's methods, the last two renamed from `spawn_…_landing_dust`) |
| `_fxsplash_entrypoint_2`, `_fxdlsmoke_entrypoint_0`, the fourteen `fx` step entries | 4d, `EffectsWorld` | `spawn_splash`, `smoke_emitter`, `StepEffectWorld` (`footsteps.md` §5) |
| the 4d callers of group 5 beyond §5.2.1 | 4d | the AW / EW additions of each plan's §5 |
| `_bamotor_entrypoint_1` | group 2 | `rumble(player, RumbleRequest::Fading { .. })`, `f32` fields (Q-4c5-15, P1-09; 4c-2's F19) |
| `func_8009EA58`, `EADC` | group 2, `PlayerHandover` | `backpack_occupied` (their N2) is what `Players::pack_passenger` reads |
| the lifecycle lists | group 2 | `run_step`'s arms call the items named in each plan's §5 ("init", "free", "update"); `_bapackctrl_entrypoint_3` is `init_backpack_pose`, a world function (Q-4c5-2) |
| `func_800F53D0`, `F5A00`, `F5F24`, `F5ECC`, `F5794`, `F7B9C` | group 1 (`api`) | used as declared in §5.2.1 (by slot); no new method |
| `batimer_decrement`; `func_8009E674` with the traits 2 and 0x80; `func_8009CA70` with 0x40, `func_8009CBDC` with class 8 | group 3 | `StepTimers::count_down` (their F14) as declared; names for two traits (`StateTraits`, R-bit): 2 (the sounds' listener mode) and 0x80 (the footsteps' shoes test); 0x40 and class 8 are their `TALON_TROT`, `WADING_BOOTS` |

### 0.4 For the specifications of the group — fixed

Each unit's §9 names only what differs from these rules (`VERIFICATION`
§3–§4, 4c §5.1 and §9, `PORTING_GUIDE` §6).

- **Run for real (`allow`):** calls inside `appearance` and inside
  `effects`; levels 1 to 3 of the other 4c groups, with their blocks as
  state (the component switches, flags, state timers,
  `StateMachine::current_has`, `Players::get`); `bt_core::math`;
  `bt_core::time` (`func_800D9078`; the frame time `func_800D8FF8` with
  `D_8012C760` as state, as `bt_core/math/motion.toml`); `sqrtf`; the
  random generator (its seed `D_8012C7F0` as state, as `rng.toml`); 4a
  group 2's `DeferredCalls::push` (`_chbaddiesetup_entrypoint_*`, its
  overlay loaded); group 3's form-data look-ups (level 2; the `ba/data`
  overlay, its tables by `[[rom]]`).
- **Stubs:** level-4 functions of another module (the AW and EW calls
  across `appearance` and `effects`, the other 4c traits, 4a, 4b, 4d), the
  render and audio output, the asset cache: one stub at the original
  address the C calls; a 0/1 result of a stub is a `bool` drawn with
  `random_bool` (O13; not for the generator's own draws, which run for
  real).
- **Hooks in blocks and descriptors** are callback fields (I19),
  `nullable` where the C tests them. **Pointers handed out by callees**
  are stub objects (I17, I18); out-parameters are I16; the served heap
  (I11) where the original allocates (the animation controller's new and
  free). What the runner cannot express is reported (§12 of the unit), not
  designed around.
- **Display lists:** no function of the group writes a command itself; the
  list is passed on to the render world's methods (stubs). Q-4c5-18 asks
  how the draw functions are verified.
- **Stops.** A NULL read stops the console (`BadAddress`); the port
  panics there and the domain is narrowed (O5, as Q-4c-9): no DEVIATIONS
  row. A read or write beside a table panics with a DEVIATIONS §1 row
  (category G; `PORTING_GUIDE` §6.5). Float to integer conversions use
  `truncate_to_i32` / `truncate_to_u32` (§6.1); where Rust yields NaN and
  the console traps (0/0, 0·∞) the row says so (category A). A division by
  zero alone gives ±∞ and no trap. O9's stopping cases are written only for
  O6, O7 or O8 exceptions.
- **Specials:** B-10's specials stay on by default; a unit that switches
  them off names its reason (`b10 = "…"`).
- **Functions without a caller** are ported; their doc ends "No caller in
  the game (decomp dd255b2)" (§6.6). The dropped size and
  defragmentation functions (R-3.6, D-20, `ARCHITECTURE` §5) are stated
  as an assumption in the module doc (category A).

## 1. Summary

The animation block of a player: the primary animation controller, an
optional second one, the update mode (normal, scaled to the horizontal or
vertical speed, dual), the duration's scaling over a speed range, the root
bone's pin and saved offset, and a hook a state hangs onto the pose. The
play helpers of the states (`baanim_playForDuration_*`), the readers of the
controller, the lifecycle's init, free and update, and the controller's
post-process (`apply_pose_tweaks`), which applies the bone overrides, the
pin, the bottles-bonus cheat's bone scales and the submerged camera's
oscillation, then the state's hook.

Shape: `PlayerAnimation<W>` is a block with setters, readers and the play
helpers (level 1); the controllers' updates and evaluations need the world
(the evaluator), so they are world functions that take the controller out
of the block for the call (F33, O8).

## 2. Contract (ids C…)

Unless a row says otherwise: no stop point, no wrap, no random draw.

| Id | Original, callers | Reads / writes | Calls, in order | Stop points; raw values; wraps | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `baanim_init`; the lifecycle's init | writes the whole block | `AnimationController::new`, smooth off, the evaluation; the post-process registered with the slot as its argument | – | – ; the controller is the port's (`bt_render::animation::controller`) |
| C2 | `baanim_free`; the lifecycle's free | `controller`, `secondary` | the primary's free, then C14 | the primary's handle is left in the block in the original (dangling); the port leaves `None` [not observable: no reader before the next init] | – |
| C3 | `baanim_update`; the lifecycle's update | `mode`; the controllers | by mode: NORMAL the primary's update; the two scaled modes C4 / C5 then the update; DUAL the second's update, then the primary's, then the NONE arm (nothing) | the switch has no default: a mode outside 0–4 does nothing | modes 0–4 and one beyond |
| C4, C5 | `__baanim_update_scaleToHorizontalVelocity`, `…VerticalVelocity`; C3 | the speed (group 4's physics), the four range fields, `duration_scale`, `scales_duration` | the remap (`bt_core::math::scalar::remap`, `func_800F1198`), the clamp, the controller's duration; only C4 scales the relative durations by `duration_scale` when `scales_duration` | no stop point: the remap guards an empty speed range (`speed_min == speed_max`) by returning its upper output, so nothing divides by zero | the speed below, inside, above the range; the range empty (special: the guard) |
| C6 | `__baanim_oscillateScale`; C7 | – | sine (`bt_core::math`) | – | phase 0, a quarter, a half |
| C7 | `__baanim_applyBottlesBonus`; the controller's post-process | the pose's bones; `root_bone`, `root_offset`, `pins_root_bone`, `pose_hook`; S1 `bottles_bonus`; the camera | in order: the bone overrides (`pose` unit), the root bone's translation saved into `root_offset`, zeroed if pinned, the cheat word's bits (bone scales), the submerged camera's oscillating root scale (C6, the game timer), the hook | a slot without a player: the original reads through NULL and the console stops (`BadAddress`); the port panics, the slot's domain is narrowed to slots in use [O5, Q-4c-9; no DEVIATIONS row] | the cheat word with each bit; camera under water or not; hook NULL or not |
| C8, C9 | `func_8008CA98`, `func_8008CA74`; 4d, `bt_render::effects` | the primary | the evaluation; its pose | – | – |
| C10 | the setters F10 to F16; 4d, groups 3 and 4 | one or two fields | – | F10 keeps the low half [wrap: `as i16`]; F13 the low byte; F16 turns NORMAL into DUAL while a second controller exists | F16: NORMAL with and without a second |
| C11 | the readers F17 to F21; 4d (256 calls of F18), groups 1, 3, 4 | – | the controller's getters | F18 and the getters through it panic on `None` [O4; before the init the block is zeroed and the original reads through NULL: a stop of the console (`BadAddress`), the domain narrowed to an initialised block; after a free the original's handle dangles, and no caller reads it then] | – |
| C12 | the play helpers F23 to F29; 4d, group 4 | the primary controller | reset, index, duration, (start), playback type (loop or once), start | `loop`, `once`, `onceStartingAt` set smooth off; the others keep the reset's | start 0, inside, 1 |
| C13 | `baanim_setEnd`, `baanim_setEndAndDuration`; 4d | the primary | subrange (0, end), once; then the duration | – | – |
| C14 | `func_8008CF7C`, `func_8008CFF0`; 4d | `secondary`, `mode` | the second's new / free | F34 does nothing with a second present | – |
| C15 | `func_8008D058`; `model_draw` | `secondary` | its evaluation; the model's bone-matrix variant | panics without a second [the original reads through NULL, a stop of the console; one caller, which tests first: the domain is a present second (O5)] | – |

Exceptions: O6 — F17 returns the root offset. O7 — one private helper,
F32 `restart`, for the common head of the seven play helpers; F33 is the
O8 pattern, not a repeated block.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the block +0x004 (`BaAnim`, 0x40) | game state | `PlayerAnimation<W>` (T1) |
| `D_80126CD0` (the bottles bonus's cheat word) | game state, never written by the game | S1 `AppearanceData::bottles_bonus` (Q-4c5-11) |

## 4. Types (ids T…)

```rust
/// T1. 0x40 bytes; all fields pub [O11]. Generic by Q-4c5-1.
pub struct PlayerAnimation<W: AnimationEvaluator> {
    pub controller: Option<AnimationController<W>>, // +0x00 [O4]
    pub pose_hook: Option<PoseHook<W>>,             // +0x04 [O4]
    pub mode: PlayerAnimUpdateMode,                 // +0x08 [O2]
    pub pins_root_bone: u8,                         // +0x0C [O1]
    pub root_bone: i16,                             // +0x0E
    pub root_offset: Vec3,                          // +0x10
    pub duration_min: f32, pub duration_max: f32,   // +0x1C
    pub speed_min: f32, pub speed_max: f32,         // +0x24
    pub relative_duration_min: f32, pub relative_duration_max: f32, // +0x2C
    pub duration_scale: f32,                        // +0x34
    pub scales_duration: bool,                      // +0x38 [O1]
    pub secondary: Option<AnimationController<W>>,  // +0x3C [O4]
}
```

- T2 `PoseHook<W> = fn(&mut W, <W as PoseBuffers>::Buffer, PlayerSlot)`.
- T3 `PlayerAnimUpdateMode` (4c's newtype): `NONE` 0, `NORMAL` 1,
  `SCALE_TO_HORIZONTAL_SPEED` 2, `SCALE_TO_VERTICAL_SPEED` 3, `DUAL` 4.
- T4 `ControllerChoice { Primary, Secondary }` (F33's argument).
- T5 `AnimationBounds` = `PlayersState + EngineWorldAdditions +
  ControllerTiming + PoseAccess + SessionWorldAdditions +
  CameraWorldAdditions + BoneOverrideBounds`.

Catalogue: `PlayerAnimation` (origin `BaAnim`).

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `baanim_init` | `init_animation(world, player)` | ported (init) | C1 | fixed |
| F2 | `baanim_free` | `free_animation(world, player)` | ported (free) | C2 | fixed |
| F3 | `baanim_update` | `update_animation(world, player)` | ported (update) | C3 | fixed |
| F4, F5 | the two `__baanim_update_scaleTo…` | private `scale_to_horizontal_speed`, `scale_to_vertical_speed(world, player)` | ported | C4, C5 | fixed |
| F6 | `__baanim_oscillateScale` | private `oscillating_scale(phase, min, size) -> Vec3` | ported [O6: returned] | C6 | fixed |
| F7 | `__baanim_applyBottlesBonus` | `apply_pose_tweaks(world, pose, player: i32)` (`PostProcess<W>`) | ported | C7 | fixed |
| F8, F9 | `func_8008CA98`, `func_8008CA74` | `evaluate_animation(world, player)`, `current_pose(world, player) -> Buffer` | ported | C8, C9 | fixed |
| F10–F16 | `func_8008C984`, `baanim_setDurationRange`, `func_8008C9D8`, `func_8008C9E4`, `func_8008C9F0` (the new list found it), `func_8008CA30`, `func_8008CA4C` | `PlayerAnimation::set_root_bone(i32)`, `set_duration_range(min, max)`, `set_pose_hook(Option<PoseHook>)`, `set_pins_root_bone(i32)`, `set_speed_range(speed_min, speed_max, duration_min, duration_max)`, `set_duration_scale(f32)`, `set_update_mode(mode)` | ported | C10 | fixed |
| F17–F21 | `func_8008C958`, `baanim_getAnimCtrlPtr`, `func_8008D04C`, `baanim_getTimer`, `baanim_isStopped`, `baanim_isAt` | `root_offset() -> Vec3`, `controller()` / `controller_mut()`, `secondary()` / `secondary_mut()`, `timer() -> f32`, `is_stopped() -> bool`, `is_at(time) -> bool` | ported | C11 | fixed |
| F22 | `func_8008C990` | `set_animation_timer(timer)` | ported | C11 | fixed |
| F23–F29 | `baanim_playForDuration_loopSmooth`, `_loop`, `_loopStartingAt`, `_onceSmooth`, `_onceSmoothStartingAt`, `_once`, `_onceStartingAt` (the new list found the three `StartingAt`) | `play_loop_smooth`, `play_loop`, `play_loop_smooth_from`, `play_once_smooth`, `play_once_smooth_from`, `play_once`, `play_once_from(&mut self, settings: &AnimationSettings, animation: i32, duration: f32[, start: f32])` | ported | C12 | fixed |
| F30, F31 | `baanim_setEnd`, `baanim_setEndAndDuration` | `set_end(end)`, `set_end_and_duration(end, duration)` | ported | C13 | fixed |
| F32 | – | private `restart(settings, smooth: Option<bool>, animation, duration)` | helper [O7] | C12 | preferred |
| F33 | – | `with_player_controller(world, player, which, call)` | helper (O8) | – | fixed |
| F34, F35 | `func_8008CF7C`, `func_8008CFF0` | `add_secondary`, `remove_secondary(world, player)` | ported | C14 | fixed |
| F36 | `func_8008D058` | `evaluate_secondary(world, player)` | ported | C15 | fixed |
| F37, F38 | `baanim_get_size`, `baanim_defrag` | – | dropped (D-20) | – | fixed |

37 originals: 35 ported, 2 dropped; two helpers. The play helpers take the
animation settings (`bt_assets::anim`) as their caller holds them; 4d's
callers reach them through `controller_mut` or the block.

## 6. The cut

One file, `appearance/animation.rs`. No function is over 40 lines of C;
C7 (the longest) keeps its five steps in order, each a call or a few
stores. F33 takes the controller out of the block (`Option::take`) and the
pose cache out of the world, calls, and puts both back.

## 7. Idioms

- O8: the controller's update and evaluation take `&mut W` (the
  evaluator); the controller lives in the world. F33 is the one way to
  call them; during the call the block's controller is `None`, and F7
  (called by the evaluation as its post-process) reads no controller.
- C7's post-process gets the slot as an `i32` (the controller's
  `PostProcess<W>` argument); it converts once at the top.
- C3: write the DUAL arm as two updates then nothing; do not merge it with
  NORMAL (the order of the two updates is compared).

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `__baanim_applyBottlesBonus` | `apply_pose_tweaks` (it does five things; the cheat is one) |
| `BaAnim.unk4` | `pose_hook` |
| `BaAnim.unkC`, `unkE`, `unk10` | `pins_root_bone`, `root_bone`, `root_offset` |
| the `StartingAt` variants | `…_from` |

## 9. For the specification and the adapter

The group's rules: §0.4. This unit:

- State: the roster with one player; the block with both controllers as
  handles (the adapter derives `Option` from NULL); S1's word; the
  served heap `[heap]` (I11) for the controllers' new and free (C1, C2,
  C14: `Call::alloc` / `Call::free` in the log).
- Run for real: the remap and the clamp (`bt_core::math`), the bone
  overrides (`pose` C1, same module); the controller's methods
  (`bt_render::animation`) under `allow` where they are pure stores.
- Stubs: the controller's methods that need the evaluator; the camera
  (`player_camera_submerged`), the game timer; the speed (group 4's
  physics, level 4). The pose hook is a callback field (I19, `nullable`);
  C7's order of calls is the case.
- Specials: C4 / C5 the empty speed range (the remap's guard; the
  specification draws `speed_min == speed_max`); the speed at both ends;
  C3 a mode beyond 4; F16 with and without a second controller; C7 each
  bit of the cheat word.
- Unit tests: the panic of F18 before the init (a NULL read of the
  original); F33 puts the controller back when the call returns.

## 10. Considered and rejected

- **The controller held by id in a world pool** (so that `Player` has no
  `W`): the port's controller is a value with the evaluator as a type
  parameter (Q-4c5-1 (b)).
- **One play function with a flags argument** for F23 to F29: 4d calls the
  seven by name (370 calls); seven thin methods over F32.
- **Keeping the freed primary's handle:** nothing reads it; `None` is the
  port's representation of "no controller".
- **`Option` fields for the overlay blocks** (`ARCHITECTURE` §4.1): 4c
  §10 rejected them for the player's blocks; the group's overlay blocks
  (squash, wobble, backpack, invisibility, the alarm, the cough, the
  shake, the dust) are plain fields of `Player`.

## 11. Open questions (the group's; ids Q-4c5-…)

Against the interface plan 4c (each planned as the interface says, unless
the question states an assumption):

- **Q-4c5-1. The bound `W: AnimationEvaluator` that the generic blocks
  bring (§3.2, T40).** The port's `AnimationController<W:
  AnimationEvaluator>` holds a hook of the world, so `PlayerAnimation` and
  `Backpack` (which holds a controller) are generic by §3.2's rule ("a
  group that finds a further hook in its block makes the block generic and
  says so"; 4c's table and its compiled scratch declare both without `W`):
  this plan says so. Open is only the bound the controller carries:
  `Player<W>`, `Players<W>` and `PlayersState` need `W:
  AnimationEvaluator`. Blocks: the `animation` and `backpack` units, every
  `PlayersState` bound. Options: (a) `trait PlayersState: Sized +
  AnimationEvaluator`, the bound on `Player`, `Players`; (b) controllers
  in a world pool, the block holds an id (no bound). Recommended: (a).
  Assumed: (a) (the scratch copy of 4c's declarations carries it; §5.3's
  `TestWorld` is switched off there). Q-4c5-17 (the backpack's) is merged
  into this one.
  **Answered (2026-11-18, P1-13):** (a): `trait PlayersState: Sized + AnimationEvaluator`, the bound on `Player` and `Players` (the interface carries it).
- **Q-4c5-3. Placeholder names (rows 1681–1688, 1700–1701, 979–980).**
  Group 5 names them: `byte_1a` → `drawn`, `float_1c` → `scale`,
  `switch_c4` / `set_switch_c4` → `yaw_override_on` /
  `set_yaw_override_on`, `float_c8` → `yaw_override`, `offset_44` →
  `offset`, `byte_18` / `set_byte_18` → `shown_in_own_view` /
  `set_shown_in_own_view`, `set_byte_17` → `set_banjo_alone`,
  `set_byte_0f` → `set_feet`; `model_byte_18` → `model_shown_in_own_view`,
  `model_step_93504` → `model_to_world`. Recommended: rename in 4c.
  Assumed: the new names (the doc comments give the old).
  **Answered (2026-11-18, P2-72):** the group's names are accepted; the interface's rows are renamed.
- **Q-4c5-4. The pre-draw hook with a player (4a group 1).** The port's
  `DrawSettings::set_pre_draw_hook` takes an `i32` argument; the model's
  hook needs the slot and the world. Recommended:
  `ModelRenderWorld::set_player_pre_draw_hook(fn(&mut Self, PlayerSlot),
  PlayerSlot)`. Assumed: that.
  **Answered (2026-11-18, P2-04):** `ModelRenderWorld::set_player_pre_draw_hook(fn(&mut Self, PlayerSlot), PlayerSlot)`, as proposed.
- **Q-4c5-5. `PoseAccess::bone_pose_mut` (4a group 1).** Four functions of
  `bt_render::model::bone_pose` are called on a pose buffer the world
  owns. Recommended: the method on the `PoseBuffers` implementor. Assumed:
  that.
  **Answered (2026-11-18, P2-05):** accepted: `bone_pose_mut` on the `PoseBuffers` implementor.
- **Q-4c5-6. `draw_model`'s offset (4a group 1).** The original passes a
  pivot vector or NULL; the port's `extra_transform` is two floats.
  Recommended: `Option<&Vec3>`. Assumed: `draw_model_with_pivot` as
  `up.rs` has it.
  **Settled (2026-11-18, P3-25):** covered by §E (Q-4b1-19): `draw_model` takes the optional position and rotation as `Option<&Vec3>`.
  **Answered (2026-11-18, APPLY_DECISIONS #14):** the pivot argument: 4b's row, `offset: Option<[f32; 2]>`, holds until 4c-5's plan check reads the call in the C and fixes the owner's row (APPLY_DECISIONS #14).
- **Q-4c5-7. Three camera methods (4b group 3):** `player_pane`,
  `player_first_person_view`, `player_camera_submerged`. Recommended: add.
  **Answered (2026-11-18, P4-06):** 4b-3 adds `player_pane`, `player_first_person_view` and `player_camera_submerged`.
- **Q-4c5-8. `game_timer` (`func_800A8258`):** its owner is unplanned
  (`bt_game::session`). Recommended: `SessionWorld::game_timer() -> f32`.
  **Answered (2026-11-18, P2-14):** `SessionWorld::game_timer() -> f32` (with `set_status_map(map)`); the coordinator gives `bt_game::session` an owner.
- **Q-4c5-9. `ZoneWorld` (4b group 1):** the second model's zone look-up
  calls the zone overlays. Recommended: a trait of three methods
  (`model.md`).
  **Answered (2026-11-18, P4-04):** 4b-1 adds the three-method trait as `world::scene::MapZoneWorld` (`world::spatial` already has a `ZoneWorld`, the territories).
- **Q-4c5-10. Narrowed domains [O5].** The preload's transformation and
  slot (the callers pass the player's own); the blink channel 0–3; the
  pane index of `D_80119250` (the camera's panes, 0–3); the squash kind;
  the face sequence 0–2; the body part 1–10; the invisibility part 0–1;
  the shake indices 0–4, 0–5; the sort's slot count ≤ 8. Each is a panic
  with a DEVIATIONS row where the original reads beside a table.
  Recommended: accept all.
  **Answered (2026-11-18, P2-91):** accepted, with the origins stated: each row names where its values come from (`face` C3, C7, C12; `model` C4, C15; `invisibility` C4, C8; `sounds` C18).
- **Q-4c5-11. `D_80126CD0`, the bottles bonus's word.** No code of the game
  writes it (a cheat's word). Options: (a) a field of S1, starting at 0;
  (b) a constant 0 and the cheat's bits planned away. Recommended: (a).
  Assumed: (a).
  **Answered (2026-11-18, P2-92):** (a): a field of S1 starting at 0.
- **Q-4c5-12. Vertex instances as `u8`.** The model and the backpack store
  the instance id in a byte (`InstanceId` of `bt_render`). Recommended:
  `Option<InstanceId>` with the byte's range (O4: 0 none). Assumed: that.
  **Answered (2026-11-18, P2-93):** `Option<InstanceId>`, 0 meaning none (O4).

- **Q-4c5-18. How the draw functions are verified (`VERIFICATION` §4,
  `PORTING_GUIDE` §6.9 rule 7).** No function of the group writes a
  display-list command itself: `model_draw`'s draws, the backpack's draw,
  the shadow's and the freeze's draws pass the list to callees of 4a and
  `bt_render` (`draw_model_with_pivot`, `load_perspective`
  (`func_800E44FC`), the screen tint, the blob and projected shadows,
  the actor's model draw). Options: (a) the call log: those callees are
  stubs at 4a's interface (R-7.4), and the case compares the calls, their
  order and arguments; §6.9 rule 7 binds functions that write commands
  themselves, which these are not; (b) `command_list` with the callees
  under `allow`, so the units wait for 4a's and `bt_render`'s ports.
  Blocks: `model_draw`, `backpack` F8, `effect_actors` F1 and F7.
  Recommended: (a). Assumed: (a).
  **Answered (2026-11-18, P2-03):** (a): the call log of the draw calls, compared like any other stub log.

Unit questions: Q-4c5-2 (`backpack.md`), Q-4c5-13 and Q-4c5-15
(`sounds.md`). Withdrawn in the second pass: Q-4c5-14 (`Footsteps` is
not generic, as 4c declares it), Q-4c5-16 (4a group 3 plans
`ActorInfo::draw`), Q-4c5-17 (merged into Q-4c5-1).

## 12. Checks

- [x] The C of all 33 listed functions read in full, and the four the new
      list found; each once in §5.
- [x] Stop points and wraps: none (C4/C5's empty range is the remap's
      guard; C7, C11, C15 are NULL reads of the console, domains
      narrowed); F10's truncation.
- [x] Thresholds: C4/C5's range ends with specials (§9).
- [x] §9 against `VERIFICATION` §3–§4 and §0.4 (second pass).
- [x] No pointer into a table; the cheat word is S1.
- [x] Flags and sentinels: O1 (`pins_root_bone`, `scales_duration`), O2
      (`mode`), O4 (the controllers, the hook).
- [x] No `&mut` output (F17 returns).
- [x] Grep: `AnimationController`, `PoseCache`, `AnimationSettings` exist
      in `bt_render` / `bt_assets` and are used; no other `PlayerAnimation`.
- [x] Declarations compile (`workers/p4c/g5/src/appearance/animation.rs`).
- [ ] Not checked: whether `AnimationController`'s update reads the frame
      time itself or takes it (C3's stub list depends on it); the four
      new-list functions against the mapping's next revision.
