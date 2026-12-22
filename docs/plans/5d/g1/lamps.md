# Plan: world::environments::grunty_industries::{lamps, fans, smoke} (from ch/factory/light.c, ch/factory/prop.c, ch/factory/smoke.c, decomp FORK)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5d-1 (2026-12-22):** §2 compared with the C and with main;
> rows C2, C3, C5, C6, C8, C9, C12 to C20 corrected where they misread a
> callee, a caller or an order. The fan's kernel (C20) is **not** the
> lamp's: F10 and F20 do not merge (§5, §12). §2 and §5 name the originals
> in full. Main's item and the reach (rule 19a) of every callee:
> `tannoy.md` §0.4; where a row's word differs, §0.4 wins. The bundles are
> the narrow `LampsServices`, `FansServices`, `SmokeServices`. Q-PC5d1-1
> to -3 are answered in §11 (D-W5-101). Record:
> `claude-workspace/wave5/coord/plancheck/PC_5d-1.md`.

Group sections: `tannoy.md` §0, §11.

## 1. Summary

**Lamps** (0x3A7): spinning warning lamps with two lights each, a colour
by variant, powered by `SET_POWER` (Quality Control, the trash
compactor); on map 0x10D an alarm sounds while they power up. **Fans**
(0x3B2, 0x3B3): wind, whoosh and engine sounds, stopped by a cutscene
(0x45) or `Message::DISMISS`; the **depot door** (0x4FE) is a 5a-1 sliding
door that goes once flag 0x18C is set. **Smoke**: puffs on a random
timer. Three modules; the lamp's and the fan's vertex kernels are
`MeshKernel::ScaleAlpha(f32)` and `MeshKernel::SetAlpha(u8)` (group §0.2).

## 2. Contract (ids C…)

