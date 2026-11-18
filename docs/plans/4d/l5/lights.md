# Plan: `subsystems::effects::lights` and `::electric_sparks` (group 4d L5, unit 7)

From `ch/light/demon.c` (6), `ch/light/fader.c` (5), `ch/light/halo.c`
(6) and `ch/electricfence.c` (its two shared entries); decomp `dd255b2`.
Modules `effects::lights::{demon, fader, halo}` and
`effects::electric_sparks` (crate `bt_game_core`). The group's section
(§0) and the progress note: `water_presets.md`.

## 1. Summary

Four small light effects. The **light demon** kinds are two map
markers' actors: one follows its spline path with a point light that it
creates on the spawn message and moves along each frame; the other sends
the main player interrupt 3 while a bit of the player's state is set.
The **light fader** is the shared fade-out of a point light: a helper
actor copies the light's colour and radii and scales them down over a
duration (with an optional flicker) while the light is in some view,
then frees the light and itself; during a screen transition the light is
freed at once. The **light halo** is a coloured glow drawn as a
billboard whose alpha follows an occlusion probe and fades at the
screen's edges; its spawn variant picks the colour and, below a
threshold, adds a point light. The **electric sparks** are two shared
effects of the electric fence: a zap (two particle bursts, a sound and a
light that fades through the fader) and a spark arc between two random
points of a box.

Shape: three `ActorInfo<W>` getters for the four kinds (the demon file
has two); kind state in the actor's local (R-local) and, for the fader,
`KindBlock` slot 0; the fader's start is a deferred call; the zap and
the arc are `EffectsWorld` methods (NEW), `fade_out_light` is 4d F8's.

## 2. Contract (ids C…)

Unless a row says otherwise: no wrap, nothing not observable. The light
calls are `bt_render::lighting::LightList`'s (`allocate`, `set_position`,
`set_radii`, `set_radii_pair`, `set_color`, `set_flags`, `set_lit`,
`reset_to_defaults`, `position`, `radii`, `color_or_black`, `flags`)
through `LightingWorld` (R-lower); the probe calls are
`bt_render::occlusion`'s (`new`, `set_position`, `set_tolerance`,
`unregister`, `visibility`).

