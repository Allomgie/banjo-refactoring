# Plan: the animation cue scripts and the cue drivers (group 4d L2, unit 3)

From `in/antab.c` (8 functions, 1,097 lines), `in/drv_audio.c` (3, 52),
`in/drv_fx.c` (2, 115), `in/drv_lights.c` (1, 52). Modules
`subsystems::cutscene::intro::{anim_cues, cue_drivers}` (crate
`bt_game_core`). The group's section and the progress note:
`director.md`.

## 1. Summary

When a cutscene character starts an animation, its **cue character**
names a ROM list of (animation, cue set) pairs; the cue set of the new
animation is registered on the character's event list (unit 2). Two big
switches hold the cue sets: the **story cues** (about 50 sets: map and
sky part switches, light changes, particle effects, sound cues, slot
writes) and the **effect cues** (about 23 sets, tried when the first has
none). Each case is a fixed sequence of pushes; many push once per time
of a ROM float array. Four small callbacks are cue actions of their own:
a map part switch, a random animation duration, the step message to a
marker, and a camera shake by preset row.

The **cue drivers** are the actions that make the effects: a sound cue
plays every ROM row with the cue's id at a bone point, at the actor or
without a position (quieter when the camera looks away); an effect cue
spawns a particle script's particles at a bone point or the actor; a
light command fades, sets, switches, sizes or moves a scene light.

