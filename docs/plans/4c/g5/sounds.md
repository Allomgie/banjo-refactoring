# Plan: `actors::player::effects` — `sounds`, `timer_alarm`, `cough`, `impact_shake` (from `core2/1E76CC0.c`, `overlays/ba/alarm.c`, `overlays/ba/cough.c`, `overlays/ba/shake.c`; decomp `dd255b2`)

Group section (§0; §0.4 the rules for the specifications), questions Q-4c5-1 to 12 and 18: `animation.md`.

## 1. Summary

The player's sounds: three sound sources of its own (steps, voice,
effects) and the slide loop's, the step and hop cycles, the step lists of
the transformation, the sounds played at the player (placed in the world
or not by a switch), the voice and effect variants with random pitch and
volume, the death cries, and the source scripts other modules start at
the player. With them three small sound-and-feedback modules: the
countdown's alarm beeps, the cough in a gas, and the impact shake (the
camera's shake and the controller's rumble at a heavy landing).

Shape: `PlayerSounds`, `TimerAlarm`, `Cough` blocks; all sound functions
are world functions (`SoundsBounds`: 4a group 1's `SoundWorld` with the
group's `SoundWorldAdditions`, the random generator); the cough's setters are `Player<W>` methods (they also switch
a component).

## 2. Contract (ids C…)

Unless a row says otherwise: no stop point, no wrap. Random draws are by
`RngWorld` in the order of the C.

| Id | Original, callers | Reads / writes | Calls, in order | Stop points; raw values; wraps; draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `func_8009D3D8`; C7, C8 | the state | `current_has` trait 2 (group 3) | [D] no `return`; the result is the callee's `$v0` | – |
| C2 | `func_8009D3F8`; the slide loop's stop callback (argument: the slot) | `loop_source` | `Players::get` (group 1), C7 with the end sound, the source finished | panics on an empty slot [the original reads through NULL: a stop of the console (`BadAddress`), reproduced as a panic; the specification's domain is slots in use (O5, Q-4c-9); reachability unknown: the callback can outlive the player, and if it is reachable the kept crash is a DEVIATIONS §1 row of category G] | – |
| C3 | `func_8009D4D8` (init), `func_8009D5E0` (free) | the block | three sources allocated, each with its policy, listener mode and falloff; the five frees (the spare and the loop source if set) | `cleared_10` written, never read [O10] | – |
| C4 | `func_8009D454`; 4d (9), `pose` C6, group 6 (AW / EW row 1134) | – | the player's position; with source 0 a new source set up by S2's script, then the given script on the source | the result is the source's id [Q-4c5-13] | source 0 and not |
| C5 | `func_8009D4A8` (no caller) | – | the position, the script played | [D] no `return`, none read | – |
| C6 | `func_8009D658`; 4d (14) | `loop_source`, `loop_pitch` | the first call: a source with the slide sound, the stop callback (C2), its settings; every call: the position, a random step of the pitch, its clamp into its range, the pitch, volume, play | draw: one float per call | the pitch at both ends |
| C7 | `func_8009DB04`, `DBF0` (AW / EW rows 1130, 1131); 4d, groups 1, 5, `subsystems::camera`, `bs/crashout` | – | C9's split, the position, C1, the positional play (with or without the listener mode), by `positional` | – | positional on / off; trait 2 or not; the flag bit set or not |
| C8 | `func_8009DCCC`; C10 | a source | C9, the position, the source's reinitialisation and settings (listener mode by C1), sound, volume, pitch, position, play | – | as C7 |
| C9 | `func_8009DAAC`; C7, C8, C11, group 6 | – | `is_dragon_kazooie` | the flag 0x4000 is masked off; with it the pitch is lowered for Dragon Kazooie [O6: both returned] | the flag on / off; Dragon Kazooie or not |
| C10 | the voice and effect variants `DE38`, `DE74`, `DEC0`, `DF18`, `DF58`, `DF94`, `DFD4`; the cries `D7A4`, `D820`, `D874`, `E02C`, `E058`, `E084`; 4d (about 200 calls) | `voice_source`, `effect_source`, `hop_cycle` | the draws, then C8 on the voice or effect source | draws: pitch (float range), volume (integer range), the cry (one of two, a draw of the generator), the hop's pitch; the hop cycle steps 0–2; `E02C`, `E084` [D] no `return`, none read | ranges with equal ends |
| C11 | `func_8009D89C`, `D940`, `D9D4`, `DA40`; 4d, group 4 (EW row 1133) | `step_source`, `step_cycle`, `step_index` | the step cycle's sound (S2); or the transformation's step list (`_badata_entrypoint_17`, `_19`, group 3), C9, `is_dragon_kazooie`; the step source's position, sound, volume, pitch, play | the cycle steps 0–3; the list's getter hands out the sound, pitch and volume of the index and whether more follow: the index advances, or restarts at 0 after the last | each list; the index at the last entry |
| C12 | `func_8009DBB0`, `DC98`; 4d | – | the pitch draw, C7 | draw: one float | – |
| C13 | `func_8009DDD0` (no caller), `DDDC`, `DE14` (no caller), `E0AC`, `E0B8` (no caller), `E0DC`, `E100`; 4d, group 6 | the sources, `positional` | the position; `source_playing`; `stop_source` | `E0AC` stores the low byte [O1; row 1713] | – |
| C14 | `baalarm_new`, `baalarm_free`; 4d, group 6 | the alarm | a source and its settings, active; the source released if set | the free does not clear `active` | source set or not |
| C15 | `_baalarm_entrypoint_3` (EW row 1136), `func_80800294_baalarm`; 4d, group 6 | the alarm's source, `active` | nothing unless active; the player's position; under a second: a beep whenever the time changed; else the first beep time (from five seconds down, the gaps shrinking by a remap) that lies between the two times: its sound (two alternate), play; the policy set (the source stopped first if the policy changes) | the beep times are a float loop of the C; compares are `<=` and `<` [thresholds] | times at a beep's edge (equal to it, one ulp off), at one second; equal times; inactive |
| C16 | `_bacough_entrypoint_1`, `_2` (free), `_3` (init), `_4` (EW row 1137; group 3) | the cough | the component switch 9 (off for OFF; on for ON, the wait restarted) | the low byte of the state [O2] | 0, 1, 2, another |
| C17 | `_bacough_entrypoint_5` (update) | the cough | while ON and the player is noticeable (`is_noticeable`): the frame's delta; at the wait's end, the transformation's cough at a random pitch and a random next wait | draws: pitch, wait | the wait at its end |
| C18 | `_bashake_entrypoint_0`, `_1`; 4d, `footsteps` | – | the player's position, `start_shake_at` (4b group 3, axis 0); `_0` then the rumble (`rumble(player, RumbleRequest::Fading { start, end, duration })`, the three floats as they come; Q-4c5-15, P1-09) | a strength outside 0–4 or a duration outside 0–5 reads beside the tables: panics [O5: the callers pass literals, Q-4c5-10; DEVIATIONS] | each strength and duration |

