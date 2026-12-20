# Plan: world::environments::grunty_industries::{lamps, fans, smoke} (from ch/factory/light.c, ch/factory/prop.c, ch/factory/smoke.c, decomp FORK)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group sections: `tannoy.md` §0, §11.

## 1. Summary

**Lamps** (0x3A7): spinning warning lamps with two lights each, a colour
by variant, powered by `SET_POWER` (Quality Control, the trash
compactor); on map 0x10D an alarm sounds while they power up. **Fans**
(0x3B2, 0x3B3): wind, whoosh and engine sounds, stopped by a cutscene
(0x45) or `POWER_DOWN`; the **depot door** (0x4FE) is a 5a-1 sliding
door that goes once flag 0x18C is set. **Smoke**: puffs on a random
timer. Three modules; the lamp's and the fan's vertex kernels are the
`LeafKernel::ScaleAlpha` variant (group §0.2).

## 2. Contract (ids C…)

| Id | Original (callers) | Reads / writes | Calls (in order) | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chfactorylight_entrypoint_0` | – | lamp descriptor | – | – | – | – | – | – |
| C2 | `8080000C` first update | – | C9 | none | – | none | – | – | [D] K&R `s32` without a value: ignored |
| C3 | `80800038` update | state, timer, `target_yaw` (intensity), local words 3, 7, block 0, `presentation` zone byte | the spin (yaw += word 7 · dt); POWERING_UP: intensity := remap of the timer, done → ON; per light: zone byte set and `zone_contains` fails → skip; else position, colour × intensity, enable; map 0x10D alarm: word 3 `step_timer` → `play_packed_at` with the pitch from the intensity; the mesh kernel on the frame flag (`run_leaf_kernel(ScaleAlpha)`) | **the alarm pitch's conversion** (remap × 1023 to `u32`, then packed) | the packed word | the pitch's shift into the packed word | intensity 0, 0.5, 1; maps 0x10D and other | – | – |
| C4 | `80800408` on remove | block 0 lights | two `free_light` | none | – | none | – | – | – |
| C5 | `8080057C` message | activity bit 15 (set-up latch), state, timer | `SET_POWER`: latch once; map 0x10D → POWERING_UP or ON with timer 5, alarm 1.3; else OFF / ON by the argument; `PRE_DRAW` → pre-draw; other 0 | none | the argument as 0 / 1 | none | arg 0, 1 | – | – |
| C6 | `808006B8` draw | – | OFF / POWERING_UP: tint by colour × intensity; `standard_draw` | **three tint conversions** (`s32` of colour × intensity) | – | none | intensity [0, 1] | – | – |
| C7 | `80800778` colour (C3, C6) | – | the `LampColour` row → `IntRgb` | none | – | none | 0..7 | – | O6: the C's out-array is the return value |
| C8 | `80800830` (C9) | position, yaw | `cast_to_wall` → snap position, yaw from the normal | none | – | none | hit, no hit | – | – |
| C9 | `808008E4` set-up (C2) | `kind_value` (colour), local word 7, block 0 | colour := variant − 0x32 clamped 0..7; **random** spin 200..300; two `new_light`, layer, radii; C8; flag 0x1BD decides the state on map 0x10D | none | – | none | variants below 0x32, 0x32..0x39, above | – | – |
| C10 | `chfactorylight_entrypoint_1` kernel | the vertices' alpha | alpha × intensity | **the alpha's conversion** (`u32`, stored as a byte) | – | none | alpha 0, 255; intensity 0, 1 | – | – |
| C11 | `chfactoryprop_entrypoint_0` / `_1` / `_2` | – | fan, big fan, depot door descriptors | – | – | – | – | – | – |
| C12 | `80800024` fan first update | local words 0, 4, loops | handles 0, speed by C14 | none | – | none | – | – | – |
| C13 | `80800070` fan update | state, local word 4, rotation | RUNNING: spin at speed, C15, C16; STOPPING: speed → 0 then STOPPED, `stop_loops`; kind 0x3B2 → C17 | none | – | none | the kind id read from the 11-bit field | – | – |
| C14 | `808001D8` on remove | loops, sources | `stop_loops`, sources freed | none | – | none | – | – | – |
| C15 | `80800214` message | state, speed, loops, flag 0x18C | `MAP_LOADED` (0x49, P1-02) 0x45 → STOPPING (+ pod shot for 0x3B2); `POWER_DOWN` → STOPPING; `ACTIVATED` → handles 0, flag 0x18C and cutscene 0x45 not running → STOPPED, speed 0, else speed 400; returns 0 | none | – | none | – | – | – |
| C16 | `80800324` wind (C13) | the whoosh source byte | the player's distance → `volume` by remap; `set_next_volume`, `play_quick` | **the volume's conversion** (`s32` of the remap) | – | none | distances at the remap's ends | – | – |
| C17 | `80800674` engine (C13) | `unk5F` (engine source) | `source_at`; volume by remap, then × speed fraction; pitch | **two conversions** (the remap's `s32`, then the product's) | – | none | – | – | – |
| C18 | `80800988` depot volume (C13) | – | maps 0x10F / 0x110 → the remap; `set_default_volume(word 3 × volume)` | **the conversion of word 3 × volume** | – | none | maps 0x10F, 0x110, other | – | [G] on another map `volume` is uninitialised: the placement walk first; only the two maps → panic `"fans: depot volume off maps 0x10F/0x110"` with a DEVIATIONS row (glitch candidate, P1-10) |
| C19 | `80800B44` depot door first update | – | `door::make_sliding(0, 90, 200, options 0x20, flag 0x18C)`; made → `set_move_time(2.25)`, `set_event_cutscene(0, 0x45)`, `use_sound_preset(0xC)`; 0x18C set and cutscene 0x45 not running → `mark_for_deletion` | none | – | none | – | – | – |
| C20 | `chfactoryprop_entrypoint_3` kernel | vertices' alpha | alpha × level | **the alpha's conversion** | – | none | as C10 | – | – |
| C21 | `chfactorysmoke_entrypoint_0` | – | descriptor | – | – | – | – | – | – |
| C22 | `8080000C` smoke first update | timer | **random** 0.55..0.65 | none | – | none | – | – | – |
| C23 | `80800044` update | state, timer | state 1 and `step_timer` → C24, re-randomise | none | – | none | – | – | – |
| C24 | `808000A8` puff (C23) | – | `emit_particles` (ROM script, count 4) | none | – | none | – | – | [D] returns `int` without a value |

Exceptions: O6 at C7 (out-array → return). No O7.

## 3. State

| Original | What | Rust |
|---|---|---|
| lamp `target_yaw` | intensity (a float) | view `intensity` (T26) |
| lamp local words 3, 7 | alarm timer, spin | T2 `LampLocal` |
| lamp block 0 (0x1C) | lights, angles, colour | T1 `LampBlock` |
| lamp `kind_value` | colour code | `LampColour` |
| lamp activity bit 15 | set-up latch | `activity_bit_15` (group §0.2, L1) |
| fan local words 0 (byte), 4 | whoosh source, speed | T4 `FanLocal` |
| fan `unk5F`, local byte +0x1C | engine source, loop | 4a's field; `FanLocal` (word 1's byte: the porter names it from the C) |
| initialised data | colours, sounds, smoke script | `LampsData`, `FansData`, `SmokeData` |

## 4. Types

Compiled in `lamps.rs`, `fans.rs`, `smoke.rs`: `LampBlock`, `LampLocal`,
`LampColour(u8)` [O2: 8 codes, clamped at set-up], `LampsData`,
`lamp_state {OFF 1, ON 2, POWERING_UP 3}`; `FanLocal`, `FansData`,
`DepotMap {Upper, Lower}`, `fan_state {RUNNING, STOPPING, STOPPED}`;
`SmokeData`.

## 5. Functions

| Id | Original | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chfactorylight_entrypoint_0` | `lamp_entry` / `_info` | pub | C1 | fixed |
| F2 | `8080000C_chfactorylight` | `lamp_first_update` | hook | C2 | fixed |
| F3 | `80800038` | `lamp_update` | hook | C3 | fixed |
| F4 | `80800408` | `lamp_on_remove` | hook | C4 | fixed |
| F5 | `8080057C` | `lamp_on_message` | message hook | C5 | fixed |
| F6 | `808006B8` | `lamp_draw` | draw hook | C6 | fixed |
| F7 | `80800778` | `fn lamp_colour(world, actor) -> IntRgb` | private | C7 | preferred [O6] |
| F8 | `80800830` | `fn snap_to_wall(world, actor)` | private | C8 | preferred |
| F9 | `808008E4` | `fn set_up(world, actor)` | private | C9 | preferred |
| F10 | `chfactorylight_entrypoint_1` | `pub fn scale_alpha_kernel(alpha: u8, intensity: f32) -> u8`, run as `LeafKernel::ScaleAlpha` | pub | C10 | preferred |
| F11 | `chfactoryprop_entrypoint_0`..`_2` | `fan_entry`, `big_fan_entry`, `depot_door_entry` (+ `_info`) | pub | C11 | fixed |
| F12 | `80800024_chfactoryprop` | `fan_first_update` | hook | C12 | fixed |
| F13 | `80800070` | `fan_update` | hook | C13 | fixed |
| F14 | `808001D8` | `fan_on_remove` | hook | C14 | fixed |
| F15 | `80800214` | `fan_on_message` | message hook | C15 | fixed |
| F16 | `80800324` | `fn wind(world, actor)` | private | C16 | preferred |
| F17 | `80800674` | `fn engine_sound(world, actor)` | private | C17 | preferred |
| F18 | `80800988` | `fn depot_volume(world, actor)` | private | C18 | preferred |
| F19 | `80800B44` | `depot_door_first_update` | hook | C19 | fixed |
| F20 | `chfactoryprop_entrypoint_3` | `pub fn fan_alpha_kernel(alpha: u8, level: f32) -> u8` (`ScaleAlpha`) | pub | C20 | preferred |
| F21 | `chfactorysmoke_entrypoint_0` | `smoke_entry` / `_info` | pub | C21 | fixed |
| F22 | `8080000C_chfactorysmoke` | `smoke_first_update` | hook | C22 | fixed |
| F23 | `80800044` | `smoke_update` | hook | C23 | fixed |
| F24 | `808000A8` | `fn puff(world, actor)` | private | C24 | preferred |

26 functions (F1, F11 count 1 and 3). F10 and F20 may merge into one
`scale_alpha` if the porter finds the two kernels equal (they differ in
where the level comes from: the actor's intensity vs the fan's level;
the per-vertex rule is the same): merge preferred, the two aliases on
the one function.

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

## 12. Checks

- [x] 26 functions, each once; stop points (C3, C6, C10, C16, C17, C18, C20) filled.
- [x] Declarations compile.
- [ ] Not checked: whether F10 and F20 are bit-identical (the porter);
  whether `ScaleAlpha` and 5a-4's `FanBladeAlpha` are one callback
  (P4-08, the porter).