| Id | Original (callers) | Reads / writes | Calls (in order) | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chfactorylight_entrypoint_0` | – | lamp descriptor | – | – | – | – | – | – |
| C2 | `func_8080000C_chfactorylight` first update | – | **C8**, `set_draw_layer(2)` | none | – | none | – | – | [D] K&R `s32` without a value: ignored |
| C3 | `func_80800038_chfactorylight` update | state, timer, `target_yaw` (intensity), local words 3, 7, block 0, `presentation` zone byte | the spin (rotation.z += word 7 · dt · intensity, wrapped by `normalize_degrees`); POWERING_UP: intensity := remap of the timer, done → ON; per light its angle turns; out of the view (`current_view_sees_sphere`), or zone byte set and `environment_zone_flag` clear → the light keeps its place and colour; else `set_light_position`, `set_light_colour` with colour × intensity; map 0x10D, ON or POWERING_UP: the alarm: word 3 `count_down_repeating` → `play_packed_positional_sound` with the pitch from the intensity; the mesh kernel on the frame flag (`run_mesh_kernel(groups, 1, MeshKernel::ScaleAlpha(intensity))`) | **the alarm pitch's conversion** (remap × 1023 to `u32`, then packed) | the packed word | the pitch's shift into the packed word | intensity 0, 0.5, 1; maps 0x10D and other | – | – |
| C4 | `func_80800408_chfactorylight` on remove | block 0 lights | two `free_light` | none | – | none | – | – | – |
| C5 | `func_8080057C_chfactorylight` message | activity bit 15 (set-up latch: main's `ActivityFlags::activated`, D-W5-101), state, timer | `SET_POWER`: latch clear → C9, latch set; map 0x10D: POWERING_UP or, with the argument off, **OFF**, and timer 5, alarm 1.3; another map: ON / OFF by the argument; `set_light_lit` of both lights; 1; `ACTIVATED` → C9 (no latch test), 1; other 0 (no `PRE_DRAW` arm) | none | the argument as 0 / 1 | none | arg 0, 1 | – | – |
| C6 | `func_808006B8_chfactorylight` draw | – | ON / POWERING_UP: `set_env_colour` by colour × intensity; `set_draw_distance_of`, `draw_with_hook(standard_pre_draw)` | **three tint conversions** (`s32` of colour × intensity) | – | none | intensity [0, 1] | – | – |
| C7 | `func_80800778_chfactorylight` colour (C3, C6) | – | the `LampColour` row → `IntRgb` | none | – | none | 0..7 | – | O6: the C's out-array is the return value |
| C8 | `func_80800830_chfactorylight` (C2) | position | `map_segment_hit` from the lamp along its yaw → snap position, `sync_marker_rotation`; the yaw is **not** changed | none | – | none | hit, no hit | – | – |
| C9 | `func_808008E4_chfactorylight` set-up (C5, both arms) | `kind_value` (colour), local word 7, block 0 | colour := variant − 0x32 clamped 0..7; **random** spin 200..300; two `allocate_light`, `set_light_colour`, `set_light_position`, `set_light_radii_pair`; flag 0x1BD decides the state on map 0x10D; `set_light_lit` | none | – | none | variants below 0x32, 0x32..0x39, above | – | – |
| C10 | `chfactorylight_entrypoint_1` kernel | the vertices' alpha | alpha × intensity | **the alpha's conversion** (`u32`, stored as a byte) | – | none | alpha 0, 255; intensity 0, 1 | – | – |
| C11 | `chfactoryprop_entrypoint_0`, `chfactoryprop_entrypoint_1`, `chfactoryprop_entrypoint_2` | – | fan, big fan, depot door descriptors | – | – | – | – | – | – |
| C12 | `func_80800024_chfactoryprop` fan first update | local words 3, 7, rotation.x | words 3 and 7 := 1, `set_tint_from_ambient`, `set_prop_flag`, rotation.x := the start angle | none | – | none | – | – | – |
| C13 | `func_80800070_chfactoryprop` fan update | state, local word 4, rotation | speed above 0: kind 0x3B2 → C17, else C18; speed 0 → `stop_loop_sound`; RUNNING: spin at speed, C16; STOPPING: speed decays (`approach`), 0 → STOPPED; then `run_mesh_kernel(groups, 1, MeshKernel::SetAlpha(alpha))` on the fan's groups, the alpha from C20 | none | – | none | the kind id read from the 11-bit field | – | – |
| C14 | `func_808001D8_chfactoryprop` on remove | loops, sources | `stop_source` on the first bytes of local words 0 and 1 | none | – | none | – | – | – |
| C15 | `func_80800214_chfactoryprop` message | state, speed, loops, flag 0x18C | `MAP_LOADED` (0x49, P1-02) with `cutscene_runs(0x45)` (the argument is not read) → STOPPING (+ pod shot for 0x3B2); `DISMISS` (0x4F) → STOPPING; `ACTIVATED` → handles 0, local word 5 clear; flag 0x18C set, `cutscene_runs(0x45)` and `ending_cutscene_runs` both false → STOPPED, speed 0; else speed 400; returns 0 | none | – | none | – | – | – |
| C16 | `func_80800324_chfactoryprop` wind (C13) | local words 1 (loop byte), 5 (gust) | kind 0x3B2 only: the gust eased in word 5; **the player pushed** by it (`main_player_next_position` → `main_player_move_to`); the loop in word 1's byte (`update_source`), its volume by remap (`set_source_volume`) | **the volume's conversion** (`s32` of the remap) | – | none | distances at the remap's ends | – | – |
| C17 | `func_80800674_chfactoryprop` engine (C13) | `unk5F` (engine source), local words 0 (whoosh byte), 3, 6 (whoosh timer), 7 | the muffling level by the player's floor flags (word 7 eased into word 3); the engine: `run_sound_script`, pitch, `set_source_volume` by remap × speed; word 6 `count_down_repeating` → `new_one_shot` into word 0's byte with a **random** pitch: `set_default_volume`, `set_default_pitch`, `run_sound_script` | **three conversions** (the remap's volume, the product with the speed, the default volume) | – | none | – | – | – |
| C18 | `func_80800988_chfactoryprop` depot volume (C13) | – | maps 0x10F / 0x110 → the remap from the player's or, in a cutscene, the current view's position; `set_source_volume(volume eased by the speed)`; word 3 is not read | **the volume's conversion** | – | none | maps 0x10F, 0x110, other | – | [G] on another map `volume` is uninitialised: the placement walk first; only the two maps → panic `"fans: depot volume off maps 0x10F/0x110"` with a DEVIATIONS row (glitch candidate, P1-10) |
| C19 | `func_80800B44_chfactoryprop` depot door first update | – | `set_prop_flag`, `door::make_sliding(0, 90, 200, options 0x20, flag 0x18C)`; made → `set_open_delay(2.25)`, `set_event_cutscene(0, 0x45)`, `use_sound_preset(0xC)`; 0x18C set and cutscene 0x45 not running → `mark_for_deletion` | none | – | none | – | – | – |
| C20 | `chfactoryprop_entrypoint_3` kernel | vertices' alpha | one alpha computed from the fan's speed (`remap_cosine_eased`), stored in **every** vertex | **the alpha's conversion** | – | none | speeds at the remap's ends | – | – |
| C21 | `chfactorysmoke_entrypoint_0` | – | descriptor | – | – | – | – | – | – |
| C22 | `func_8080000C_chfactorysmoke` smoke first update | timer | **random** 0.55..0.65 | none | – | none | – | – | – |
| C23 | `func_80800044_chfactorysmoke` update | state, timer | state 1 and `step_timer` → C24, re-randomise | none | – | none | – | – | – |
| C24 | `func_808000A8_chfactorysmoke` puff (C23) | – | `emit_particles` (ROM script, count 4) | none | – | none | – | – | [D] returns `int` without a value |

Exceptions: O6 at C7 (out-array → return). No O7.

## 3. State

| Original | What | Rust |
|---|---|---|
| lamp `target_yaw` | intensity (a float) | view `intensity` (T26) |
| lamp local words 3, 7 | alarm timer, spin | T2 `LampLocal` |
| lamp block 0 (0x1C) | lights, angles, colour | T1 `LampBlock` |
| lamp `kind_value` | colour code | `LampColour` |
| lamp activity bit 15 | set-up latch | `ActivityFlags::activated` on main (D-W5-101) |
| fan local words 0 (byte), 3, 4, 5, 6, 7 | whoosh source, muffling level, speed, gust, whoosh timer, muffling target | T4 `FanLocal` |
| fan `unk5F`, local byte +0x1C | engine source, wind loop | 4a's field; `FanLocal::wind_loop` (word 1's byte) |
| initialised data | colours, sounds, smoke script | `LampsData`, `FansData`, `SmokeData` |

## 4. Types

Compiled in `lamps.rs`, `fans.rs`, `smoke.rs`: `LampBlock`, `LampLocal`,
`LampColour(u8)` [O2: 8 codes, clamped at set-up], `LampsData`,
`lamp_state {ON 1, OFF 2, POWERING_UP 3}`; `FanLocal`, `FansData`,
`DepotMap {Upper, Lower}`, `fan_state {RUNNING, STOPPING, STOPPED}`;
`SmokeData`.

## 5. Functions

| Id | Original | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chfactorylight_entrypoint_0` | `lamp_entry` / `_info` | pub | C1 | fixed |
| F2 | `func_8080000C_chfactorylight` | `lamp_first_update` | hook | C2 | fixed |
| F3 | `func_80800038_chfactorylight` | `lamp_update` | hook | C3 | fixed |
| F4 | `func_80800408_chfactorylight` | `lamp_on_remove` | hook | C4 | fixed |
| F5 | `func_8080057C_chfactorylight` | `lamp_on_message` | message hook | C5 | fixed |
| F6 | `func_808006B8_chfactorylight` | `lamp_draw` | draw hook | C6 | fixed |
| F7 | `func_80800778_chfactorylight` | `fn lamp_colour(world, actor) -> IntRgb` | private | C7 | preferred [O6] |
| F8 | `func_80800830_chfactorylight` | `fn snap_to_wall(world, actor)` | private | C8 | preferred |
| F9 | `func_808008E4_chfactorylight` | `fn set_up(world, actor)` | private | C9 | preferred |
| F10 | `chfactorylight_entrypoint_1` | `fn lamp_alpha_kernel(intensity: f32) -> MeshKernel`: `MeshKernel::ScaleAlpha(intensity)`; the alias stays here | private | C10 | preferred |
| F11 | `chfactoryprop_entrypoint_0`, `chfactoryprop_entrypoint_1`, `chfactoryprop_entrypoint_2` | `fan_entry`, `big_fan_entry`, `depot_door_entry` (+ `_info`) | pub | C11 | fixed |
| F12 | `func_80800024_chfactoryprop` | `fan_first_update` | hook | C12 | fixed |
| F13 | `func_80800070_chfactoryprop` | `fan_update` | hook | C13 | fixed |
| F14 | `func_808001D8_chfactoryprop` | `fan_on_remove` | hook | C14 | fixed |
| F15 | `func_80800214_chfactoryprop` | `fan_on_message` | message hook | C15 | fixed |
| F16 | `func_80800324_chfactoryprop` | `fn wind(world, actor)` | private | C16 | preferred |
| F17 | `func_80800674_chfactoryprop` | `fn engine_sound(world, actor)` | private | C17 | preferred |
| F18 | `func_80800988_chfactoryprop` | `fn depot_volume(world, actor)` | private | C18 | preferred |
| F19 | `func_80800B44_chfactoryprop` | `depot_door_first_update` | hook | C19 | fixed |
| F20 | `chfactoryprop_entrypoint_3` | `fn fan_alpha_kernel(speed: f32) -> MeshKernel`: `MeshKernel::SetAlpha` of the alpha computed from the speed; the alias stays here | private | C20 | preferred |
| F21 | `chfactorysmoke_entrypoint_0` | `smoke_entry` / `_info` | pub | C21 | fixed |
| F22 | `func_8080000C_chfactorysmoke` | `smoke_first_update` | hook | C22 | fixed |
| F23 | `func_80800044_chfactorysmoke` | `smoke_update` | hook | C23 | fixed |
| F24 | `func_808000A8_chfactorysmoke` | `fn puff(world, actor)` | private | C24 | preferred |

