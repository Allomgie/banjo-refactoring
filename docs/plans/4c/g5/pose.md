# Plan: `actors::player::appearance` — `bone_overrides`, `squash`, `wobble` (from `core2/1E71B00.c` (8), `overlays/ba/squash.c`, `overlays/ba/wobble.c`; decomp `dd255b2`)

Group section (§0; §0.4 the rules for the specifications), questions Q-4c5-1 to 12 and 18: `animation.md`.

## 1. Summary

Three pose tweaks of the player's model, each a block with its setters and
a function that writes bone overrides:

- **Bone overrides** (`1E71B00.c`): the backpack straps' four angles, the
  backpack bone's scale and translation, each with a switch, and Kazooie's
  neck stretch; applied to the pose of the Banjo-Kazooie models by the
  animation's post-process (`animation` C7).
- **Squash** (`ba/squash.c`): a squash of a kind (flat or sideways) held
  for a fixed time, then a spring-back with three sound steps and a
  wobbling scale; applied as scale overrides of the model's bones, chosen
  by the model.
- **Wobble** (`ba/wobble.c`): bone 3 scaled by three phase-shifted waves
  between a minimum and a maximum, with a ramp in and a ramp out.

Shape: `BoneOverrides`, `Squash`, `Wobble` blocks; the setters are block
methods (level 1); the functions that reach the pose, the model's override
list, the sounds or the frame time are world functions.

## 2. Contract (ids C…)

Unless a row says otherwise: no wrap, no random draw.