| Id | Original, callers | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chlightdemon_entrypoint_0`; the registry (`ge/markersDll`) | – | – (the descriptor: update the standard `func_80102EC0`, alternative update C2, draw `func_80101870`, first update C3, spawn `func_80107C2C`, message C4; no on-remove hook) | none | – | none | – | the descriptor's data | – |
| C2 | `func_8080000C_chlightdemon`; alternative update (+0x10) | the local's light (+0x28) | `follow_path` (4a, `func_80105834`); `set_position(light, the actor's position)` [D: a third argument the callee ignores] | none | the light id as stored | none | – | – | – |
| C3 | `func_8080003C_chlightdemon`; first update | – | the path speed (`func_80105A9C`, 4a) at 650 | none | – | none | – | – | – |
| C4 | `func_80800060_chlightdemon`; message hook | writes the local's light | 0x95: `allocate`; `set_radii` (ROM radii); `set_position`; `set_color` (ROM colour); `true`; others `false` | none | `message` | none | 0x95 and another | the ROM rows by symbol | – |
| C5 | `func_808000D8_chlightdemon`; update | – | the main player (`func_800F54E4`); its state word (`func_800F581C`); bit 27 set: the interrupt 3 (`func_800F796C`) (all wave 5's player, through `PlayerWorld`) | none | the state word | none | the bit set and not | – | the C's missing return value (the update's result is unused) |
| C6 | `chlightdemon_entrypoint_1`; the registry | – | – (the descriptor: update C5, alternative update the standard, draw `func_8010A730`, spawn) | none | – | none | – | – | – |
| C7 | `chlightfader_entrypoint_0`; the registry | – | – (the descriptor: update C9, alternative update `follow_path`, draw `func_8010A730`, first update C8, spawn) | none | – | none | – | – | – |
| C8 | `func_8080000C_chlightfader`; first update | – | – (empty) | none | – | none | – | – | – |
| C9 | `func_80800014_chlightfader`; update | slot 0 (T1), the actor's timer (+0x58) | `step_timer` (`bt_core::time`): done; the fade = `remap_clamped(timer, 0, duration, 1, 0.1)`; flag 1: the current radii = start × (1 − fade); flag 2: `scale_int_rgb(current, start, 1 − fade)`; `copy_int_rgb(tint, current)`; flag 4: by the frame parity (`masked`) the tint × 1 or × 0.6; the viewports: two or more (`func_800A946C`): for players 0 to 7, present (`func_800F6438`) with a viewport in use (`func_800A9420`, `func_800A93F8`) whose view holds the sphere (`camera::view::sphere_is_visible`, at the cull radius): visible, stop; else `camera::current::sphere_is_visible`; visible: cull radius := current outer radius, `set_color(light, tint)`, flag 1: `set_radii`; done: `reset_to_defaults(light)`, the actor removed (`func_800FFA88`) | none (the colour's conversions in `bt_core`) | the light id; `flags` | none | flags 0 to 7; viewports 1 and 2; visible and not; done and not | – | – |
| C10 | `chlightfader_entrypoint_1`; L5 (fire, electric sparks), 4c, wave 5 (23 TUs) | – | a transition (`transition_objects::main_is_active`): `reset_to_defaults(light)`; else the deferred call (kit `_chbaddiesetup_entrypoint_3`) of C11 with the light, the duration's bits and the flags; 0 | none | the duration as float bits [D: the C declares `s32`] | none | the transition on and off | – | – |
| C11 | `chlightfader_entrypoint_2` [D: the duration arrives as bits]; the deferred call of C10 | writes slot 0; the actor's timer | `position(light)`; the fader 0x33C spawned there; `flags(light)` stored [unread]; twice: `color_or_black`, `radii` into the start and the current sample; the light, duration, flags; cull radius := the current outer radius; the actor's timer := duration | none | – | none | – | – | the light's flags, stored and never read |
| C12 | `func_80800000_chlighthalo` [D: K&R]; update | the local's probe (+0x34) | a probe: its `set_position` at the actor's position | none | the probe byte | none | probe 0 and not | – | – |
| C13 | `func_80800030_chlighthalo` [D: K&R]; on remove (+0x28) | the probe | a probe: `unregister`, the byte := 0 | none | – | none | – | – | – |
| C14 | `func_80800068_chlighthalo`; draw | the probe, the actor's scale, alpha (+0x9B), colour (+0x98 to +0x9A), the drawn bit (+0x64 bit 20) | `visibility(probe, the current viewport, 0, screen)` (the result −1, 0 or 1); −1 with the drawn bit: the edge fades x and y (−1 past the margin, `remap_clamped` inside it, 1 else); **fade_y not −1** (tested twice; fade_x never): the target = (fade_x + fade_y) × 0.5 × 255, result 1, break; else (and −1 without the bit) on to 0: the target = alpha × 0.3, result 1 if it is not 0; 1: the target 255; alpha := (alpha + target) >> 1; result 1: the 2.5D draw's setup (kit `_subaddiedraw25d_entrypoint_0`), the combine mode, the primitive colour, the alpha, `draw_billboard` of the kind's sprite at the position with the scale; the drawn bit := result is 1 | **the two targets' conversions** (`truncate_to_i32`) | `alpha` | **G: the target can be negative** (fade_x −1); `(alpha + target) >> 1` then the byte (`as u8`, a wrap) | each result; the margin's bands in x and y; fade_x −1 with fade_y in range | – | – |
| C15 | `func_80800448_chlighthalo` [D: K&R]; message hook | writes the local's light (+0x24), the probe, the yaw, the drawn bit, alpha | 0x95: the colour by the variant (+0x74 bits, the code's colours; variants 50 to 57 and 60 to 67, others the default); the kit's colour (`_subaddiefade_entrypoint_11`); variant < 60 and `func_800BF8E4` > 0: the ROM radii × scale, `allocate`, `set_color`, `set_position`, `set_flags(5)`, `set_radii`, `set_lit(1)`; the probe (`new(1)`), its position, yaw + 50, `set_tolerance(50)`; drawn bit 0, alpha 0; `true`; others `false` | none | `message`; the variant | none | each variant band; 59/60; the count 0 and 1 | the ROM radii by symbol | – |
| C16 | `func_80800630_chlighthalo`; first update | – | – (empty) | none | – | none | – | – | – |
| C17 | `chlighthalo_entrypoint_0`; the registry | – | – (the descriptor: update C12, alternative update `follow_path`, draw C14, on remove C13, first update C16, spawn, message C15) | none | – | none | – | – | – |
| C18 | `chelectricfence_entrypoint_1`; wave 5 (10 TUs) | – | `create_from_script(pos, pos, 1, 3, the ROM script)`, the same with 12 and a second script; the kit's quick sound (`_subaddieaudioquick_entrypoint_2`, ROM row); `allocate`; `set_position`; `set_color` (ROM colour); `set_radii_pair(300, 600)`; C10 (0.8 s, flags 5) | none | – | none | – | the ROM rows by symbol | C10's result (dropped) |
| C19 | `chelectricfence_entrypoint_2`; wave 5 (2) | – | **random** (`bt_core::math::rng`, five draws in order): `chance(0.5)` for the z side, then x and y of `from`, x and y of `to` (`next_float_in`); both turned by the actor's yaw and moved to its position; dir = to − from, length 400; scale = distance / 500; the emitter of slot 0x12 (`move_slot_emitter`); `run_script(emitter, from, 0, 1.8, the ROM script)`; `set_velocity_box` with dir twice; `set_lifetime_range(scale, scale)`; `spawn(1)` | **dir's three conversions** (`truncate_to_i32`; NaN when `from` = `to`) | – | `as i16` | from = to; the box flat in z | – | – |

**Exceptions.** O6: none. O7: none (C8 and C16 are empty hooks of their
own descriptors; kept, see §10). O9: none.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the demon's local +0x28 (the light) | game state | `DemonLocal { light: LightId }` (R-local) |
| the fader's slot 0 (`LightFadeState`, 0x3C bytes) | game state | `LightFade` (T1) |
| the halo's local +0x24 (light), +0x34 (probe byte) | game state | `HaloLocal { light: LightId, probe: u8 }` (R-local) |
| the actor's +0x64 bit 20 | 4a's field | L1: `halo_drawn` (4a g2's actor bits; a demand, as unit 6's `kind_value`) |
| the actor's +0x74 variant bits, +0x98 to +0x9B colour and alpha | 4a's fields | 4a's names |
| the descriptors, light rows, scripts, sound rows | ROM content | by symbol (O14) |

## 4. Types (ids T…)

- **T1 `LightFade`** (`KindState`, fixed): `light: LightId`, `duration:
  f32`, `flags: FadeFlags`, `light_flags: LightFlags` (+0x0C, unread),
  `cull_radius: f32`, `start: FadeSample`, `current: FadeSample`.
- **T2 `FadeSample`**: `radii: [f32; 2]`, `colour: IntRgb` (the C
  declares floats; the stores and reads are integer vectors).
- **T3 `FadeFlags(pub i32)`** [O2]: `RESIZE = 1`, `DIM = 2`, `FLICKER =
  4`; the callers pass literals (grep of the 23 TUs and fire's two
  calls; no table, no pointer).
- **T4 `HaloVisibility`** [O2 newtype of the probe's result]: `HIDDEN =
  -1`, `PARTLY = 0`, `SEEN = 1`.
- Real: `LightId`, `LightFlags`, `IntRgb`, `DeferredHook<W>`.

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chlightdemon_entrypoint_0` | `demon::light_demon_entry<W>() -> ActorInfo<W>` | ported | C1 | fixed |
| F2 | `func_8080000C_chlightdemon` | private `follow_path_with_light` | ported | C2 | fixed |
| F3 | `func_8080003C_chlightdemon` | private `light_demon_first_update` | ported | C3 | fixed |
| F4 | `func_80800060_chlightdemon` | private `light_demon_on_message` | ported | C4 | fixed |
| F5 | `func_808000D8_chlightdemon` | private `interrupt_player_on_state` | ported | C5 | fixed |
| F6 | `chlightdemon_entrypoint_1` | `demon::player_interrupt_entry<W>() -> ActorInfo<W>` | ported | C6 | fixed |
| F7 | `chlightfader_entrypoint_0` | `fader::light_fader_entry<W>() -> ActorInfo<W>` | ported | C7 | fixed |
| F8 | `func_8080000C_chlightfader` | private `light_fader_first_update` (empty) | ported | C8 | fixed |
| F9 | `func_80800014_chlightfader` | private `fade_light(world, actor)` (helper `light_in_view`) | ported | C9 | fixed |
| F10 | `chlightfader_entrypoint_1` | `fader::fade_out_light(world, light, duration: f32, flags: FadeFlags) -> i32`; 4d F8's `EffectsWorld::fade_out_light` forwards | ported | C10 | fixed |
| F11 | `chlightfader_entrypoint_2` | `fader::fade_out_light_later<W>(world, arguments: &[u32])` (a `DeferredHook<W>`) | ported | C11 | fixed |
| F12 | `func_80800000_chlighthalo` | private `move_halo_probe` | ported | C12 | fixed |
| F13 | `func_80800030_chlighthalo` | private `release_halo_probe` | ported | C13 | fixed |
| F14 | `func_80800068_chlighthalo` | private `draw_halo(world, actor, gfx)` (helper `edge_fade(screen, low, high, margin) -> f32`, once per axis) | ported | C14 | fixed |
| F15 | `func_80800448_chlighthalo` | private `light_halo_on_message` (helper `halo_colour(variant) -> [u32; 3]`) | ported | C15 | fixed |
| F16 | `func_80800630_chlighthalo` | private `light_halo_first_update` (empty) | ported | C16 | fixed |
| F17 | `chlighthalo_entrypoint_0` | `halo::light_halo_entry<W>() -> ActorInfo<W>` | ported | C17 | fixed |
| F18 | `chelectricfence_entrypoint_1` | `EffectsWorld::electric_zap(actor: ActorIndex, position: &Vec3)` (NEW) | ported | C18 | fixed |
| F19 | `chelectricfence_entrypoint_2` | `EffectsWorld::electric_arc(actor: ActorIndex, box_min: &Vec3, box_max: &Vec3)` (NEW) | ported | C19 | fixed |

19 originals: 19 planned, none merged, split, deferred or dropped.
`fade_out_light`'s `flags` is `FadeFlags` in the leaf and `i32` in 4d
F8 (the interface's type; the forwarding wraps it). F18's `actor` is
only handed to the kit's sound (the source of the sound).

Bounds: `LightsBounds: KindStates + ActorsWorld + FrameworkWorld +
LightingWorld + OcclusionWorld + CameraWorld + ParticleWorld +
SoundWorld + SpriteWorld + RngWorld + TimeWorld + DeferredWorld +
PlayerWorld` (the last one only for F5, R-up to wave 5's player).

## 6. The cut

`effects/lights/{demon, fader, halo}.rs`, `effects/electric_sparks.rs`.
No function over 60 lines in Rust after F9's `light_in_view` and F14's
`edge_fade`.

## 7. Idioms

- **The duration's bits** (C10, C11): the deferred call carries words;
  F10 passes `duration.to_bits()`, F11 reads `f32::from_bits`.
- **The halo's duplicated test** (C14) is one test of `fade_y`; the
  missing test of `fade_x` is the G row of §11 (reproduced, a comment
  names it).
- **The fall-through** of C14's case −1 into case 0 is an explicit
  `if` chain (no `match` fall-through in Rust).
- **The byte arithmetic** (C14): `((alpha as i32 + target) >> 1) as u8`,
  the C's arithmetic shift of a possibly negative sum, then the byte.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| N1: messages 0x95 | `SPAWNED` (the 4a message constant) |
| N2: `unk64_20` | `halo_drawn` (L1, a demand on 4a g2) |
| N3: `LightFadeState`, `LF` | T1 (one type; `LF` is the same layout) |
| N4: the variant's colours | `halo_colour`, by band (the code's literals) |

## 9. For the specification and the adapter

- State: `LightFade` with each flag; the halo's local, alpha, drawn bit
  and variants 49 to 68; the demon's light.
- Stubs: the light list (logged), the probe (−1, 0, 1 with a screen
  point), the viewports (count 1 and 2; players present or not), the
  sphere tests, the frame parity, the random generator (C19: five
  draws), the particle calls (logged), the kit's sound and colour, the
  deferred call, the spawn, the player's state word.
- Thresholds: C9's timer at 0 and at the duration; C14's margins (scale
  × 30 around 0 and the screen's right and bottom edges), alpha 0 and
  255, the negative target; C15's variant 60; C19's from = to.
- Adapter: the light ids; the deferred words; the halo's bit.
- Unit tests only: the descriptors.
- DEVIATIONS (Q-4dL5-16, P1-23): the halo's edge fade tests only
  `fade_y`; past the left or right margin the target alpha goes negative
  and the byte wraps high (a flash at the edge). Reproduced, a glitch
  candidate.
- Module doc (Q-4dL5-17, P1-23): the demon's and halo's lights are never
  freed (no on-remove hook frees them); reproduced, nothing observable.

## 10. Considered and rejected

- **One shared empty first-update hook** for the fader, halo and
  exploder: each descriptor keeps its own original's alias; three
  one-line functions cost less than a cross-module dependency.
- **`light: Option<LightId>`** in the demon's and halo's local: the
  halo's light is only made below variant 60 and never read again; the
  demon's is used without a test. Kept as stored (`LightId`), with no
  option, as unit 4's `light` field.
- **Freeing the demon's and halo's lights on removal:** neither kind has
  a hook that does; the light stays claimed. Faithful (not a bug the
  port fixes); listed in §11 as an observation.

## 11. Open questions

- **Q-4dL5-16 (G, glitch candidate). The halo's edge fade tests only
  `fade_y`.** With the halo past the left or right margin and inside
  the vertical band, `fade_x` is −1 and the target alpha becomes
  negative; the alpha's byte wraps to a high value (a flash at the edge).
  Recommended: reproduce (G), a DEVIATIONS row naming it, a glitch
  candidate.
  **Answered (2026-11-18, P1-23):** reproduce, with the G row (a DEVIATIONS row naming the wrapped alpha, a glitch candidate; §9); no fix.
- **Q-4dL5-17 (observation). The demon's and halo's lights are never
  freed** (no on-remove hook frees them; the fader's are). Recommended:
  faithful; a note in the module's doc.
  **Answered (2026-11-18, P1-23):** reproduce; nothing is observable, so a note in the module's doc names the unfreed lights.

## 12. Checks

- [x] The C of all 19 functions read in full; each once in §5.
- [x] Stop points and wraps per row (the halo's targets and byte; the
      arc's direction).
- [x] Thresholds with specials (§9); the random draws listed (C19).
- [x] Table pointers by symbol (O14); the descriptors' slots read.
- [x] Flags and closed sets: T3, T4 (O2); T3's narrowing names its
      source (literal callers, grep).
- [x] No `&mut` output.
- [x] Grep: the light list, probe, sprite, particle and rng names in the
      port (`bt_render`, `bt_core`).
- [x] Declarations compile (`src/lights.rs`).
- [ ] Not checked: the port names of `func_800A946C`, `func_800F6438`,
      `func_800A9420`, `func_800A93F8`, `func_800BF8E4` (not in the
      snapshot); the player functions of C5 (wave 5).