26 functions (F1, F11 count 1 and 3). F10 and F20 stay two functions
(plan check): the lamp scales each vertex's alpha, the fan stores one
alpha in all of them.

## 6. The cut

Three files as §1. The lamp update (C3, about 75 lines) keeps the light
loop inline (two lights) and the alarm as a private `fn alarm(world,
actor)` (new helper).

## 7. Idioms

- C3/C5: the intensity lives in `target_yaw` (a float view, T26).
- C13: the kind id is read from the 11-bit field: `kind_id(actor)` (4a).
- C18: `volume` uninitialised on other maps: a panic after the
  placement walk (P1-10, Q-5d1-5).

## 8. Names

N1 `intensity` (lamp power level); N2 `LampColour`; N3 `wind`, `whoosh`,
`engine` (the fan's three sounds); N4 `depot_door`.

## 9. For the specification and the adapter

- C3: intensity at 0, 1 and the remap's ends; the zone byte set with the
  test true / false; maps 0x10D and not.
- C9: variants 0x31, 0x32, 0x39, 0x3A.
- C16/C17: distances at the remap's ends.
- C18: only maps 0x10F and 0x110 are drawn (the other case is [G]).
- DEVIATIONS row (P1-10): the depot fan off maps 0x10F and 0x110 panics
  where the original passes an uninitialised local; the placement walk
  shows the kind only on those two maps (glitch candidate). Were it
  placed elsewhere, the row records a fixed volume instead.

## 10. Considered and rejected

- **One fan module with Quality Control's fan**: different TU, storage
  and sounds (copies that differ).
- **`intensity` as a local field**: the C keeps it in `target_yaw`.

## 11. Open questions

- **Q-5d1-5** (fixed in `tannoy.md` §11): the depot fan's volume on a
  map other than 0x10F / 0x110. Answered there (2026-12-12, P1-10):
  the placement walk, then a panic with a DEVIATIONS row (C18).
- **Q-PC5d1-1 (plan check).** The form and names of the lamp's and the
  fan's vertex kernels (C3, C10, C13, C20).
  **Answered (provisional, D-W5-101, 2026-12-22):** `MeshKernel::ScaleAlpha(f32)`
  (the same variant as 5d-2's, D-W5-100) and `MeshKernel::SetAlpha(u8)`
  (shared with 5a-4's `chlinkpipefan`), the value computed before the
  run; whichever unit lands first adds the variant. Compared with 5d-2's
  two callbacks in `powerhutwity.c`: the same rule (byte to float, times
  the scale, truncated to `u32`, low byte stored; no rounding, no clamp).
- **Q-PC5d1-2 (plan check).** 0x4F, which stops the fans (C15).
  **Answered (provisional, D-W5-101, 2026-12-22):** `Message::DISMISS`, no
  module constant (replaces P1-03's `POWER_DOWN`; for the author).
- **Q-PC5d1-3 (plan check).** The lamp's set-up latch, +0x7C bit 15 (C5).
  **Answered (provisional, D-W5-101, 2026-12-22):** `ActivityFlags::activated`
  as applied (note for the author: over P1-17's neutral bit name).

## 12. Checks

- [x] 26 functions, each once; stop points (C3, C6, C10, C16, C17, C18, C20) filled.
- [x] Declarations compile.
- [x] F10 and F20 compared (plan check): two rules, not merged.
- [x] The fan's kernel (C20) and 5a-4's fan blade callback compared
  (P4-08): both store one alpha in every vertex, `MeshKernel::SetAlpha`.