Exceptions: O6 — C9 returns the pair. O7 — C8 is the original's helper
for the ten voice and effect functions; the private `play_on_step_source`
(`D940`) is C11's.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the sounds block (0x20) | game state | `PlayerSounds` (T1) |
| `BaAlarm` (2 bytes) | game state | `TimerAlarm` (T3) |
| `BaCough` (8 bytes) | game state | `Cough` (T4) |
| `D_80119200`, `D_80119208`, `D_80119210` | initialised data | `SoundTables` in S2 (T2) |
| `D_80800100_bashake`, `D_8080013C_bashake` | initialised data | `ShakeTables` in S2 (T6) |
| the alarm's beep times, the sound ids | code literals | in the functions |

## 4. Types (ids T…)

- **T1 `PlayerSounds`**: `step_source: SourceId`, `loop_source:
  Option<SourceId>` [O4], `voice_source`, `effect_source: SourceId`,
  `spare_source: Option<SourceId>` [O4], `step_cycle: u32`, `step_index:
  i32`, `cleared_10: i32` [O10], `loop_pitch: f32`, `hop_cycle: i32`,
  `positional: u8` [O1].
- **T2 `SoundTables { step_cycle, hop_cycle, new_source_script: Vec<i16> }`**.
- **T3 `TimerAlarm { source: Option<SourceId>, active: bool }`**.
- **T4 `Cough { state: CoughState, wait: f32 }`**; **T5 `CoughState(u8)`**
  [O2]: `RESET` 0, `OFF` 1, `ON` 2.