| Id | Original, callers | Reads / writes | Calls, in order | Stop points; raw values; wraps | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `func_80098218`; `animation` C7 | the overrides; the model id; the pose | for models 0x607, 0x608: the four strap angles (if on), the translation (if on), the scale (if on; the switch turns itself off when the scale is one on all axes), the neck bone's translation times the factor (if the factor is not one); the bone-pose methods (`PoseAccess`, Q-4c5-5) | the "is one" tests are exact compares [threshold] | each switch; the scale one and not; the factor one and not; models 0x607, 0x608, 0x61C, 0x623, another |
| C2 | `func_80098408` (init) | the whole block | – | the defaults from S1 | – |
| C3 | `func_80098480`, `98494`, `984CC`, `984F0`, `98520`; group 4, `backpack` | one or two fields | – | the switches keep the low byte [wrap]; `func_800984CC`, `func_800984F0` [D: the vector is an implicit argument (the caller's second argument left in `$a1`)]; `func_800984F0` turns the scale's switch on | – |
| C4 | `_basquash_entrypoint_2` (init), `_3` (AW row 1124), `func_80800008_basquash` | `kind`, `state`, `time`, `scale`, `step`; component 10 | the component switch 10 (group 2): off when idle, on when squashed | the state stored as given; the switch has three cases [O2] | kinds 1, 2, another |
| C5 | `_basquash_entrypoint_4` (update) | the block | the timer's count-down (`bt_core::time`), then by state: SQUASHED C7, then SPRINGING_BACK at the timer's end; SPRINGING_BACK C6, C7, then IDLE at the timer's end | the timer's end is an exact compare with 0 [threshold] | each state; the timer at 0 and above |
| C6 | `func_80800140_basquash`; C5 | `time`, `step`, `scale` | when the step changes: the sound source started from the source script, then the step's script on it (`sounds` C4, twice, Q-4c5-13); the period's remainder, the wave, the remap (`bt_core::math`) | **stop point**: the step is the time over the step period (a literal), f32 to s32 (`truncate_to_i32`); the first operation, no store before it; it stops only for a time beyond 2^31 periods. The step beyond the table's three (the first spring-back frame with no time passed) is a special: `start_source` (a stub) gets the script at the table's tail [DEVIATIONS glitch candidate: a zero frame delta; whether the script then reads beyond the table is not checked] | time at each step's edge |
| C7 | `func_80800260_basquash`; C5 | the model id, `kind`, `scale` | the override list (`model` F9), its reset, one or more bone-scale overrides by the model family and the kind | the scale's inverse (the scale is kept above zero by the remap's floor) | kinds 1, 2, other; the model families of the switch |
| C8 | `_basquash_entrypoint_1` (free) | – | – | empty | – |
| C9 | the wobble's setters `_bawobble_entrypoint_1` … `_7`, `func_80800008_bawobble`, `func_8080004C_bawobble`; 4d | the block | – | ON restarts the phase and ramps in, unless already ON; `reset` turns off, no ramp, ramp times 0 | each mode from each mode |
| C10 | `_bawobble_entrypoint_8`; 4d's states each frame | the block | nothing unless ON; by ramp: the timer's count-down and the remap of the ramp (in: to 1, out: to 0); at full with `ramp_out_when_full`, ramp out; at zero, OFF; then C11 with the weight | no stop point: the remap (`remap_clamped`, `func_800F10B4`) guards a ramp time of 0 (the reset's value): the weight is 1 ramping in, 0 ramping out. ON with no ramp leaves the weight undefined: the port panics [DEVIATIONS; not reachable by the module's setters, ON always starts a ramp] | ramp times 0 (special: the guard) and positive; the weight at 1, 0 |
| C11 | `func_808001C0_bawobble`; C10 | `phase`, the scale range | the override list, its reset, the phase's step (`bt_core::time`), three waves, the remap into the range, the scale override of bone 3 with the weight | – | – |

Exceptions: O6 none. O7: none needed (no repeated block over three lines;
C7's arms differ in their bones and axes).

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the block +0xAC (0x30) | game state | `BoneOverrides` (T1) |
| the squash block +0x11C (0xC) | game state | `Squash` (T3) |
| the wobble block (`BaWobble`, 0x20) | game state | `Wobble` (T6) |
| `D_80117E90`, `D_80117E9C` | initialised data | `BoneOverrideDefaults` in S1 (T2) |
| `D_808006B0_basquash`, `D_808006C4_basquash` (sound scripts) | initialised data | `SquashSounds` in S1 (T5) |

## 4. Types (ids T…)

- **T1 `BoneOverrides`**: `angles: [f32; 4]`, `scale: Vec3`, `translation:
  Vec3`, `angles_on`, `scale_on`, `translation_on: u8` [O1],
  `neck_stretch: f32`.
- **T2 `BoneOverrideDefaults { translation, scale: Vec3 }`**.
- **T3 `Squash`**: `step: u8`, `state: SquashState`, `kind: u8` [O2],
  `time`, `scale: f32`.
- **T4 `SquashState(u8)`** [O2]: `IDLE` 1, `SQUASHED` 2,
  `SPRINGING_BACK` 3.
- **T5 `SquashSounds { source_script: Vec<i16>, step_scripts: Vec<i16> }`**.
- **T6 `Wobble`**: `min_scale`, `max_scale`, `phase: f32`, `mode:
  WobbleMode`, `ramp_in_time`, `ramp_out_time`, `ramp_timer: f32`, `ramp:
  WobbleRamp`, `ramp_out_when_full: bool` [O1].
- **T7 `WobbleMode(u8)`** [O2]: `CLEARED` 0, `OFF` 1, `ON` 2.
- **T8 `WobbleRamp(u8)`** [O2]: `NONE` 1, `IN` 2, `OUT` 3.
- Bounds: `BoneOverrideBounds` = `PlayersState + PoseAccess`;
  `SquashBounds` = `ModelBounds + SoundsBounds`; the wobble's
  `ModelBounds`.

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `func_80098218` | `apply_bone_overrides(world, player, pose)` | ported | C1 | fixed |
| F2 | `func_80098408` | `BoneOverrides::reset(&mut self, defaults)` (init) | ported | C2 | fixed |
| F3 | `func_80098480`, `98494`, `984CC`, `984F0`, `98520` | `set_switches(angles_on, translation_on)`, `set_angles([f32; 4])`, `set_translation(&Vec3)`, `set_scale(&Vec3)`, `set_neck_stretch(f32)` | ported | C3 | fixed |
| F4 | `func_80800008_basquash`, `_basquash_entrypoint_2`, `_3` | private `enter_state`, `init_squash` (init), `squash(world, player, kind: i32)` (AW) | ported | C4 | fixed |
| F5 | `_basquash_entrypoint_4` | `update_squash` (update) | ported | C5 | fixed |
| F6 | `func_80800140_basquash` | private `spring_back` | ported | C6 | fixed |
| F7 | `func_80800260_basquash` | private `apply_squash` | ported | C7 | fixed |
| F8 | `_basquash_entrypoint_1` | `free_squash` (free; empty) | ported (the free list calls it) | C8 | preferred |
| F9 | `func_80800008_bawobble`, `func_8080004C_bawobble`, `_bawobble_entrypoint_1` … `_7` | `Wobble::start_ramp`, `set_mode` (private), `reset`, `clear`, `stop`, `set_ramp_times(in, out)`, `set_scale_range(max, min)`, `start`, `ramp_out_when_full` | ported | C9 | fixed |
| F10 | `_bawobble_entrypoint_8` | `update_wobble(world, player)` | ported | C10 | fixed |
| F11 | `func_808001C0_bawobble` | private `apply_wobble(world, player, weight)` | ported | C11 | fixed |
| F12 | `func_80098210`, `_basquash_entrypoint_0`, `_bawobble_entrypoint_0` | – | dropped: sizes (D-20) | – | fixed |

28 originals: 25 ported, 3 dropped. The wobble's setters are reached by 4d
on the block (`world.player_mut(p).wobble.start()`); AW has only `squash`.

## 6. The cut

Three files, as the mapping's modules: `appearance/bone_overrides.rs` (a
leaf of `appearance`), `appearance/squash.rs`, `appearance/wobble.rs`. All
functions are short; C7 (about 50 lines) is two switches.

## 7. Idioms

- C1 writes the block (the scale's switch) while it holds the pose: read
  the block's fields into locals, write the pose, then store the switch.
- C6's two sound calls nest in the original (the inner starts the source,
  the outer runs the step on its id, truncated to a byte): two statements.
- C10's weight is a local set in two arms; the third arm panics with the
  message of its DEVIATIONS row.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `LocalState` of `1E71B00.c` | `BoneOverrides` |
| `angle_active`, `scale_active`, `rotation_active`, `scale_factor` | `angles_on`, `scale_on`, `translation_on`, `neck_stretch` (the bone 0x3C is moved, not turned; 0x6C is the head) |
| the squash's `unk_0` / `index` | `step` |
| `BaWobble.unk1C`, `unk1D` | `ramp`, `ramp_out_when_full` |

## 9. For the specification and the adapter

The group's rules: §0.4. This unit:

- State: the three blocks; S1's defaults and scripts; the component
  switches (group 2's block).
- Run for real: the component switch 10, the count-down and the frame
  time (with its state), the remaps and waves (`bt_core::math`), the
  model's override list (`model` F9, same module).
- Stubs: the bone-pose methods (Q-4c5-5) and the override list's own
  calls into 4a (in order); the sound calls (EW `start_source`).
- Thresholds: C1's exact "is one" compares (one, one ulp off); C5's and
  C10's timer at 0; C6's step edges (time at a multiple of the period,
  just below, just above); C10's weight at 1 and 0.
- Specials: C4 kinds 0, 1, 2, 3; C9 each mode from each; C10 a ramp time
  of 0 (the remap's guard); C6 the step beyond the three (a zero frame
  delta).
- Unit tests: C6's conversion for a time of 2^31 periods (outside the
  specification's domain); C10's undefined weight (the panic).

## 10. Considered and rejected

- **The squash's sound steps as a typed table of three scripts:** the
  original indexes a byte offset into one blob and the tail case reads
  past the third; one `Vec<i16>` with an offset keeps that visible.
- **Merging the wobble's and the squash's override writes:** different
  bones, weights and axes.

## 11. Open questions

Group questions: `animation.md` (Q-4c5-5, -10). C6's step-3 case is a
DEVIATIONS glitch candidate (no question; the rule decides).

## 12. Checks

- [x] The C of all 28 functions read in full; each once in §5.
- [x] Stop points: C6 (no store before it); C10 none (the remap's guard); wraps: C3's bytes.
- [x] Thresholds: C1, C5, C6, C10 (§9).
- [x] Pointers into tables: the step scripts by offset [O14].
- [x] Flags and closed sets: O1, O2 per field.
- [x] No `&mut` output.
- [x] Grep: `BonePose` (bt_render) used; no squash or wobble type.
- [x] Declarations compile.
- [ ] Not checked: whether the step-3 script of C6 ends inside the
      table's bytes (decides whether the glitch reads beyond it).