Shape: each switch becomes a function returning a `CueScript` (a static
slice of `CueStep`s, T17; the case labels' literals are code), run by
one interpreter in the original's order; the drivers are free functions
reached by unit 2's actions through `CutsceneWorld` (NEW).

## 2. Contract (ids C…)

Unless a row says otherwise: no wrap, nothing not observable. "The
actor of a marker" is `Actors::of_marker` (`func_80106790`); "the bone
point" is `ModelPoints::get(bone)` of the marker's point buffer; "valid
points" is the actor's activity bit 12 (`ActivityFlags::frame_flag`).

| Id | Original, callers | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C62 | `inantab_entrypoint_0`; event | – | `set_map_part` [D: declared without parameters; both words pass through, Q-4dL2-9] | none | – | none | – | – | – |
| C63 | `inantab_entrypoint_1`; event | the marker's actor's animation | `apply` = 0: **random** float in (min/256, max/256), `set_duration` | none | – | none | apply 0 and not | – | – |
| C64 | `inantab_entrypoint_2`; event | – | `send_to_marker(marker, 0x5A, foot)` | none | – | none | – | – | – |
| C65 | `inantab_entrypoint_3`; event | the preset row (ROM, T13) | row's start ≠ 0: the positional shake starter (`func_800E1664`: axis, amplitude, ramp time, 0, start, extra); else the shake of the axis (`func_800E1540`), then each of amplitude, ramp (to, time), decay not -1.0: `set_amplitude`, `ramp`, `set_decay` | none | – | none | start and not; each -1 test | the rows by symbol | the first and third words (unread) |
| C66 | `inantab_entrypoint_4`; unit 2 (C61) | the cue character's list (ROM pointer table `D_80806D5C`, pairs of animation and set, set 0 ends) | the first pair with the animation: C69, done | **the list's row** past the pointer table (G panic "anim cue character outside the table", Q-4dL2-12) | – | none | found first, later, not; empty list | the lists by symbol | – |
| C67 | `func_80800020_inantab`; C69 | – | by set: the case's pushes in order (unit 2's `push_anim_event`, `set_anim_event_delay` not used here); `true`; empty cases (2 to 6, 57) `true`; default `false` | none | – | none | each case | the times of the ROM arrays | one case's code after its `return` is unreachable (dropped) |
| C68 | `func_808057BC_inantab`; C69 | – | as C67 (second switch; includes the -1.0 push of set 0x47 and three random-duration pushes) | none | – | none | each case | as C67 | – |
| C69 | `func_808064DC_inantab`; C66 | – | C67; `false`: C68 | none | – | none | both | the result register [D: declared `s32` without a return; the caller ignores it] | – |
| C70 | `func_80800000_indrv_audio`; C72 | the bone point or the marker's prop position | `run_script(new source, point, the base script)`, `run_script(source, point, script)`; the main player's camera pose; not `is_angle_within(camera yaw, yaw to the point, 50)`: `scale_volume(source, 0.25)`; `play(source)` | none: without a main player (`NONE` unchecked from `main_player()`) the port reproduces the oracle's read of the word before the roster and does not panic (P1-21; Q-4dL2-12 (f)) | – | none | bone ≥ 0 and < 0; the angle band at 50 | the base script by symbol | – |
| C71 | `func_808000BC_indrv_audio`; C72 | – | the two scripts without a position; `play` | none | – | none | – | – | the first word (unread) |
| C72 | `indrv_audio_entrypoint_0`; event, unit 4, unit 5 | the rows (ROM, 181) | every row with the id, in order: target -3: valid points → C70 with -2; -2: C71; -4: `progress_flag(0xE)` → C70 with -1; else C70 with the target as the bone | none | – | none | each target; two rows with one id | rows by symbol | – |
| C73 | `func_80800000_indrv_fx`; C74 | the marker's actor, the bone point or prop position | valid points or bone -1: `create_from_script(point, point, scale, count, script)` | none | – | none | bone -1 and not; valid and not | – | – |
| C74 | `indrv_fx_entrypoint_0`; event | – | 0 to 30: C73 with 1.0, the case's count, the case's script; others nothing | none | – | none | 0, 30, 31 | scripts by symbol | the result register [D: `int` without a return; callers ignore] |
| C75 | `indrv_lights_entrypoint_0`; event | the light (high half), the operation (low half) | 0: `fade_color_from_current(light, the word's top three bytes, extra / 256)`; 5: `set_color`; 1, 2: `set_lit(1, 0)`; 3: `fade_radii_from_current(light, [extra's low half, the word's low half], extra / 256)`; 4: `set_radii` (the same pair); 6: the marker's actor; not valid points or extra -1: `set_position(actor's position)`, else the bone point; others nothing | none | the bytes of the colour word | none | each operation; 7 | – | – |

Exceptions to O6, O7: none. Codes: the counts and the case labels are
code literals; the scripts, arrays and rows are ROM data by symbol.

## 3. State (ids T…)

No globals. ROM tables (D-18, one global each, by symbol): the cue lists
(`D_80806D5C` and the lists it points to), the shake presets
(`D_80806E30`), the cue times (the float arrays of `antab`), the sound
cue rows (`D_808014A4`), the base sound script (`D_80801478`), the effect
scripts (31 symbols of `drv_fx`).

## 4. Types (ids T…)

- **T11 `CueCharacter(i32)`** (fixed): the index of a cue list; 0 is
  `None` at its holders.
- **T12 `CueSet(i16)`** (fixed): from ROM; a newtype (O2: the set of
  values is the ROM's, not closed in code).
- **T13 `ShakePresetRow`**, **T14 `ShakePreset(i32)`** (fixed).
- **T15 `RomTimes { symbol, count }`** (fixed): a cue-time array of the
  overlay's data, read from the ROM.
- **T16 `CueTemplate`** (fixed): `CueAction` with the character's marker
  left open; **F64 `bind_template`** fills it.
- **T17 `CueStep`** (fixed, Q-4dL2-15): `At(time, template)`, `EachTime(times,
  template)` (one push per time, in order), `Delay(frames)`; `CueScript =
  &'static [CueStep]`.
- **T18 `AudioTarget(i32)`** (fixed): newtype with `FLAT` (-2),
  `IF_POINTS_VALID` (-3), `IF_FLAG_E` (-4), `POSITION` (-1); other values
  are bones (O2: not closed).
- **T19 `AudioCueRow`**, **T20 `FxCue(u32)`** (fixed).
- **T21 `LightCommand(u32)`** with `light()` and `op()`; **T22 `LightOp`**
  (fixed, closed: 0 to 6 and `Other`). The argument word keeps its views
  by operation (O3): the colour bytes, the far radius, the marker
  (Q-4dL2-16).

## 5. Functions (ids F…)

Declared in `workers/p4d/l2/src/anim_cues.rs`. NEW: the `CutsceneWorld`
methods `register_anim_cues`, `cue_audio`, `cue_fx`, `cue_lights`,
`cue_map_part`, `cue_random_duration`, `cue_step_message`,
`cue_camera_shake` (callers: unit 2's actions; units 4, 5 for
`cue_audio`), `run_cue_script` (caller: unit 4).