- **T6 `ShakeTables { strengths: Vec<[f32; 3]>, durations: Vec<[f32; 2]> }`**.
- Bounds: `SoundsBounds` = `PlayersState + SoundWorld +
  SoundWorldAdditions + RngWorld + LifecycleWorldUse`; `AlarmBounds` =
  `PlayersState + SoundWorld + SoundWorldAdditions` (`SoundWorld`: 4a
  group 1's F-W6, 4c §5.2.2; `SoundWorldAdditions`: the methods it lacks,
  `up.rs`); scripts by 4a's `SoundScriptRef` (T-W7, O14);
  `ShakeBounds` (stand-in of 4b's `start_shake_at` and the rumble).
  `SourceId`, `ReleasePolicy`, `ListenerMode`, `StopCallback`: `bt_audio`.

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `func_8009D3D8` | private `uses_state_listener(world, player) -> bool` | ported | C1 | fixed |
| F2 | `func_8009D3F8` | `on_slide_loop_end(world, source, slot: i32)` | ported (a callback) | C2 | fixed |
| F3 | `func_8009D4D8`, `func_8009D5E0` | `init_sounds` (init), `free_sounds` (free) | ported | C3 | fixed |
| F4 | `func_8009D454` | `start_source(world, player, source: Option<SourceId>, script: SoundScriptRef) -> SourceId` (EW row 1134) | ported | C4 | preferred (Q-4c5-13) |
| F5 | `func_8009D4A8` | `play_script_at_player(world, player, script: SoundScriptRef)` | ported (no caller) | C5 | fixed |
| F6 | `func_8009D658` | `play_slide_loop(world, player)` | ported | C6 | fixed |
| F7 | `func_8009DB04`, `func_8009DBF0` | `play_sound(…, sound, pitch, volume)`, `play_sound_plain(…, sound, pitch)` (EW) | ported | C7 | fixed |
| F8 | `func_8009DCCC` | private `play_on_source(…, source, sound, pitch, volume)` | ported | C8 | fixed |
| F9 | `func_8009DAAC` | `split_sound_flags(world, sound, pitch) -> (i32, f32)` | ported | C9 | fixed |
| F10 | `func_8009DE38`, `DE74`, `DEC0`, `DF18` | `play_voice` (EW), `play_voice_random_pitch`, `play_voice_random`, `play_voice_with_volume` | ported | C10 | fixed |
| F11 | `func_8009DF58`, `DF94`, `DFD4` | `play_effect`, `play_effect_with_volume`, `play_effect_random` | ported | C10 | fixed |
| F12 | `func_8009D7A4`, `D820`, `D874` | `play_hop_cycle(…, pitch_min, pitch_max)`, `play_random_cry(…, pitch)`, `play_squawk` | ported | C10 | fixed |
| F13 | `func_8009E02C` (no caller), `E058`, `E084` | `play_death_cry_full`, `play_death_cry_low`, `play_death_cry` | ported | C10 | fixed |
| F14 | `func_8009D89C`, `D940` | `play_step_cycle(…, pitch)`, private `play_on_step_source` | ported | C11 | fixed |
| F15 | `func_8009D9D4`, `func_8009DA40` | `play_step_sound(world, player, second_list: bool)` (EW row 1133) | ported; the two merged as the row has them | C11 | fixed |
| F16 | `func_8009DBB0`, `DC98` | `play_sound_random_pitch`, `play_sound_random_pitch_plain` | ported | C12 | fixed |
| F17 | `func_8009DDD0`, `DDDC`, `DE14`, `E0AC`, `E0B8`, `E0DC`, `E100` | `PlayerSounds::voice`, `place_effect_source`, `voice_playing`, `PlayerSounds::set_positional(u32)` (row 1713), `stop_step_source`, `stop_voice`, `stop_effect_source` | ported | C13 | fixed |
| F18 | `baalarm_new`, `baalarm_free` | `new_alarm`, `free_alarm` | ported | C14 | fixed |
| F19 | `_baalarm_entrypoint_3`, `func_80800294_baalarm` | `alarm_beep(world, player, previous, time)` (EW row 1136), private `set_policy` | ported | C15 | fixed |
| F20 | `_bacough_entrypoint_1`, `_2`, `_3`, `_4` | `Cough::state() -> u8` (row 1707), `Player::free_cough` (free), `init_cough` (init), `set_cough(i32)` (EW row 1137 calls it) | ported | C16 | fixed |
| F21 | `_bacough_entrypoint_5` | `update_cough(world, player)` (update) | ported | C17 | fixed |
| F22 | `_bashake_entrypoint_0`, `_1` | `impact_shake(world, player, strength, duration)`, `impact_shake_quiet(…)` (EW, new) | ported | C18 | fixed |
| F23 | `func_8009D3D0`, `baalarm_get_size`, `_bacough_entrypoint_0` | – | dropped: sizes (D-20) | – | fixed |

51 originals: 48 ported in 47 items (F15's pair merged), 3 dropped. EW
additions for 4d (R-up): `play_slide_loop`, `play_hop_cycle`,
`play_random_cry`, `play_squawk`, `play_step_cycle`, the voice and effect
variants, the death cries, `play_sound_random_pitch(_plain)`,
`place_effect_source`, the three stops, `impact_shake(_quiet)`.

## 6. The cut

Four files in `effects/`: `sounds.rs` (the root's unit), `timer_alarm.rs`,
`cough.rs`, `impact_shake.rs` (the mapping's modules). The longest
function, `func_8009DCCC` (about 50 lines), is the source's settings in
order; no helper beyond C9.

## 7. Idioms

- The stop callback (C2) is registered with the audio's callback id
  (`bt_audio::sfx::StopCallback`); its argument is the slot as an `i32`.
- A source id is `SourceId`; the original's byte is its range (O4 where
  the block tests 0).
- C10's draws come before the call in the C's argument order; keep them in
  separate statements in that order.
- `func_8009D4A8`, `DDD0`, `DE14`, `E0B8`, `E02C` have no caller: their
  docs end "No caller in the game (decomp dd255b2)" (§0.4).

## 8. Names (ids N…)

| Original | Name |
|---|---|
| the sources at +0x00 … +0x04 | `step_source`, `loop_source`, `voice_source`, `effect_source`, `spare_source` |
| +0x1C | `positional` |
| `func_8009DAAC` | `split_sound_flags` |

## 9. For the specification and the adapter

The group's rules: §0.4. This unit:

- State: the blocks; S2's tables; the player's position and
  transformation; the generator's seed.
- Run for real: the generator (its draws in the C's order),
  `StateMachine::current_has` with trait 2, the component switches
  (level 1), group 3's step lists (`_badata_entrypoint_17`, `_19`; level
  2, the `ba/data` overlay loaded).
- Stubs: every `SoundWorld` and `SoundWorldAdditions` call (in order, with
  the source ids); `is_noticeable` (`LifecycleWorld`, a 0/1 result:
  `random_bool`, O13); 4b's `start_shake_at` and the rumble (C18). The
  slide loop's stop callback (C2) is a case of its own with the slot as
  its argument.
- Thresholds: C15's beep edges and the one-second bound; C17's wait at 0;
  C6's pitch clamp at both ends; C11's list end.
- Specials: C9's flag on Dragon Kazooie; C16's states 0–3; C18's indices
  (in range only; unit tests for the panics).

## 10. Considered and rejected

- **One `play` function with a source enum** for the voice and effect
  variants: 4d calls them by name (about 200 calls); each is a line.
- **`start_source` keeping `description: u32`:** the argument is a sound
  script in ROM; 4a's `SoundScriptRef` is the port's (Q-4c5-13).

## 11. Open questions (this unit's)

- **Q-4c5-13. `start_source`'s signature (row 1134).** The interface has
  `(player, source: i32, description: u32) -> i32 [D]`; the source is a
  sound source's id (0: set up a new one) and the description a ROM sound
  script. Recommended: `(player, source: Option<SourceId>, script:
  SoundScriptRef) -> SourceId` (O4 for the 0; the script as 4a group 1's
  T-W7, O14, as `SoundWorld::run_sound_script` takes it). One caller
  needs care: the squash (`pose` C6) passes a step script at an offset
  into one blob, and its tail case points past the third step; the
  reference must express a blob and an offset (T-W7 is provisional, 4a's
  to define). Assumed: the recommendation in the declaration; the EW
  method's form follows the answer.
  **Answered (2026-11-18, P2-73, P2-97):** typed: `start_source(world, player, source: Option<SourceId>, script: SoundScriptRef) -> SourceId`, `SourceId` being `bt_audio::sfx::SourceId`; the script reference as blob plus offset (T-W7).
- **Q-4c5-15. `rumble_fading`'s third parameter (row 1009; with group
  2's Q-4c2-2).** The motor passes three floats (start, end, time) to
  `bt_input`; the row types the third `fade: i32`. Recommended: `(player,
  start: f32, end: f32, time: f32)`.
  (The assumption of a door taking the third float's bits is void: P1-09.)
  **Answered (2026-11-18, P1-09):** one `rumble(world, player, RumbleRequest)`; `_bamotor_entrypoint_1` is `RumbleRequest::Fading` with `f32` fields (4c-2's F19 confirms it); the door `rumble_fading` goes.

## 12. Checks

- [x] The C of all 51 functions read in full; each once in §5.
- [x] Stop points: none; wraps: C13's byte, C16's byte.
- [x] Thresholds: C6, C11, C15, C17 (§9).
- [x] Pointers into tables: the cycles and the shake rows by index [O14];
      the step lists by group 3's tables.
- [x] Flags and closed sets: O1, O2, O4, O10 per field.
- [x] No `&mut` output (C9 returns).
- [x] Grep: `SourceId`, `ReleasePolicy`, `ListenerMode`, `StopCallback`
      in `bt_audio` (used); no player sound type.
- [x] Declarations compile.
- [x] The sound calls: 4a group 1's `SoundWorld` (F-W6) for the six it
      declares; `SoundWorldAdditions` for the rest (names this group's,
      to be confirmed by 4a group 1, 4c §5.2.2).
- [x] §9 against `VERIFICATION` §3–§4 and §0.4.
- [ ] Not checked: the random generator's call names against
      `bt_core::math::rng`.
