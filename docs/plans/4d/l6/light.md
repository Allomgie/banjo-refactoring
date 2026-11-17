# Plan: bt_game::world::mesh_fx::{light, scroll, glow} (from overlays/id/light.c, scroll.c, glow.c, glowa.c, decomp dd255b2)

Group decisions G1 to G8 and the group's questions: `registry.md` §0, §11.

## 1. Summary

Four small mesh effects that change a mesh group's vertex colours or
texture coordinates each frame: the light flickers its brightness at
random, the scroll moves the texture's t, the glow pulses the brightness
between two limits, the glow alpha pulses the alpha and pauses between
pulses. Each is an init, an update (state step, then a kernel over the
mesh) and an empty release.

Shape: one data struct per effect (`LightEffect`, `ScrollEffect`,
`GlowEffect`, `GlowAlphaEffect`), hooks that take it by `&mut` (G1), and
pure kernels `scale_colors`, `scale_alpha`, `scroll_texture` that the
world runs through `LeafKernel` (G3).

## 2. Contract

| C | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `idlight_entrypoint_0`, `idglow_entrypoint_0` (kernels; through `_glid_entrypoint_0`) | src RGB, dst RGB | none | the float-to-integer conversion of each channel; earlier channels and vertices are stored before it | – | the byte store of the converted value (the low byte) | level from the updates: light 0.8 to 1, glow 0.3 to 1; the spec covers any float | the run's vertex slices | – |
| C1b | `idglowa_entrypoint_0` | src/dst alpha | none | as C1 for the alpha | – | as C1 | level 0 to 1 | as C1 | – |
| C1c | `idscroll_entrypoint_0` | src/dst t | none | none | – | the s16 sum (`wrapping_add`, `wrapping_sub`) | offset −8192 to 8192 from the update; spec any s16 | as C1 | – |
| C2 | `idlight_entrypoint_3` (registry H4; root T61) | `level` | `next_secondary_float_in` (one draw), then the kernel run (no frame time) | none (the kernel's own) | – | none | state any float | – | – |
| C2b | `idlight_entrypoint_2` | writes `level` | none | none | – | none | – | – | K&R without `return`; no caller reads a result [D] |
| C3 | `idscroll_entrypoint_3` | `offset`, `texture_offset`, `speed` | frame time, kernel run | the conversion of `offset` to s32 for the test and for the store; `offset` is stored before it (O7) | – | the s32 result stored as s16 (`as i16`) | speed = local id 1 to 99; spec any float | – | – |
| C3b | `idscroll_entrypoint_2` | writes `offset`, `speed` | none | the int-to-float conversion only (none stops) | local id as `int` | none | local id 1 to 99 (the mesh id minus the range start) | – | K&R, no result read [D] |
| C4 | `idglow_entrypoint_3` | `level`, `speed` | frame time, kernel run | none | – | none | – | – | – |
| C4b | `idglow_entrypoint_2` | writes `level`, `speed` | none | none | local id | none | 0 to 99 | – | [D] |
| C5 | `idglowa_entrypoint_1` (wave 5: boggy, after `idworld_entrypoint_0`) | reads `level` | none | none | – | none | – | entry index → pointer | – |
| C6 | `func_808000E8_idglowa` (2 callers in the TU) | writes `pause` (phase 2 only), then `phase` | none | none | phase 1 or 2 (literals) | none | – | – | – |
| C6b | `idglowa_entrypoint_3` | writes phase 0, `level`, `speed`, then C6 | C6 | none | local id | none | 0 to 99 | – | – |
| C7 | `idglowa_entrypoint_4` | all four fields | frame time, the pause countdown, C6, kernel run | none | – | none | state any; phase 0 reaches no branch and runs the kernel only | – | the step that ends a pulse returns before the kernel |
| C8 | the twelve release hooks (`registry.md` G7) | nothing | none | none | – | none | – | – | – |

Exceptions: C3 keeps the store of `offset` before the conversion (O7, by
stop point): stopping input, an `offset` state of 3.0e9 (or a speed and
frame time that carry it there) — the console stops at the conversion
with `offset` already stored. C1/C1b keep the per-channel order of
conversion and store (O7, by stop point): stopping input, a level of
1.0e30 with a channel above zero.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| the effects' data (in an entry or a slot) | game state | T1, T2, T3, T5 |
| none global | – | – |

## 4. Types

Declared in `workers/p4d/l6/src/light.rs`:

- **T1** `LightEffect { level: f32 }` [fixed].
- **T2** `ScrollEffect { offset: f32, texture_offset: i16, speed: f32 }`
  [fixed; +0, +4, +8].
- **T3** `GlowEffect { level: f32, speed: f32 }` [fixed].
- **T4** `GlowAlphaPhase { Unset = 0, Pulsing = 1, Paused = 2 }` [fixed O2:
  written only with the literals 0 (init), 1, 2; the update tests 1 and 2
  and has no other branch; `#[repr(i32)]`].
- **T5** `GlowAlphaEffect { phase, level, speed, pause: f32 }` [fixed].

Catalogue: T1 (`id/light.c` data), T2 (`id/scroll.c`), T3 (`id/glow.c`),
T4/T5 (`id/glowa.c`).

## 5. Functions

| Id | Original(s) | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `idlight_entrypoint_0`, `idglow_entrypoint_0` (duplicates) | `scale_colors(level, src, dst)` | fn | C1 | fixed |
| F2 | `idglowa_entrypoint_0` | `scale_alpha(level, src, dst)` | fn | C1b | fixed |
| F3 | `idscroll_entrypoint_0` | `scroll_texture(offset, src, dst)` | fn | C1c | fixed |
| F4 | `idlight_entrypoint_2` | `init_light(&mut LightEffect)` | fn | C2b | fixed |
| F5 | `idlight_entrypoint_3` | `update_light(world, light, groups, mesh)` | fn | C2 | fixed |
| F6 | `idlight_entrypoint_1`, `idscroll_entrypoint_1`, `idglow_entrypoint_1`, `idglowa_entrypoint_2` and 8 of other units (G7) | `release_nothing()` | fn | C8 | fixed |
| F7a | `idscroll_entrypoint_2` | `init_scroll(scroll, local_id)` | fn | C3b | fixed |
| F7 | `idscroll_entrypoint_3` | `update_scroll(world, scroll, groups, mesh)` | fn | C3 | fixed |
| F8 | `idglow_entrypoint_2` | `init_glow(glow, local_id)` | fn | C4b | fixed |
| F9 | `idglow_entrypoint_3` | `update_glow(world, glow, groups, mesh)` | fn | C4 | fixed |
| F10 | `idglowa_entrypoint_1` | `GlowAlphaEffect::level(&self) -> f32` | method | C5 | fixed |
| F11 | `func_808000E8_idglowa` | `GlowAlphaEffect::enter(&mut self, phase)` | private method | C6 | fixed |
| F12 | `idglowa_entrypoint_3` | `init_glow_alpha(glow, local_id)` | fn | C6b | fixed |
| F13 | `idglowa_entrypoint_4` | `update_glow_alpha(world, glow, groups, mesh)` | fn | C7 | fixed |

18 originals of the unit: 18 planned (light 4, scroll 4, glow 4, glowa 6);
merged: 2 into F1 (duplicates), 4 into F6 (with 8 of other units);
split 0; deferred 0; dropped 0.

The update hooks' world bound is `EngineWorld + ModelRenderWorld`; each
runs its kernel with `run_leaf_kernel(groups, mesh,
LeafKernel::ScaleColors(level))` and so on (G3).

## 6. The cut

Files by the mapping (G8): `light.rs` (T1, F1, F4, F5, F6), `scroll.rs`
(T2, F3, F7a, F7), `glow.rs` (T3–T5, F2, F8–F13). F1 lives in `light.rs`
and `glow.rs` calls it (duplicates merged). No long function.

## 7. Idioms

- F13: the step that ends a pulse (the level below zero) sets the pause
  and **returns**: the kernel does not run on that frame.
- F7: the wrap is one subtraction, not a modulo (the C subtracts once).

## 8. Names

| N | Original | Name |
|---|---|---|
| N1 | light/glow/glowa +0 | `level` |
| N2 | scroll +0, +4, +8 | `offset`, `texture_offset`, `speed` |
| N3 | glow +4, glowa +8 | `speed` |
| N4 | glowa +0, +0xC | `phase`, `pause` |
| N5 | `func_808000E8_idglowa` | `enter` |
| N6 | the kernels | `scale_colors`, `scale_alpha`, `scroll_texture` |

## 9. For the specification and the adapter

- Layouts: light 4 bytes, scroll 0xC (the s16 at +4 with two bytes of
  padding that nobody reads, O10), glow 8, glowa 0x10.
- Stubs: `func_800D8FF8` (frame time; `FrameTime::delta`) where it runs
  for real or is state; the rng's seed is state (R-4.7);
  `_glid_entrypoint_0` with the kernel by symbol (I19); the pause's
  `func_800F1574` (`countdown_step`) runs for real.
- Specials: light — level at and around 0.8 and 1.0 after the step;
  glow — level around 0.3 and 1.0, speed of both signs; glowa — level
  around 0 and 1, phase 0, 1, 2, pause around 0; scroll — offset around
  8192, −1, 0, and the stop input (§2).
- Fixed contexts: the rng step of the light reaches the clamps only near
  the limits: a specification file `light_clamp.toml` with level fixed at
  0.79, 0.8, 0.81, 0.99, 1.0, 1.01.

## 10. Considered and rejected

- One enum `Pulse` for glow and glowa: glowa has a pause and alpha
  only; not copies (measured, interface §6.3).
- A `bool` for the glow alpha's phase: three values are stored (O2).
- `scroll_texture` with a modulo: the C wraps by one subtraction.

## 11. Open questions

None of its own. G-level questions in `registry.md`.

## 12. Checks

- [x] C read in full; every function once in §5 (F6 lists all twelve).
- [x] Contract complete; stop points and wraps filled.
- [x] Thresholds with bands (§9), fixed contexts named.
- [x] No table pointers.
- [x] T4 O2; no flags.
- [x] O6: no `&mut` outputs beside the hooks' data (G1: the data is the
  holder's state, not an output); O9 inputs named for C1, C3.
- [x] Types grepped: `bt_core::math`, `bt_render::model`, 4b-4's scratch;
  no brightness/scroll type exists.
- [x] One representation per concept.
- [x] No long functions; ≤ 7 parameters.
- [x] No repeated block beyond F1's merge.
- [x] Names §8.
- [x] No initialised data in the unit.
- [x] No bodies, formulas or quoted C.
- [x] Ids and fixed/preferred everywhere.
- [x] No open question of its own.
- [x] Declarations compile.
