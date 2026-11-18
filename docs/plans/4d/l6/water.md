# Plan: bt_game::world::mesh_fx::{water, wave, wibble, flame} (from overlays/id/water.c, wave.c, wibble.c, flame.c, decomp dd255b2)

Group decisions G1 to G8 and the group's questions: `registry.md` §0, §11.
`vp.md` uses this unit's wibble wave (G5).

## 1. Summary

Four mesh effects that move vertices. The water bobs its mesh up and down
and drifts the texture; its height is also the floor for particles. The
wave runs two travelling waves over x and z, raising and shading each
vertex. The wibble ripples heights, brightness and texture from a
settings row chosen by the mesh id; the environments add a height offset
(Dippy's pool, the lake, the toxic pools). The flame cuts its mesh into
bands at large gaps in x and sways each band with its own wave while the
texture scrolls.

Shape: one data struct per effect; the wibble's wave (`WibbleWave`) and
its settings lookup and ripple are shared with `vp::wibble` (G5); the
flame's four band arrays are one table with views, because the original's
loops run one element past each array (G-2, O3).

## 2. Contract

| C | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `idwater_entrypoint_0` (per vertex, through `_glid_entrypoint_2`) | src/dst y and tc | none | none | – | y + height and tc + shift in s16 (`wrapping_add`) | any | the vertex pair | – |
| C2 | `idwater_entrypoint_1` (`core2/1E8DFA0.c` particles, through `emitter->water_source`) | reads `height` | none | none | – | none | the pointer's setter is unknown (Q-4dL6-8) | data pointer ↔ effect | – |
| C3 | `idwater_entrypoint_3` | writes all fields (time from one draw, amplitude the local id, the rise's fields zero) | `next_secondary_float_in` | none | local id | none | 0 to 99 | – | [D] |
| C4 | `idwater_entrypoint_4` | time, texture shift, rise, height | frame time; `cos_degrees`/`sin_degrees` in the C's order (six); per-vertex kernel run | the float→s16 conversions of the shift and the height; `time` and (rise) are stored before them | – | the conversions' s16 store | state any; the rise is dead in the game (its end is written only 0) and reachable by the oracle | – | – |
| C5 | `idwave_entrypoint_0` (kernel) | **dst**'s x and z (not src's), dst y, RGB, tc | `normalize_radians` ×2, `sin_radians`, `cos_radians` per vertex | per vertex: y's float→s16 conversion; the division by `span` (0/0 on a flat mesh: invalid operation [A]); the shade's float→s32 conversion; y is stored before the division | – | tc sums in s16 (`wrapping_add`); the colour's integer product and division by 255 stored as a byte | span from the init: half the mesh's height, zero for a flat mesh | – | – |
| C6 | `idwave_entrypoint_2` (no `return`) | writes every field but +0x18..+0x1F | `_glidmake_entrypoint_2` (bounds) | none | local id | none | 0 to 99 | O10: +0x18..+0x1F untouched | – |
| C7 | `idwave_entrypoint_3` | phases, time, texture shift | frame time; `cos_degrees`, `sin_degrees` (four, as the C); kernel run | the shift's conversions after `time` is stored | – | s16 store | – | – | – |
| C8 | `func_80800324_idwibble`, `func_80800000_vpwibble` | reads a settings table (ROM) | none | none | – | none | mesh id 1200 to 1699, 2100 to 2199 (id) or the vp record id | table pointer → row index (O14) | – |
| C9 | `func_80800000_idwibble`, `func_808003F0_vpwibble` (K&R) | reads the wave; writes the texture shift through its pointer | `sin_cos_radians` (one) | none | – | none | – | the out-pointer to the caller's frame (Ripple, O6) | the shift is computed only with `shifts_texture` |
| C10 | `idwibble_entrypoint_0` (kernel) | dst y, RGB, tc | C9 per vertex | the float→s16 conversion of y; the brightness's float→int conversion; the tc conversions; earlier stores before each | `height_mode` tested `== 1`, `== 2` | y sum in s16; `(c × bright) >> 8` stored as a byte | – | – | – |
| C11 | `idwibble_entrypoint_2` (registry H3, root T61; reads the host) | writes the whole state | C8, `_glidmake_entrypoint_2`, `short_to_float` ×2 | the division by the amplitude (guarded: zero becomes one), by the row's wavelength (non-zero in the ROM rows [A]) | the row's bytes | none | host 1 to 4 (G2) | the table row | – |
| C12 | `idwibble_entrypoint_3` | phase | frame time, `copy` ×2 (dead locals), `box_is_visible` unless always on, kernel | none | – | none | – | – | the copies feed nothing (the test gets the bounds unmodified) |
| C13 | `idwibble_entrypoint_4` | phase | frame time, kernel | none | – | none | **no caller in the game** | the kernel's state comes from the register (a missing argument, [D], asm checked) | – |
| C14 | `idwibble_entrypoint_5` (K&R; the environments dippy pool, lake, toxic pools) | writes `height_offset` | none | none | the s16 as it comes | none | the callers' computed heights | – | toxic pools calls it on a lookup without a NULL test (its own panic, 5-0) |
| C15 | `func_80800000_idflame` | reads `band_count`, `band_starts` | none | none | – | none | – | – | – |
| C16 | `idflame_entrypoint_0` (kernel) | dst x, tc | C15, `sin_radians` per vertex | the x's float→s16 conversion | – | tc in s16 | band index 0 to 8 (G-2) | – | – |
| C17 | `idflame_entrypoint_1` (per vertex, init) | the scratch vector `B_80800560_idflame` | none | none | – | none | – | the three words end NULL after the init | – |
| C18 | `idflame_entrypoint_3` | the whole state; the scratch vector | `_glidmake_entrypoint_3`, `_glidmake_entrypoint_2`, heap alloc, per-vertex C17, heap free, three `next_secondary_float_in` per band | the frequency's division by a draw from zero to the height (a flat mesh: the draw is 0, a stop); `band_count`, the band starts and the band's phase are stored before it | – | none | – | heap block of the vertex count × 2 (served heap, I11) | – |
| C19 | `idflame_entrypoint_4` | scroll, texture offset, phases | frame time, kernel | the scroll's float→s16 conversion after the scroll is stored | – | s16 store | – | – | – |
| C20 | `idwater_entrypoint_2`, `idwave_entrypoint_1`, `idwibble_entrypoint_1`, `idflame_entrypoint_2` | – | – | – | – | – | – | – | release hooks, merged into `light::release_nothing` (G7) |

Exceptions (O7 by stop point, each with its stopping input, O9):
- C4: `time` before the conversions. Input: amplitude 1.0e10 (the height
  leaves the s16 conversion's range).
- C5: y before the division; per vertex in order. Input: a mesh state
  with `span` 0 and `amplitude` 0 (0/0).
- C10: per vertex y, brightness, tc in order. Input: brightness scale
  1.0e30.
- C18: band data before the division. Input: bounds of zero height (the
  draw's range is [0, 0]).
- C19: scroll stored before the conversion. Input: scroll 1.0e10.

Bugs: G-2 (C15, C16, C18 run to `band_count` inclusive: with eight
bands the ninth element of each band array is the first of the next one,
and the amplitudes' ninth is the next field after the table — inside the
0xA0 bytes). Reproduced with one table and views (T9), DEVIATIONS row,
category G.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| the four effects' data | game state | T1, T2, T8, T9 |
| `D_80800770_idwibble` (six rows) | initialised data | `WibbleSettingsTable` (T5), read from the ROM at load (D-11) by the world's table store; `WibbleTables` names it |
| `B_80800560_idflame` (a vector's three words) | scratch: written at the init's start, freed and set NULL at its end; no other reader (grep of the TU and of the callers [A]) | a local `Vec<i16>`; the adapter writes the three NULL words |

## 4. Types

Declared in `workers/p4d/l6/src/water.rs`:

- **T1** `WaterEffect { texture_offset: [i16; 2], time, amplitude,
  rise_from: i16, rise_to: i16, height: i16, rise_time, rise_previous,
  rise_duration }` [fixed; the rise fields stay: the oracle sets them].
- **T2** `WaveEffect { strength, phase_x, phase_z, base_height, origin_x,
  origin_z, amplitude, span, texture_offset: [i16; 2], time }` [fixed O10:
  +0x18..+0x1F are not fields].
- **T3** `WibbleHeight { Kept = 0, AroundMiddle = 1, AroundVertex = 2 }`
  [fixed O2: written only with the literals 0, 1, 2 by the two inits].
- **T4** `WibbleSettings { wavelength, height, speed, brightness: u8,
  texture_shift: u8, id: i16 }` [fixed R-1.10, a ROM row].
- **T5** `WibbleSettingsTable { rows }` with `find` (F1) [fixed O14: the
  row by index].
- **T6** `WibbleWave` (+0..+0x33 of both wibble states) [fixed G5;
  `shades`, `shifts_texture` O1].
- **T7** `Ripple { height, texture_shift: [f32; 2] }` [fixed O6: two
  results of one evaluation; the original's out-pointer becomes a
  returned value: no stop point between].
- **T8** `WibbleEffect { wave, height_offset: i16, always_on: bool }`
  [fixed; +0x36 unused byte O10; `always_on` O1].
- **T9** `FlameEffect { scroll, speed, texture_offset: i16, band_count:
  u8, band_starts: [i16; 8], bands: [f32; 33] }` with views `phase`,
  `frequency`, `phase_speed`, `amplitude` (and `_mut`) for `0..=8`
  [fixed O3, G-2]. `FLAME_BAND_LIMIT = 8` (R-4.11: further gaps are
  ignored).

Catalogue: T1 (`WaterState`), T2, T4/T5 (`D_80800770_idwibble`,
`D_80800700_vpwibble`), T6, T8 (`WibbleData50`), T9 (`IdFlame`).

## 5. Functions

| Id | Original(s) | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_80800324_idwibble`, `func_80800000_vpwibble` (duplicates over two tables) | `WibbleSettingsTable::find(&self, id: i32) -> &WibbleSettings` | method | C8 | fixed G5 |
| F2 | `func_80800000_idwibble`, `func_808003F0_vpwibble` (duplicates) | `WibbleWave::ripple_at(&self, &[i16; 3]) -> Ripple` | method | C9 | fixed G5 |
| F3 | `idwater_entrypoint_0` | `shift_water_vertex(water, src, dst)` | fn | C1 | fixed |
| F4 | `idwater_entrypoint_1` | `WaterEffect::height(&self) -> i16` | method | C2 | fixed |
| F5 | `idwater_entrypoint_3` | `init_water(world, water, local_id)` | fn | C3 | fixed |
| F6 | `idwater_entrypoint_4` | `update_water(world, water, groups, mesh)` | fn | C4 | fixed |
| H1 | (repeated in water and wave) | `texture_shift_at(time) -> [i16; 2]` | private fn | C4, C7 | fixed O7 |
| F7 | `idwave_entrypoint_0` | `wave_vertices(wave, src, dst)` | fn | C5 | fixed |
| F8 | `idwave_entrypoint_2` | `init_wave(world, wave, local_id, groups, mesh)` | fn | C6 | fixed |
| F9 | `idwave_entrypoint_3` | `update_wave(world, wave, groups, mesh)` | fn | C7 | fixed |
| F10 | `idwibble_entrypoint_0` | `wibble_vertices(wibble, src, dst)` | fn | C10 | fixed |
| F11 | `idwibble_entrypoint_2` | `init_wibble(world, wibble, mesh_id, groups, mesh, host)` | fn | C11 | fixed G2 |
| F12 | `idwibble_entrypoint_3` | `update_wibble(world, wibble, groups, mesh)` | fn | C12 | fixed |
| F13 | `idwibble_entrypoint_4` | `update_wibble_unculled(world, wibble, groups, mesh)` | fn | C13 | fixed |
| F14 | `idwibble_entrypoint_5` | `WibbleEffect::set_height_offset(&mut self, i16)` | method | C14 | fixed |
| F15 | `idflame_entrypoint_0` | `sway_flame(flame, src, dst)` | fn | C16 | fixed |
| F16 | `idflame_entrypoint_1` | `insert_sorted_x(&mut Vec<i16>, vertex)` | fn | C17 | fixed |
| F17 | `idflame_entrypoint_3` | `init_flame(world, flame, local_id, groups, mesh)` | fn | C18 | fixed |
| H2 | (part of ep3) | `find_band_starts(flame, sorted, gap_limit)` | private fn | C18 | preferred |
| H3 | (part of ep3) | `draw_band_waves(rng, flame, height, width, local_id)` | private fn | C18 | fixed O7 |
| F18 | `idflame_entrypoint_4` | `update_flame(world, flame, groups, mesh)` | fn | C19 | fixed |
| F20 | `func_80800000_idflame` | `FlameEffect::band_of(&self, x: i16) -> usize` | method | C15 | fixed |
| – | the four release hooks | `light::release_nothing` | – | C20 | fixed G7 |

23 originals of the unit (water 5, wave 4, wibble 8, flame 6): 23 planned;
merged: F1 and F2 each with a `vp/wibble.c` duplicate (aliases here; the
vp unit counts its two as merged), four releases into G7; split: F17
into H2 and H3 (preferred and fixed); deferred 0; dropped 0. F13 ends
its doc with "No caller in the game (decomp dd255b2)".

`WaterEffect::height` is reached by `bt_render::particles` through the
interface plan's R-up row (L6 `id/water.c` 1); the holder of the pointer
is Q-4dL6-8.

## 6. The cut

Files by the mapping (G8): `water.rs` (T1, F3–F6, H1), `wave.rs` (T2,
F7–F9; uses H1 from `water.rs`), `wibble.rs` (T3–T8, F1, F2, F10–F14,
`WibbleTables`), `flame.rs` (T9, F15–F18, F20, H2, H3). The flame's init
(about 45 lines with its loops) is cut into H2 (the band starts) and H3
(the draws). H1 is the block water and wave repeat (same conversions and
stores in the same order: O7 checked).

## 7. Idioms

- F7 reads the destination's x and z for the angles (the original's
  pointer choice): with two lists that differ, the result differs.
- F16: an insertion into a sorted vector after the equal elements,
  in the iteration's order; not `sort` afterwards (the same result, but
  the plan keeps the original's per-vertex callback shape for the stub
  log of `_glid_entrypoint_2`).
- C4's rounding: half away from zero by adding or subtracting a half
  before the truncating conversion.
- F10: `height_mode` is tested with `== 1` and `== 2`; the vp copy tests
  its brightness flag with "nonzero" (copies that differ, G5).

## 8. Names

| N | Original | Name |
|---|---|---|
| N1 | water `x`, `y`, `t`, `amp`, `lo`, `hi`, `out`, `cur`, `prev`, `max` | `texture_offset`, `time`, `amplitude`, `rise_from`, `rise_to`, `height`, `rise_time`, `rise_previous`, `rise_duration` |
| N2 | wave +0 … +0x2C | `strength`, `phase_x`, `phase_z`, `base_height`, `origin_x`, `origin_z`, `amplitude`, `span`, `texture_offset`, `time` |
| N3 | wibble `bbox_min/max`, `mid_height`, `amplitude`, `uv_scale`, `bright_scale`, `phase`, `wave_k`, `phase_speed`, `bright_base`, `height_mode`, `bright_mode`, `uv_enabled`, `y_offset`, `always_on` | `low`, `high`, `middle`, `amplitude`, `texture_scale`, `brightness_scale`, `phase`, `wave_number`, `phase_speed`, `brightness_base`, `height_mode`, `shades`, `shifts_texture`, `height_offset`, `always_on` |
| N4 | flame `scroll`, `speed`, `count`, `peaks`, `phase`, `freq`, `phase_speed`, `amp` | `scroll`, `speed`, `band_count`, `band_starts`, the views `phase`, `frequency`, `phase_speed`, `amplitude` |
| N5 | `func_80800324_idwibble` / `func_80800000_vpwibble` | `WibbleSettingsTable::find` |
| N6 | `func_80800000_idwibble` / `func_808003F0_vpwibble` | `WibbleWave::ripple_at` |
| N7 | `func_80800000_idflame` | `band_of` |

## 9. For the specification and the adapter

- Layouts: water 0x20, wave 0x30, wibble 0x38, flame 0xA0; the wibble
  table as `[[rom]]` by symbol.
- Stubs: frame time; the trig functions of `bt_core::math::trig` run for
  real (`allow`); `next_secondary_float_in` runs for real (rng state);
  `_glidmake_entrypoint_2` (out-pointers: two `s16[3]` with ranges that
  include a flat box), `_glidmake_entrypoint_3` (vertex count); the
  kernel runs `_glid_entrypoint_0/2` logged by symbol (I19);
  `func_800E3D0C` (`random_bool`).
- Specials: water rise — `rise_time` below, at, above `rise_duration`,
  duration 0; uv and height at ±0.5 boundaries; wave — `span` 0, small
  and large heights; wibble — settings `height` < 0, = 0, > 0, brightness
  0 and non-zero, `texture_shift` 0 and non-zero, host 1, 2, 3, 4 (the
  `always_on` test); flame — gaps at and around the limit, 0, 7, 8, 9
  gaps (the capacity and G-2), zero height (the stop).
- Fixed contexts: the band starts depend on the vertex positions; a
  specification file `flame_bands.toml` with fixed bounds and vertex
  lists that give 0, 8 and 9 gaps above the limit.
- Unit tests: `FlameEffect`'s views at band 8 alias the next array's
  first element (G-2).

## 10. Considered and rejected

- Four separate `[f32; 8]` arrays for the flame: the ninth element would
  be out of bounds (G-2); a `[f32; 9]` each would change the layout.
- `Ripple` through `&mut [f32; 2]`: no stop point between the results
  (O6).
- One generic wibble for both TUs: copies that differ (G5).
- Dropping the water's rise as dead: the oracle sets its state; it is
  behaviour of the function.

## 11. Open questions

- **Q-4dL6-8. Who holds the water's pointer for the particles?**
  `core2/1E8DFA0.c` calls `idwater_entrypoint_1` through an emitter's
  `water_source` field; no C of the decomp (dd255b2) writes that field.
  Blocks: F4's caller only. Options: (a) plan F4 as a method on the
  effect and let `bt_render::particles` hold a `MapEffectIndex` (O14)
  that nothing sets yet; (b) defer the particle side until the setter
  is found (asm-only code or ROM data). Recommend (a).
  **Answered (2026-11-18, P2-133):** (a): F4 is a method and `bt_render` holds a `MapEffectIndex`; the coordinator searches for the setter (assembly-only code or ROM data).

## 12. Checks

- [x] C read in full; all 23 once in §5.
- [x] Contract complete; stop points and wraps filled.
- [x] Thresholds with bands; fixed contexts named (§9).
- [x] Table pointers: F1 returns a row (O14).
- [x] T3 O2; `shades`, `shifts_texture`, `always_on` O1.
- [x] O6 for T7; O7/O9 inputs for C4, C5, C10, C18, C19.
- [x] Types grepped: `bt_core::math::wave::Wave` exists and is not this
  wave (a scalar oscillator; different state and update); no wibble,
  water or flame type in the crates.
- [x] One representation: bounds as `Vec3` (the C's floats) and `[i16;
  3]` only where the C keeps shorts (vertex positions).
- [x] F17 cut into H2, H3; ≤ 7 parameters (F11 has 6).
- [x] Repeated block H1 (O7 checked).
- [x] Names §8.
- [x] The wibble table named as ROM content; no values.
- [x] No bodies, formulas or quoted C.
- [x] Ids everywhere; rejected forms §10.
- [x] Q-4dL6-8 with options.
- [x] Declarations compile.
