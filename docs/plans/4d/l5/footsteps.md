# Plan: `subsystems::effects::footsteps` (group 4d L5, unit 3)

From `fx/step.c` (23 functions); decomp `dd255b2`. Crate `bt_game_core`.
The group's section (§0) and the progress note: `water_presets.md`.

## 1. Summary

The footstep sounds of a walker (T23 `StepSounds<W>`, 0x28 bytes on the
heap, held by the player's footsteps block of 4c-5): two sound sources
used foot by foot, the ground's flags and the water's level, the
position, a switch, and two hooks of the holder. A step finds the
surface (water when the water is less than 60 above the feet, else the
ground's surface type), plays a sound from one of two ROM tables (a
single sound with a pitch range, or a sound and a pitch per foot), turns
the foot over, and calls one of the two hooks with the surface. Entry 15
answers the sound, volume and pitch of a step for other users (the
intro, bt_audio's footsteps).

Shape: `StepSounds<W>` is a plain struct (R-object) with its setters as
methods; the steps are `EffectsWorld` methods that take `&mut
StepSounds<Self>` (they need the sound world and call the holder's
hooks); the hooks receive the record.

## 2. Contract (ids C…)

Unless a row says otherwise: no wrap, nothing not observable. Table A:
the paired table (per row: a surface, two sounds, two pitches, a pitch
range, a volume); table B: the single table (a surface, a sound, a
pitch, a pitch range, a volume). Both are ROM content ended by surface 0.

| Id | Original, callers | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_fxstep`; C6, C7 | `water_level`, `position.y`, `ground` | `surface_of_flags(ground)` (`func_800C84B0`, collision) when there is ground | none | `ground` as it comes | none | the water depth at 0, 60 and between; `ground` 0 and not | – | – |
| C2 | `func_80800078_fxstep`; C5 | `foot`, `sources`, `position`; writes `foot` | **random**: the pitch in pitch ± range/2 (one draw); the foot's source: `set_source_position`, `set_source_sound`, `set_source_pitch`, `set_source_volume`, `play_source` | none | `foot` tested against 0; `foot ^= 1` keeps the other bits | none | each foot; `foot` 2 (a raw value from `set_foot`) | – | – |
| C3 | `func_8080012C_fxstep`; C4 | as C2 | **random**: one draw, as C2, with the foot's pitch; the foot's sound and source; the same five calls | none | as C2 | none | as C2 | – | – |
| C4 | `func_80800210_fxstep`; C6, C17 | table A | the row of the surface: C3 with the pitches + offset, the volume × scale; `true`; no row: `false` | **the volume's conversion** (`truncate_to_i32` of the row's volume × `volume_scale`) | – | the conversion's result passed on as `u32` (raw) | every surface of the table; one it lacks | the row by search (O14) | – |
| C5 | `func_808002B4_fxstep`; C7, C14 | table B | the row: C2; `true`; none: `false` | as C4 | – | as C4 | as C4 | as C4 | – |
| C6 | `func_80800344_fxstep`; C15, C16 | the record | C1; `play`: C4 with the surface; the first hook (+0x14) with the record, the surface and its argument, if set | as C4 | `play` tested only | – | `play` 0 and 1; the hook set and not | the hook's identity (logged) | – |
| C7 | `func_808003B4_fxstep`; C12, C13 | the record | C1; `play`: C5; the second hook (+0x1C) as C6 | as C4 | as C6 | – | as C6 | as C6 | – |
| C8 | `fxstep_entrypoint_0`; 4c-5 (free) | the record | `finish_source` for each source; the record dropped | none | – | none | – | – | the heap's free |
| C9 | `fxstep_entrypoint_1`; 4c-5 (init) | writes all | a record; `foot` 0, `enabled` 1; per source: `allocate_source`, `set_source_policy` (the code's policy), `set_listener_mode` (the code's mode); the position zero; C11, C12's setters with zeros (the two hooks none, `ground` 0, the water level 0) | none | – | none | – | the record's heap block | the record's address |
| C10 | `fxstep_entrypoint_2`, `_3`, `_4`, `_5`, `_7`; 4c-5 | writes `foot`, `enabled`, the hooks and their arguments, `ground` and `water_level` | – | none | `foot` and `enabled`: the low byte of the argument as it comes (O1) | the narrowing to `u8` (`as u8`, raw) | 0, 1 and 2 for `foot`/`enabled` | – | – |
| C11 | `fxstep_entrypoint_6` [D: K&R, the source in the second register]; 4c-5 | writes `position` | the copy | none | – | none | – | – | – |
| C12 | `fxstep_entrypoint_8`; 4c-5 (outside the block's file) | – | C7 with the offset, the scale and `enabled` | as C4 | as C6 | – | `enabled` 0 and 1 | – | – |
| C13 | `fxstep_entrypoint_9`; 4c-5 (`func_800A2EAC`) | – | C7 with offset 0, scale 1, `play` false: **the hook only, no sound** | none | – | none | – | – | – |
| C14 | `fxstep_entrypoint_10`; 4c-5's hooks | – | C5 with offset 0, scale 1 and the given surface; the result [D: no `return`; no caller reads it] | as C4 | – | as C4 | the hooks' surfaces | – | – |
| C15 | `fxstep_entrypoint_11`; 4c-5 (`func_800A2EEC`) | – | C6 with the offset, the scale and `enabled` | as C4 | as C6 | – | as C12 | – | – |
| C16 | `fxstep_entrypoint_12`; 4c-5 (`func_800A2FCC`; the call graph of `g4d.py` misses it) | – | C6 with offset 0, scale 1, `play` false: the first hook only | none | – | none | – | – | – |
| C17 | `fxstep_entrypoint_13`; 4c-5's hooks (2) | `enabled` | `enabled`: C4 with offset 0, scale 1 and the surface | as C4 | `enabled` tested against 0 | – | `enabled` 0 and 1 | – | – |
| C18 | `fxstep_entrypoint_14`; no caller | – | C19; found: a new source, `set_source_policy` (the code's), position, sound, **random** pitch (± 0.05 around the answer; a second draw after C19's), volume, `set_source_range(min, max)` (the integers converted to float), `play_source` | none | – | none | a surface found and not | – | the new source is never kept |
| C19 | `fxstep_entrypoint_15`; 4c intro cutscene, bt_audio's footsteps (`FootstepEnvironment::footstep_sound`) | table A | the row: by `variant` the first sound and low pitch or the second and high; **random**: + a draw in ± 0.05; the row's volume; none: `None` | none | `variant` tested against 0 | none | each surface; one the table lacks; `variant` 0 and 1 | as C4 | – |

**Exceptions.** O6: C19 returns its three outputs as an `Option` (the
interface's [O6: returned]). O7: C2 and C3 share five calls in the same
order; the difference is where the sound and pitch come from: one
private helper `play_on_foot(world, sounds, sound, pitch, volume)` that
both call after their draw (O7 checked: the draw and the source's choice
come first in both). C4/C5 and C6/C7 are pairs over the two tables and
hooks; they stay two functions each (different row types). O9: C4's and
C5's stop lies before any store (the conversion is an argument).

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the record (0x28 bytes, heap) | game state | `StepSounds<W>` (T1), boxed, held by 4c-5's block |
| table A, table B | ROM content | `PairedStepTable`, `SingleStepTable` (T4), read by symbol (O14) |
| the water band, the policy, the mode, the jitter | code literals | constants |

## 4. Types (ids T…)

- **T1 `StepSounds<W>`** (fixed; the interface's T23 with the owner's
  fields):
  - `ground: i32` (+0x00): the ground's collision flags, 0 for none
    (`set_ground`'s argument, renamed from (P) `ground`: kept).
  - `position: Vec3` (+0x04).
  - `water_level: f32` (+0x10).
  - `on_step: Option<StepHook<W>>`, `on_step_argument: i32` (+0x14,
    +0x18): the first hook (set by entry 7, run by C6).
  - `on_splash: Option<StepHook<W>>`, `on_splash_argument: i32` (+0x1C,
    +0x20): the second hook (entry 4, C7). The interface's tuple `Option<(
    fn, i32)>` is split: the setters store the argument also without a
    hook, and the record's state compares it.
  - `sources: [SourceId; 2]` (+0x24, +0x25).
  - `foot: u8` (+0x26) [O1: the setter stores its argument as it comes;
    `is_first_foot()` = not 0].
  - `enabled: u8` (+0x27) [O1; `is_enabled()`].
- **T2 `StepHook<W> = fn(&mut W, &mut StepSounds<W>, StepSurface, i32)`**
  (fixed): the record, the surface, the hook's argument. The C passes the
  record; 4c-5's two hooks call entries 10 and 13 on it (Q-4dL5-6).
- **T3 `StepSurface(pub i32)`** [O2] (fixed): `StepSurface::NONE = 0`,
  `StepSurface::WATER = 4`; any other value is a surface type of the
  collision (open set: a newtype).
- **T4** `PairedStepRow { surface: i16, sounds: [i16; 2], pitches: [f32;
  2], pitch_range: f32, volume: i16 }`, `SingleStepRow { surface, sound,
  pitch, pitch_range, volume }` (preferred: the field widths from the
  symbols' layout; the porter confirms them).
- Real: `SourceId` (bt_audio), `FootstepSound { sound, volume, pitch }`
  (bt_audio::sfx::footsteps) for C19 (Q-4dL5-7).

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `func_80800000_fxstep` | `StepSounds::surface<W2: CollisionWorld>(&self, world) -> StepSurface` | ported | C1 | fixed |
| F2 | `func_80800078_fxstep` | private `play_single(world, sounds, sound, pitch, pitch_range, volume: i32)` | ported | C2 | fixed |
| F3 | `func_8080012C_fxstep` | private `play_paired(world, sounds, row: &PairedStepRow, pitch_offset, volume: i32)` | ported | C3 | fixed |
| F4 | `func_80800210_fxstep` | private `play_paired_on(world, sounds, pitch_offset, volume_scale, surface) -> bool` | ported | C4 | fixed |
| F5 | `func_808002B4_fxstep` | private `play_single_on(world, sounds, pitch_offset, volume_scale, surface) -> bool` | ported | C5 | fixed |
| F6 | `func_80800344_fxstep` | private `step_first(world, sounds, pitch_offset, volume_scale, play: bool)` | ported | C6 | fixed |
| F7 | `func_808003B4_fxstep` | private `step_second(world, sounds, pitch_offset, volume_scale, play: bool)` | ported | C7 | fixed |
| F8 | `fxstep_entrypoint_0` | `EffectsWorld::free_step_sounds(sounds: Box<StepSounds<Self>>)` | ported | C8 | fixed |
| F9 | `fxstep_entrypoint_1` | `EffectsWorld::new_step_sounds() -> Box<StepSounds<Self>>` | ported | C9 | fixed |
| F10 | `fxstep_entrypoint_2`, `_3`, `_4`, `_5`, `_7` | `StepSounds::{set_foot(u32), set_enabled(i32), set_on_splash(Option<StepHook<W>>, i32), set_ground(i32, f32), set_on_step(Option<StepHook<W>>, i32)}` | ported (5) | C10 | fixed |
| F11 | `fxstep_entrypoint_6` | `StepSounds::set_position(&Vec3)` | ported | C11 | fixed |
| F12 | `fxstep_entrypoint_8` | `EffectsWorld::play_step(sounds, pitch_offset, volume_scale)` | ported | C12 | fixed |
| F13 | `fxstep_entrypoint_9` | `EffectsWorld::play_plain_step(sounds)` (the hook only; Q-4dL5-8) | ported | C13 | fixed |
| F14 | `fxstep_entrypoint_10` | `EffectsWorld::play_step_on(sounds, surface: StepSurface)` | ported | C14 | fixed |
| F15 | `fxstep_entrypoint_11` | `EffectsWorld::play_step_variant(sounds, pitch_offset, volume_scale)` | ported | C15 | fixed |
| F16 | `fxstep_entrypoint_12` | `EffectsWorld::play_plain_step_variant(sounds)` (NEW: the interface lacks it; 4c-5 calls it) | ported | C16 | fixed |
| F17 | `fxstep_entrypoint_13` | `EffectsWorld::play_step_on_if_enabled(sounds, surface: StepSurface)` | ported | C17 | fixed |
| F18 | `fxstep_entrypoint_14` | `footsteps::play_surface_sound_once<W>(world, surface: StepSurface, variant: bool, position, range_min: i32, range_max: i32)` | ported (no caller) | C18 | fixed |
| F19 | `fxstep_entrypoint_15` | `EffectsWorld::step_sound_for(surface: StepSurface, variant: bool) -> Option<FootstepSound>` | ported | C19 | fixed |

23 originals: 23 planned (F10 five), none merged, split, deferred or
dropped. F18: "No caller in the game (decomp dd255b2)".

The `EffectsWorld` methods are thin: each takes the record and calls the
module's free function of the same name (`footsteps::play_step<W>(world,
sounds, …)`), so that the root's implementation forwards one line.

Bounds: `FootstepBounds: SoundWorld + SoundWorldAdditions + CollisionWorld
+ RngWorld`.

## 6. The cut

One file, `effects/footsteps.rs`; T1, T2, T3 in it; the tables' row
types beside them. No original over 25 lines.

## 7. Idioms

- **The record and its hooks (R-object).** The holder takes the box out of
  its block, calls the entry with `&mut sounds`, and puts it back; the
  hook gets the same `&mut StepSounds<W>` and calls entries 10 or 13 on
  it. No hook reaches the record through the world.
- **Plain steps.** Entries 9 and 12 pass `play` false: they run the hook
  and play nothing. The interface's docs of 8, 9, 11 (Q-4dL5-8) are
  corrected in the declarations.
- **The tables.** Entry 13 (and 11, 12, 15) use table A, entries 8, 9 and
  10 table B; the names do not show it (Q-4dL5-8).
- **The volume.** The row's volume times the scale is converted with
  `truncate_to_i32` and handed to `set_source_volume` as `u32` (raw, the
  C's `s32` argument to an unsigned parameter).
- **C18's ranges.** The two `int`s become floats as in the C (`as f32`).

## 8. Names (ids N…)

| Original | Name |
|---|---|
| N1: the record's fields | T1 |
| N2: +0x14 hook, +0x1C hook | `on_step`, `on_splash` (the interface's; both hooks of 4c-5 handle steps and splashes) |
| N3: table A, table B | `PAIRED_STEP_TABLE`, `SINGLE_STEP_TABLE` |
| N4: entry 12 | `play_plain_step_variant` (by the pattern of 9 to 8) |
| N5: entry 14 | `play_surface_sound_once` |
| N6: 4c-5's entries 2 and 9 | `set_foot`, `play_plain_step` (4c-5's placeholders `step_effect_entry_2`, `_9`) |

## 9. For the specification and the adapter

- State: the whole record; `foot` and `enabled` with 0, 1 and 2; `ground`
  0 and a flags word; the water level 0, 59.9, 60 and 60.1 above the
  feet, and the feet above the water (C1's band: depth > 0 and < 60).
- Stubs: `surface_of_flags` (a surface), the sound calls in order (the
  source's choice by foot), `allocate_source` (two ids), the random
  generator (one draw per sound; C18 two), the hooks (logged with their
  arguments, as I15's callbacks).
- Thresholds: C4/C5 a surface in the table, the first row, the last row,
  one the table lacks; the volume's conversion at 2^31 (a volume scale
  that large; the stop in its own file).
- Adapter: the box's address for the record; the tables by symbol.
- Unit tests only: that F9's record has the two hooks none.

## 10. Considered and rejected

- **Hooks that look the record up through the world:** the record is
  out of its block while an entry runs (R-object); passing it is the
  only way.
- **`foot: bool`, `enabled: bool`:** the setters store their argument's
  low byte as it comes (O1); `foot` is turned over with `^= 1`, which
  keeps other bits.
- **One table type for A and B:** their rows differ.
- **`Option<(hook, argument)>`:** loses the stored argument of a record
  without a hook, which the state compares.

## 11. Open questions

- **Q-4dL5-6 (against 4c-5 and the interface T23). The hooks' type and
  the holder.** The C calls a hook with the record, the surface and the
  argument; 4c-5 declares `StepHook<W> = fn(&mut W, StepEffectId, i32,
  i32)` with a handle and `Footsteps` without a world parameter, the
  interface `Footsteps<W>` holding the box. Options: (a) T2 as here and
  4c-5's block holds `Option<Box<StepSounds<W>>>` (the interface's §5.2.3;
  recommended); (b) the record lives in the root behind a handle (needs
  a `W` in `Effects`, or the hooks as ids dispatched by a world method).
  4c-5's `StepEffectId` becomes the box.
  **Answered (2026-11-18, P2-94):** (a): T2 as here, and 4c-5's block holds `Option<Box<StepSounds<W>>>` per interface §5.2.3.
- **Q-4dL5-7 (against the interface F8). `step_sound_for`'s result.**
  The interface returns `Option<(i32, i32, f32)>`; bt_audio has
  `FootstepSound { sound, volume, pitch }` for the same three. Recommended:
  `Option<FootstepSound>` (REVIEW 4.1).
  **Answered (2026-11-18, P2-110):** `step_sound_for` returns `Option<FootstepSound>`; the interface F8 is corrected.
- **Q-4dL5-8 (against the interface F8). The steps' docs and names.**
  Entry 9 plays nothing (the hook only), entry 11 plays table A (a sound
  per foot) and the first hook, entry 13 uses table A too, entry 12 is
  missing. Options: (a) keep the names, correct the docs, add
  `play_plain_step_variant` (recommended: 4c-5 already uses the names);
  (b) rename 9, 12 to `run_second_step_hook`, `run_first_step_hook` and
  13 to `play_step_variant_on_if_enabled`.
  **Answered (2026-11-18, P2-110):** (a): the names stay, the interface F8's docs are corrected and `play_plain_step_variant` is added.

## 12. Checks

- [x] The C of all 23 functions read in full; each once in §5.
- [x] Stop points: C4, C5 (the volume's conversion) and their callers;
      wraps: C10's `as u8`; "none" elsewhere, checked.
- [x] Thresholds: C1's band, the tables' ends (§9).
- [x] Table pointers: the two tables by search (O14).
- [x] Flags and closed sets: `foot`, `enabled` (O1), T3 (O2).
- [x] `&mut` outputs: C19's three are returned (O6).
- [x] Grep: `FootstepSound`, `SourceId` exist (bt_audio); no step record
      type in the crates.
- [x] Declarations compile (`src/footsteps.rs`).
- [ ] Not checked: the field widths of the two tables' rows (T4,
      preferred); which 4c-5 function calls entry 8 (only that one does).