| F | Name | C | Note |
|---|---|---|---|
| F55 to F58 | `cue_map_part`, `cue_random_duration`, `cue_step_message`, `cue_camera_shake` | C62 to C65 | |
| F59 | `register_anim_cues` | C66 | |
| F60 | `story_cue_script(set) -> Option<CueScript>` | C67 | the switch as a `match` returning the case's static script (§5.4) |
| F61 | `effect_cue_script(set) -> Option<CueScript>` | C68 | the same |
| F62 | `register_cue_set` (private) | C69 | |
| F63 | `run_cue_script` | C67, C68 (the pushes) | new helper: the interpreter; also unit 4's |
| F64 | `bind_template` | – | new helper |
| F65 to F67 | `play_cue_sound`, `play_flat_cue_sound`, `cue_audio` | C70 to C72 | |
| F68, F69 | `spawn_cue_fx`, `cue_fx` | C73, C74 | F69's 31 cases are a code table (count, script) |
| F70 | `cue_lights` | C75 | a `match` on `LightOp` |

Counts: 14 planned (8 + 6); merged 0; split 2 (C67, C68 into a script
and the shared interpreter); deferred 0; dropped 0.

## 6. The cut

The cue scripts push the drivers' actions: one unit. The event list's
pushes are unit 2's (`push_anim_event`, NEW).

## 7. Idioms

- A case with stacked labels maps every label to one script; a case that
  falls into the next is the concatenation (none found; the porter
  checks each `return`).
- The FOR macros of the C are `EachTime` steps; the order of the pushes
  is the original's (O7). The character's marker is bound when the
  script runs.
- The light colour word: `(word >> 24) as u8` etc., the bytes as the
  original shifts them.

## 8. Names (ids N…)

- **N6** "cue character", "cue set", "cue script", "cue step"; "story
  cues" and "effect cues" for the two switches (P: by their content).
- **N7** the drivers: `cue_audio`, `cue_fx`, `cue_lights`.

## 9. For the specification and the adapter

- The specification compares the event lists the scripts push (unit 2's
  adapter maps them); each case is a test (about 73 cases plus the
  character's 88 in unit 4).
- Stubs: unit 2's push (or run for real as the same root's leaf), the
  sound, light, particle and camera functions, `send_to_marker`.
- ROM: every array and row is read by symbol; no value appears in the
  plan or the code.
- **DEVIATIONS** (glitch candidate, P1-22): C66's G panic "anim cue
  character outside the table"; walked domain: the cue characters of all
  87 character rows lie inside the pointer table and none at its null
  entry, so not reached (case check Q-4dL2-12 (b)).
- C70 without a main player: no panic and no DEVIATIONS row (P1-21); the
  specification includes the -1 slot.

## 10. Considered and rejected

- One function per case (73): rejected, a script table keeps the order
  and the reading in one interpreter.
- A RON or asset file (the mapping note): rejected, the literals are code
  and the arrays are ROM data (R-1.10).
- Typed enums per light operation inside `CueAction`: rejected
  (Q-4dL2-16, P2-129).
- C70's G panic for the camera without a main player (the planner's
  choice): rejected by P1-21 (Q-4dL2-12 (f)).

## 11. Open questions

- **Q-4dL2-15 (the scripts' form).** Preferred: static `CueScript`
  slices with an interpreter (T17). Alternative: plain functions per set
  that call `push_anim_event` in order. The scripts are easier to check
  against the C case by case; the functions are closer to the C.
  **Answered (2026-11-18, P2-128):** static `CueScript` slices with an interpreter (T17).
- **Q-4dL2-16 (the light word).** `CueAction::Lights` keeps the argument
  as `i32` with views (O3); alternative: split by operation into seven
  variants (colour, on, off, radii, marker...). Recommended: the views,
  since the drivers' word is shared and the adapter maps one word.
  **Answered (2026-11-18, P2-129):** `CueAction::Lights` keeps its `i32` with views by operation (O3).

## 12. Checks

- C66: the first pair, a later pair, no pair, a cue character at the
  table's end.
- C67, C68: every case once; the default.
- C72: each target; an id with two rows; -3 with valid points and not.
- C70: the camera's angle at 50 and on both sides.
- C74: 0, 30, 31.
- C75: every operation, 6 with extra -1 and with valid points or not.
