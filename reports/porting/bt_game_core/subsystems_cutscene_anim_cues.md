# Findings report: `bt_game_core::subsystems::cutscene::intro` leaves `anim_cues`, `cue_scripts` and `cue_drivers` (wave 4d, unit `l2/anim_cues`)

Port of the cue scripts of the animated cutscene characters and of the cue actions they push: 14 functions (28988 bytes) of
four TUs, `overlays/in/antab.c` (8), `in/drv_audio.c` (3), `in/drv_fx.c` (2) and `in/drv_lights.c` (1). Plan:
`plans/4d/l2/anim_cues.md` (rows C62 to C75). Files (`crates/bt-game-core/src/subsystems/cutscene/intro/`):
`anim_cues.rs` (the cue types, the traits `CueTables` and `CueServices`, `bind_template`, `run_cue_script`,
`register_cue_set`, `register_anim_cues` and the four callbacks), **`anim_cues/cue_scripts.rs`** (new, a submodule of `anim_cues`, generated: the two switches
as `story_cue_script` and `effect_cue_script`, one static `CueScript` per case), `cue_drivers.rs` (the audio, effect and
light drivers with their traits). `anim_cues.rs` declares `pub mod cue_scripts;`; `actors/framework/messages.rs` gains
`Message::CUE_STEP` (0x5A). Specifications (`verification/specs/bt_game_core/subsystems/`): `cutscene_anim_cues.toml`
(8 entries), `cutscene_cue_audio.toml` (3), `cutscene_cue_fx.toml` (2), `cutscene_cue_lights.toml` (1): one per TU
(the three drivers are one TU each, `overlays` plural in the spec). Adapter and test (`mips-runner/port_tests`):
`src/subsystems_cutscene_anim_cues.rs` (`SPEC`, `SPEC_AUDIO`, `SPEC_FX`, `SPEC_LIGHTS`, `SPECS`, `candidate`),
`tests/subsystems_cutscene_anim_cues.rs` (4 tests).

## Functions (14 originals, 14 ported, 14 oracle entries)

Every entry ran its cases with 0 traps and 0 mismatches. Oracle runs: 4 (w3-o0001 and w3-o0002 failed on the spec and
the adapter, w3-o0003 and w3-o0004 passed; the last one after the light operation was widened).

| TU | Original | Rust item | Backs `AnimSeqServices::` |
|---|---|---|---|
| `in/antab.c` | `inantab_entrypoint_0` | `cue_map_part` | `cue_map_part` |
| | `inantab_entrypoint_1` | `cue_random_duration` | `cue_random_duration` |
| | `inantab_entrypoint_2` | `cue_step_message` | `cue_step_message` |
| | `inantab_entrypoint_3` | `cue_camera_shake` | `cue_camera_shake` |
| | `inantab_entrypoint_4` | `register_anim_cues` | (the slot registration of `AnimSlotServices`) |
| | `func_80800020_inantab` | `anim_cues::cue_scripts::story_cue_script` | |
| | `func_808057BC_inantab` | `anim_cues::cue_scripts::effect_cue_script` | |
| | `func_808064DC_inantab` | `register_cue_set` (`pub`) | |
| `in/drv_audio.c` | `func_80800000_indrv_audio` | `play_cue_sound` | |
| | `func_808000BC_indrv_audio` | `play_flat_cue_sound` | |
| | `indrv_audio_entrypoint_0` | `cue_audio` | `cue_audio` |
| `in/drv_fx.c` | `func_80800000_indrv_fx` | `spawn_cue_fx` | |
| | `indrv_fx_entrypoint_0` | `cue_fx` | `cue_fx` |
| `in/drv_lights.c` | `indrv_lights_entrypoint_0` | `cue_lights` | `cue_lights` |

`func_800BFCD0` (the sky part) is not in this unit; `set_sky_part` stays with the sky.

## Helpers

Port-owned items without an original of their own: `bind_template` (fills the open marker into a `CueTemplate`, giving
the `CueAction` unit 2 pushes), `run_cue_script` (the interpreter of a `CueScript`: one `push_anim_event` per `At` step
and one per time of an `EachTime` array, in the original's order), `colour_bytes` (the top three bytes of a light
argument), `FxCue::row` (the effect table's 31 cases as a `match`), `LightCommand::light` / `LightCommand::op` (the two
halves of the command word) and the types `CueTemplate`, `CueStep`, `CueScript`, `RomTimes`, `LightArgument`,
`ShakePresetRow`, `SoundScript`, `AudioCueRow`, `FxRow`, `LightOp`.

## Deviations from the plan

