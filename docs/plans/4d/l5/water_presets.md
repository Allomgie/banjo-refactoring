# Plan: `subsystems::effects::water` presets and the smoke puff (group 4d L5, unit 1)

> **Progress note (group L5; kept current for a resumed run).**
> Cut (fixed, 8 units, 268 functions): 1 `water_presets.md` (15);
> 2 `sparkle_presets.md` (30); 3 `footsteps.md` (23); 4 `mumbo_magic.md`
> (41); 5 `fire.md` (34); 6 `exploders.md` (51); 7 `lights.md` (19);
> 8 `ambient_kinds.md` (55).
> Done: briefs; the section 3 documents (stage F record, 4a/4b/4c/4d and
> 5-0 interfaces, ARCHITECTURE 4.3/4.6/4.12/4.14/4.19/4.20 and the decision
> log, PORTING_GUIDE 3/6/7/8, VERIFICATION 3-4, REVIEW_CRITERIA 4-5); the
> C of all 32 TU parts (fx/*, ch/*, su/mumbofx); grep of the crates and
> types.toml. Plans written: 1 to 8 (all).
> Declarations: all eight modules in `workers/p4d/l5/src` (268 aliases,
> one per original); `cargo check` clean (no errors, no warnings).
> Next: the final report only. Questions: Q-4dL5-1 to Q-4dL5-20.
> Answers applied (2026-11-18): Q-4dL5-1 to -20 (P2-22, P2-110, P2-06,
> P2-23, P2-131, P2-94, P2-111, P1-16, P1-22, P2-167, P3-19, P1-23);
> crate: `apply_magic_tint(effect, gfx: &mut DisplayList)`. Open: none.

From `fx/airbub.c` (2), `fx/ripple.c` (7), `fx/splash.c` (3),
`fx/splash25d.c` (2), `fx/dlsmoke.c` (1); decomp `dd255b2`. Modules
`subsystems::effects::water::{air_bubbles, ripple, splash, splash_25d}` and
`subsystems::effects::smoke_puff` (crate `bt_game_core`).

The group's section for all eight units of L5 (shared types, demands):
§0 below. The other units' plans: `sparkle_presets.md`, `footsteps.md`,
`mumbo_magic.md`, `fire.md`, `exploders.md`, `lights.md`,
`ambient_kinds.md`.

## 0. The group (L5)

### 0.1 Shape of the group (R-leaf)

- Every L5 function is a free function `fn f<W: …>(world: &mut W, …)` in
  its module, or a method of the two objects (T21 `MagicEffect`, T23
  `StepSounds<W>`). The kinds are `ActorInfo<W>` getters with hook
  functions (5-0 §3; the 4c-6 precedent `xxx_entry<W>() -> ActorInfo<W>`
  with the getter's alias).
- Anything outside the leaf reaches it through `EffectsWorld` (4d F8:
  the methods the interface names, plus the ones this group adds, marked
  NEW in each unit's §5). A leaf calls a leaf of another L5 unit through
  `EffectsWorld` too; it calls its own unit's functions directly.
- Leaf state in the root (`Effects`, 4b-4): only `sparkle: SparkleState`
  (unit 2). No L5 TU has a `.bss`; every other datum is kind state
  (`KindBlock`, R-block, R-local) or one of the two objects.
- Lower crates through their service traits (R-lower): `ParticleWorld`
  (4a g1, with §0.3's additions), `SoundWorld` with 4c-5's
  `SoundWorldAdditions`, `LightingWorld`, `MusicWorld`, `CameraWorld`,
  `CollisionWorld`; the kit (4a) directly; wave 5 by up-calls (R-up).
- The declarations of all units are in `workers/p4d/l5/src/`: the
  stand-ins in `standins.rs`, one module per unit.

### 0.2 Shared types

| Type | Unit | What |
|---|---|---|
| `BounceHook<W> = fn(&mut W, &Vec3)` | 1 | the four particle bounce callbacks (Q-4dL5-1) |
| `SparkleState` | 2 | the gold sparkle's shared slot (the root's field) |
| `StepSounds<W>` (T23), `StepHook<W>`, `StepSurface` | 3 | the footstep sounds |
| `MagicEffect` (T21), `MagicMode` | 4 | the Mumbo spell's sparkles |
| `ExploderOptions`, `DustKind` | 6 | the exploder's options and dust kinds (wave 5 passes them) |
| `FadeFlags` | 7 | the light fade's flags (`fade_out_light`; 4d F8 keeps `i32`) |
| `AppearFlags`, `AppearKind` | 8 | the appear effect's flags and row (wave 5 passes them) |
| real: `EmitterId`, `SlotId`, `LightId`, `SourceId`, `FootstepSound`, `Rng`, `DisplayList`, `ActorInfo<W>`, `ActorHook<W>`, `MessageHook<W>`, `ActorIndex`, `MarkerId`, `Message` | – | the port's own (grep: `bt_render`, `bt_audio`, `bt_core`, `bt_game_core`) |

### 0.3 Demands of the group

- **On 4b-4 (the root `effects`):** the field `Effects::sparkle:
  SparkleState` (unit 2); the forwarding of every `EffectsWorld` method
  this group adds (each unit's §5, "NEW") to the leaf's function; no
  other field.
- **On 4a g1 (`ParticleWorld`, R-lower):** `run_particle_script` returns
  the emitter it ran on (Q-4dL5-3); `spawn_particles(emitter, count)` and
  `emitter_mut(emitter)` as 4c-5 declared them; the bounce hook of
  Q-4dL5-1 (`set_bounce_hook`).
- **On bt_render (through the coordinator):** Q-4dL5-1.
- **On 4c-5:** its `smoke_emitter` is the interface's `spawn_smoke_puff`;
  its entries 2, 9, 11, 12 of `fx/step` are `StepSounds::set_foot`,
  `EffectsWorld::play_plain_step`, `play_step_variant`,
  `play_plain_step_variant` (unit 3); its hooks take the record (unit 3,
  Q-4dL5-6).
- **On wave 5 (5-0 §5.3):** the exploder API and the other methods wave
  5 calls are named in units 2 to 8 (§5 of each, "NEW").

## 1. Summary

The water presets: air bubbles in a box that pop into ripples at a
ceiling height, ripples of five sizes on a water surface, splashes that
leave ripples where their drops land, a flat splash moved towards the
camera, and the smoke puff. Each is a short sequence of calls into the
particle system: the emitter of a fixed shared slot, its settings, and
one or two particle scripts (ROM content).

Shape: free functions in five small modules; no state. The two bounce
callbacks are one `BounceHook<W>` function; the presets that return an
emitter return `EmitterId`.

## 2. Contract (ids C…)

Unless a row says otherwise: no random draw, no wrap, nothing that is
not observable. "slot n" is `ParticleWorld::slot_emitter(n)`; "script" is
a ROM particle script (`ParticleScriptRef`, O14).

| Id | Original, callers | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `fxairbub_entrypoint_0`; the bounce of C2's emitter | – | C5 with size 0 at the bounce's position [D: the C passes one argument; the position is the callback's second argument, left in its register] | none | – | none | any position | the hook's position | which particle bounced |
| C2 | `fxairbub_entrypoint_1`; 4b-4 root (`spawn_player_air_bubbles`), 4d submarine, wave 5 (7 kinds) | – | slot 2; `set_max_y(ceiling)`; `set_box_range(-h, 0, -h, h, 0, h)`; the bounce hook C1; the script at the position with `scale`; returns the emitter [D: declared `void`; the last call's result stays in `v0`; 4b-4 reads it] | the conversions of `ceiling` and of `±half_size` to `s16` (float to `int` first: `truncate_to_i32`) | – | the narrowing to `i16` after each truncation (`as i16`) | `half_size` 0 to a few hundred; `ceiling` a water height | – | – |
| C3 | `func_80800000_fxripple`; C4 | the position (in and out) | `water != 0`: the position's y + 1; else `snap_to_map(position, 50)` (4b-2), none: false; then `surface_below(position, &mut height)` (4b-2; G4 there: always false) | none | `water` tested against 0 only | none | `water` 0 and not 0; a map below and none | – | the surface word stays 0 (G4 of 4b-2) |
| C4 | `func_80800094_fxripple` [D: K&R, three arguments]; C5 to C8 | – | C3 on a copy; false: no emitter; y + 3; slot 3; `set_water_source(surface, y)` or `(0, 0)` (the first is dead while G4 stands); the common ripple script at the position; the size's script; the emitter | the conversion of y to `s16` in the dead branch; **the size's index**: outside 0 to 4 the original reads past its table of five scripts (O5: panic "ripple size outside the table", a G row) | `size` as it comes | the `i16` narrowing (dead branch) | sizes 0 to 4 (the callers' literals, wave 5's too) | the size's script by index (O14) | – |
| C5 | `fxripple_entrypoint_0`; C1, C10, 4c-4 movement, unit 8 (drips), wave 5 (4) | – | C4 with water 0; an emitter: `spawn_particles(emitter, 1)` | as C4 | as C4 | none | as C4 | – | – |
| C6 | `fxripple_entrypoint_1` [D: declared with one argument, passes three]; 4b-4 root | – | C4 with the caller's `flags` as `water`; then spawn 1 | as C4 | `flags` tested against 0 | none | the player's water flags | – | – |
| C7 | `fxripple_entrypoint_2`; no caller | – | C4 with water 0, no spawn | as C4 | as C4 | none | as C4 | – | – |
| C8 | `fxripple_entrypoint_3` [D: passes its three registers]; no caller | – | C4 with the caller's `flags`, no spawn | as C4 | as C6 | none | as C6 | – | – |
| C9 | `fxripple_entrypoint_4`; no caller | – | slot 3; `set_origin_height(height)` | the conversion of `height` (float to `s16`: `truncate_to_i32`) | – | `as i16` | any height | – | – |
| C10 | `fxsplash_entrypoint_0`; the bounce of C12's emitter | – | C5 with size 0 at the bounce's position [D as C1] | none | – | none | any position | as C1 | as C1 |
| C11 | `fxsplash_entrypoint_1`; wave 5 (Humba Wumba) | – | C12 with size 20; the second burst's script on its emitter | as C12 | – | as C12 | any position | – | the result: declared `int`, no `return` [D]; no caller reads it |
| C12 | `fxsplash_entrypoint_2`; 4b-4 root, 4c-4 movement, 4c-5 animation, wave 5 (2); C11 | – | slot 1; `set_box_range(-size, 0, -size, size, 0, size)`; `set_min_y(position.y)`; the bounce hook C10; the splash script at the position; the emitter (Q-4b4-20) | the conversions of `-size`, `size`, `position.y` (`truncate_to_i32`) | – | `as i16` after each | `size` 10 to 100 (the callers' literals) | – | – |
| C13 | `fxsplash25d_entrypoint_0` [D: passes its first register only]; 4c-4 movement, wave 5 (3) | – | C14 with the position; `spawn_particles(emitter, 1)` | as C14 | – | none | – | – | – |
| C14 | `func_8080002C_fxsplash25d`; C13 | – | a copy; `surface_at(copy)` (4b-2: the surface 0, the height the snapped y or the copy's); y = height + 14; the camera's position (`func_800E3980`); the flat direction to the camera scaled to 20 (`bt_core` vector length); added; slot 4; `set_water_source` when the surface is not 0 (dead, G4); the script; the emitter | the dead branch's conversion only | – | none | the camera straight above the point (the flat direction is zero) | – | – |
| C15 | `fxdlsmoke_entrypoint_0`; 4d player states, 4d submarine, unit 2 (egg), 4c-5 dust (2) | – | slot 8; the smoke script at the position, scale 1; the emitter | none | – | none | any position | – | – |

**Exceptions.** O6: none (no output parameter; C3 changes the copy it is
given, as 4b-2's `snap_to_map` does). O7: C1 and C10 are the same call
(C5 with size 0): one function with both aliases (a merge, F1). O9: none
(no store lies before a stop point: the stops are in the arguments of a
setter).

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the scripts of each TU (`.data`) | ROM content | `ParticleScriptRef` constants by symbol (O14) |
| the five ripple size scripts (a table of pointers in `fx/ripple`) | ROM content | `RIPPLE_SIZE_SCRIPTS: [ParticleScriptRef; 5]` (O14) |
| the slots 1, 2, 3, 4, 8 | code literals | named constants (N2) |

No global, no `.bss`.

## 4. Types (ids T…)

- **T1 `RippleSize(pub i32)`** [O2, O5] (fixed): the index into the five
  scripts. The C keeps any `int`; outside 0 to 4 C4 panics (a G row: the
  original reads past the table). The source of the narrowing: the
  callers' literals, all 0 to 4.
- **T2 `BounceHook<W> = fn(&mut W, &Vec3)`** (the group's; Q-4dL5-1).
  Fixed for the leaf's side; the mechanism is bt_render's.
- Real types used: `EmitterId` (`bt_render::particles::manager`), `Vec3`,
  `ParticleScriptRef` (4a g1).

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `fxairbub_entrypoint_0`, `fxsplash_entrypoint_0` | `water::ripple_where_landed<W>(world, position: &Vec3)` (a `BounceHook<W>`) | merged (identical) | C1, C10 | fixed |
| F2 | `fxairbub_entrypoint_1` | `air_bubbles::spawn_air_bubbles<W>(world, position, half_size: f32, ceiling: f32, scale: f32) -> EmitterId`; `EffectsWorld::spawn_air_bubbles` with the result | ported | C2 | fixed |
| F3 | `func_80800000_fxripple` | private `ripple::find_water_surface<W>(world, position: &mut Vec3, water: u32) -> bool` | ported | C3 | fixed |
| F4 | `func_80800094_fxripple` | private `ripple::ripple_at<W>(world, size: RippleSize, position: &Vec3, water: u32) -> Option<EmitterId>` [O4: none for no surface] | ported | C4 | fixed |
| F5 | `fxripple_entrypoint_0` | `ripple::spawn_ripple<W>(world, size, position)`; `EffectsWorld::spawn_ripple` | ported | C5 | fixed |
| F6 | `fxripple_entrypoint_1` | `ripple::spawn_ripple_with_flags<W>(world, size, position, flags: u32)`; 4b-4's `EffectsWorld::spawn_ripple_with_flags` | ported | C6 | fixed |
| F7 | `fxripple_entrypoint_2` | `ripple::place_ripple<W>(world, size, position)` | ported (no caller) | C7 | fixed |
| F8 | `fxripple_entrypoint_3` | `ripple::place_ripple_with_flags<W>(world, size, position, flags: u32)` | ported (no caller) | C8 | fixed |
| F9 | `fxripple_entrypoint_4` | `ripple::set_ripple_height<W>(world, height: f32)` | ported (no caller) | C9 | fixed |
| F10 | `fxsplash_entrypoint_1` | `splash::spawn_double_splash<W>(world, position)`; `EffectsWorld::spawn_double_splash` (NEW, wave 5) | ported | C11 | fixed |
| F11 | `fxsplash_entrypoint_2` | `splash::spawn_splash<W>(world, position, size: f32) -> EmitterId`; `EffectsWorld::spawn_splash` with the result | ported | C12 | fixed |
| F12 | `fxsplash25d_entrypoint_0` | `splash_25d::spawn_flat_splash<W>(world, position)`; `EffectsWorld::spawn_flat_splash` (Q-4dL5-2) | ported | C13 | fixed |
| F13 | `func_8080002C_fxsplash25d` | private `splash_25d::flat_splash_emitter<W>(world, position) -> EmitterId` | ported | C14 | fixed |
| F14 | `fxdlsmoke_entrypoint_0` | `smoke_puff::spawn_smoke_puff<W>(world, position) -> EmitterId`; `EffectsWorld::spawn_smoke_puff` | ported | C15 | fixed |

15 originals: 15 planned, 2 merged into F1, none split, deferred or
dropped. F7, F8, F9: the doc ends "No caller in the game (decomp
dd255b2)".

Bounds: `WaterBounds: ParticleWorld + CollisionWorld + CameraWorld`
(stand-ins in `standins.rs`). `spawn_air_bubbles` and `spawn_splash`
change the interface's F8 signatures (Q-4b4-20 accepted: `-> EmitterId`);
the interface's `count` of `spawn_air_bubbles` is renamed `ceiling` (its
(P), N1).

## 6. The cut

Files `effects/water/{mod, air_bubbles, ripple, splash, splash_25d}.rs`
and `effects/smoke_puff.rs`; F1 in `water/mod.rs`. No original exceeds 25
lines of C; no helper beyond F1, F3, F4, F13.

## 7. Idioms

- **K&R arguments [D].** C1, C6, C8, C10, C13 pass registers the C does
  not name; the port passes them explicitly (PORTING_GUIDE §6, category
  D). Confirmed from the assembly for C1, C6, C8 (the registers are not
  touched before the call); the porter confirms C10 and C13 the same way.
- **The results [D].** C2 and C12 end with the script's call and return
  its result; the C declares `void` or omits the `return`.
- **Dead branches.** C4's and C14's `set_water_source(surface, y)` runs
  only for a surface 4b-2's collision never finds (G4 there). Kept as the
  original has it (REVIEW §5, faithful dead code), with a comment naming
  Q-4b2-11.
- **Float to `s16`.** `truncate_to_i32` then `as i16`, each (PORTING_GUIDE
  §6); `-size` is negated before its conversion, as in the C.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| N1: the third argument of `fxairbub_entrypoint_1` | `ceiling` (the height where the bubbles pop; it goes to `set_max_y`) |
| N2: the slots 1, 2, 3, 4, 8 | `SPLASH_SLOT`, `AIR_BUBBLE_SLOT`, `RIPPLE_SLOT`, `FLAT_SPLASH_SLOT`, `SMOKE_PUFF_SLOT` |
| N3: the third argument of C3/C4 | `water` (a flags word, tested against 0) |
| N4: `func_8080002C_fxsplash25d` | `flat_splash_emitter` |
| N5: the two bounce callbacks | `ripple_where_landed` |

## 9. For the specification and the adapter

- State: none of the leaf's; the stubs carry everything.
- Stubs (in order; O13 where they answer): `slot_emitter` (an id),
  `snap_to_map` (a hit or none), `surface_below` and `surface_at` (false;
  the height as 4b-2 writes it), the camera's position, the setters,
  `run_particle_script` (the id), `spawn_particles`.
- Thresholds and specials: C3's `water` 0 and 1, a map hit and none; C4's
  size 0, 4 and 5 (the panic, in a specification file of its own); the
  conversions at ±32767.5, ±32768 (the wrap) and ±2^31 (the stop) for
  `ceiling`, `half_size`, `size`, `position.y`, `height`; C14's camera
  straight above the point (the flat direction zero) and at the point.
- Adapter: the size's script by index; the hook's identity as a value
  (the adapter logs which `BounceHook` was set).
- Unit tests only: that F1 is the hook C2 and C12 set.

## 10. Considered and rejected

- **One function per bounce callback** (two copies): identical bodies;
  merged with both aliases (PORTING_GUIDE §6).
- **Dropping C4's dead branch:** it depends on 4b-2's open Q-4b2-11;
  kept.
- **`RippleSize` as an enum of five:** the C indexes with any `int`; a
  newtype with the panic keeps the case outside the table visible (O2).
- **Returning `()` from C2 and C12** (the interface's first form): 4b-4
  reads the emitter (Q-4b4-20).

## 11. Open questions (the group's Q-4dL5-1 to 3)

- **Q-4dL5-1 (against bt_render and 4a g1). The bounce callbacks need
  the world.** bt_render's `BounceCallback = fn(&mut EmitterSettings,
  &Vec3)` has no world; the four L5 callbacks (F1; unit 8's drips) spawn
  ripples (other emitters) from inside the particle update. Options:
  (a) bt_render stores a hook value the game chooses and calls
  `ParticleEnvironment::on_last_bounce(hook, &position)` in place, the
  game's environment reaching the other emitters (the original's order
  kept; bt_render's update must let the environment reach the manager);
  (b) the update queues (hook, position) and the game runs the queue after
  the update (simpler; the new ripples' first frame moves: a DEVIATIONS
  row); (c) the presets move into bt_render. Recommended: (a).
  The leaf declares `BounceHook<W>` and sets it through
  `ParticleWorld::set_bounce_hook(emitter, Option<BounceHook<Self>>)`.
  **Answered (2026-11-18, P2-22):** (a): `bt_render` stores a hook value and calls `ParticleEnvironment::on_last_bounce(hook, &position)` in place, keeping the original's order inside the particle update.
- **Q-4dL5-2 (against the interface F8). `spawn_flat_splash`'s `size`.**
  C13 reads only the position; the second argument the interface lists
  is never read. Options: drop it (recommended; as D-20's unread
  arguments), or keep it unread.
  **Answered (2026-11-18, P2-110):** dropped; the interface's F8 follows.
- **Q-4dL5-3 (against 4a g1). `run_particle_script`'s result.** The
  presets return the emitter the script ran on; 4a declares no result.
  Recommended: `-> EmitterId` (the target's id [A: the presets' scripts
  make no standalone emitter; the porter checks]).
  **Answered (2026-11-18, P2-06):** `-> EmitterId`; the porter confirms the value from the assembly (`oracle_build/us`).

## 12. Checks

- [x] The C of all 15 functions read in full; each once in §5 (two in F1).
- [x] Stop points and wraps filled for every row (C2, C4, C9, C12: the
      conversions).
- [x] Thresholds with specials (§9).
- [x] Table pointers: the size scripts by index (O14, T1).
- [x] Closed sets and flags: T1 (O2, O5); `water` and `flags` (tested
      only).
- [x] No `&mut` output beyond C3's position (the copy it changes).
- [x] Grep: no ripple, splash or bubble type in the crates; `EmitterId`
      and `BounceCallback` exist (bt_render).
- [x] No values of initialised data; the scripts by symbol.
- [x] Declarations compile (`src/water.rs`).
- [ ] Not checked: whether the five presets' scripts make a standalone
      emitter (Q-4dL5-3's assumption); the port name of the camera's
      position (`func_800E3980`, 4b-3's).