- **No `Delay` step** (T17): no case of either switch sets an event's delay, so `CueStep` is `At` and `EachTime` only.
- **`register_cue_set` is `pub`** (the plan has it private): the oracle calls the registration of one set directly.
- **`inantab_entrypoint_4` and a cue character past the cue-list table**: see the glitch candidates.
- **`cue_scripts` is a submodule of `anim_cues`** (coordinator's request, so the tree check passes): `anim_cues.rs` declares
  `pub mod cue_scripts;` and the oracle reaches the two switches as `intro::anim_cues::cue_scripts::*`.
- **Narrow traits instead of `CutsceneWorld` methods**: `CueTables`, `CueServices` (anim_cues), `CuePoints`,
  `CueAudioServices`, `CueFxServices`, `CueLightServices` (cue_drivers). `yaw_between_points` and `is_angle_within`
  are methods of `CueAudioServices` (the two callees `func_800F1DF4` and `func_800F20BC` read the arcsine table of
  unit 1), not code of the port.
- **`story_cue_script` and `effect_cue_script` return `Option<CueScript>`** as planned (F60, F61); `None` is the
  switch's `default`. The two switches have disjoint case labels (84 labelled cases in the first, 22 in the second), so
  the registration's order (story first) is not observable; this is one equivalent mutant.
- **The five cue newtypes** of unit 2 got their constants and methods by `impl` blocks (never redeclared).

## C lookups

- `D_80806D5C_inantab` (the pointer table of the cue lists), `D_80806E30_inantab` (14 shake preset rows of 0x18 bytes),
  the 68 arrays of cue times of the story and effect switches (symbols in `cue_scripts.rs`, floats read through
  `CueTables::cue_time`), `D_808014A4_indrv_audio` (181 sound rows of 8 bytes: a `u16` cue and a script pointer),
  `D_80801478_indrv_audio` (the base sound script). None of their values is in the port, in a test, in a note or in
  this report: only symbol and size. The oracle gives each one as a `[[state]]` block with random content.
- The effect table of `indrv_fx_entrypoint_0` is a `switch` (31 cases: a count and the address of a particle script);
  it is code: `FxCue::row`, the script as its symbol name.
- `func_80106790` (actor of a marker), `func_800DBEFC` (bone point), `func_800EE88C` (prop position), `func_8008FFE8` and
  `func_8010FFB0` (main player camera and its pose), `func_800C4350`, `func_800C3AE0`, `func_800C3BDC` (sound source),
  `func_800DA298` (game flag), `_sulights_entrypoint_1`, `_sulights_entrypoint_3`, `func_800C8E84`, `func_800C8FE0`,
  `func_800C8D4C`, `func_800C8CB8` (lights): all callees stay stubs of the oracle and methods of the narrow traits.

## Cue times: immediates or ROM arrays, per case

An `At` step carries its time as a literal (an immediate of the original's code); an `EachTime` step reads a ROM array
by `RomTimes { symbol, count }` through the world. 235 `EachTime` steps over 68 distinct arrays (largest count 44).

- **Story switch** (`story_cue_script`), cases with immediates only: 2 to 6 and 57 (empty, no push), 11, 12, 14, 19,
  20, 21, 25, 31 to 35, 40, 42 to 54, 56, 58 to 62, 68, 74, 75, 81 to 83, 86, 87, 89 to 92, 94 to 96, 98, 99, 102, 106,
  107. Cases with arrays only: 1, 7, 8, 9, 10, 13, 15, 23, 24, 27, 28, 41, 69, 70, 88, 101. Cases with both: 16, 17,
  18, 22, 26, 29, 30, 36, 93, 100.
- **Effect switch** (`effect_cue_script`), immediates only: 37, 55, 63 to 67, 71, 76 to 79, 84, 85, 97, 103. Arrays
  only: 72, 73. Both: 38, 39, 80, 104.

## Glitch candidates

- **P1-21 stays** (sound cue without a main player): the original reads the word before the roster; the port's
  concrete world answers `main_player_camera`, no panic.
- **Cue character past the table** (`inantab_entrypoint_4`): the original indexes the pointer table of the cue lists
  without a bound; a character past it would read other overlay data as a list. Latent: the characters the game builds
  lie inside the table. The port's `CueTables` panics ("anim cue character outside the table"); the adapter does the
  same. Listed in `deviations.md`.
- **A cue set without a case** registers nothing and is no error (both switches `default` to a return).
- **A light operation past 6** does nothing (`LightOp::Other`); the operation is the whole low half of the command.
- **An effect cue past 30** spawns nothing (`FxCue::row` is `None`), as the original's `switch` has no default case.

## Mutation check

Round 1 (w3-0001): 407 mutants, 364 caught, 31 caught-panic, 2 caught-unit, 1 timeout (a removed `index += 1`, an endless
loop), 5 build-error (statements that are tail expressions; dropped from the job, ids kept), 4 survivors: m107 (mask bit
shifted out), m132 and m214 (every negative bone is the prop: equivalent) and m211 (a low byte of the light operation:
a gap, closed by a unit test and an oracle case with the operation `0x100 + n`).

Round 2 (w3-0002, `--only` the four survivors): m211 caught by the light entry (148 mismatches), m107, m132 and m214
carry `expect = "equivalent"` with their reason and survived as expected. Round 3 (w3-0003, `--only` the 51 mutants of
`cue_lights` and `LightCommand::op`): run after the last production edit (the radii of `FadeRadii` are built from
`u32` values like those of `SetRadii`, which the lint `float-as-int` asked for); its result is in the final message.
The source hash of that result is the final tree's.

## Integration note

`cue_scripts.rs` first sat beside `anim_cues.rs` and the tree check named it a module without a mapping entry; it is now
the submodule `intro::anim_cues::cue_scripts` (file `intro/anim_cues/cue_scripts.rs`), a file of a mapped module, so no
target split is needed. A round 5 (`--only` every mutant of the moved file) ran after the move.
