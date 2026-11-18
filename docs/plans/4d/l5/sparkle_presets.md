# Plan: `subsystems::effects::{sparkle, generic_presets, egg_effects}` (group 4d L5, unit 2)

From `fx/sparkle.c` (4), `fx/spgold.c` (3), `fx/twinkle.c` (3),
`ch/sparkle.c` (2), `fx/genlist.c` (4), `fx/egg.c` (14); decomp
`dd255b2`. Crate `bt_game_core`. The group's section (§0) and the
progress note: `water_presets.md`.

## 1. Summary

The sparkle presets: a gold sparkle on a shared slot that the particle
cache reserves and releases, with a second script per sparkle kind (21
kinds, some without one); twinkles (one particle of a sprite); the
ambient sparkle kind that drops sparkles around an actor on the camera's
side; four getters of generic particle scripts; and the egg effects: a
burst per egg kind and the trails of the eggs (sprites, slots, velocity).

Shape: free functions; one piece of leaf state (`SparkleState`, the gold
slot, a field of the root's `Effects`); one kind (`ambient_sparkle_entry`).

## 2. Contract (ids C…)

Unless a row says otherwise: no wrap, no stop point, nothing that is not
observable. "slot n" is `ParticleWorld::slot_emitter(n)`; "script" is a
ROM particle script (O14).

| Id | Original, callers | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `fxsparkle_entrypoint_0`; no caller | – | the integer vector to floats (`bt_core`); C2 | none | – | none | any | – | – |
| C2 | `fxsparkle_entrypoint_1`; 4c-6 eggs (misc), 4c-6 taxi pack (3), 4d washing machine, 4b-4 gold hoard, wave 5 (13 kinds) | the kind's preset (ROM table of 21 scripts, some none) | C5 at the position [D: K&R, the position passed through]; a preset: its script on C5's emitter at the position | **the kind's index**: outside 0 to 20 the original reads past the table (O5: panic "sparkle kind outside the table", a G row) | `kind` as it comes | none | the callers' literals (0 to 20) | the preset by index (O14) | – |
| C3 | `fxsparkle_entrypoint_2`; bt_render's cache (`CacheEnvironment::sparkle_init`, in `group_init`) | – | C4 | none | – | none | – | – | – |
| C4 | `fxspgold_entrypoint_0`; C3 | `SparkleState::gold_slot` | `release(gold_slot)` (bt_render's cache) | none (the cache panics for a number above its table; the slot is the cache's own answer) | – | none | a reserved slot; `SlotId::NONE` (never reserved) | – | – |
| C5 | `fxspgold_entrypoint_2`; C2 | `gold_slot` | the cache's `emitter(gold_slot)`; the gold script at the position, scale 1; its emitter [D: declared `void`] | none | – | none | as C4 | – | – |
| C6 | `fxsparkle_entrypoint_3` [D: passes four registers; the callee reads none]; bt_render's cache (`sparkle_free`, in `group_free`) | – | C7 | none | – | none | – | – | – |
| C7 | `fxspgold_entrypoint_1`; C6 | writes `gold_slot` | `reserve(capacity)` (the code's capacity) | none | – | none | a free slot; a full cache (`SlotId::NONE`) | – | the result [D: declared `int`, no `return`; no caller reads it] |
| C8 | `fxtwinkle_entrypoint_0`; wave 5 (5) | – | C9 with the gold sparkle's sprite (a code literal) | as C9 | – | none | – | – | – |
| C9 | `fxtwinkle_entrypoint_1`; 4d freeze (combat, 2), wave 5 (2) | – | `add_emitter(1)` (bt_render's manager); the twinkle script at the position; `set_asset(sprite)`; `spawn_particles(1)` | none | `sprite`: its low 16 bits (the C narrows to `short`) | the narrowing (`as u16`, raw) | asset ids (the callers' literals) | – | – |
| C10 | `fxtwinkle_entrypoint_2`; wave 5 (2) | – | as C9 with the second twinkle script | none | as C9 | as C9 | as C9 | – | – |
| C11 | `func_80800000_chsparkle`; the update (+0x0C) of the ambient sparkle kind | the actor's position | **random**: an integer in 0..5 (the sprite's row of a ROM table of five), then the yaw's offset in −90..90, then the height in 0..120 — three draws, in this order; `add_emitter(1)`; `set_asset(the row's sprite)`; the camera's position; the end point 200 below the actor; the angles from the actor to the camera; the point 40 away at the yaw plus the offset; the script from the point to the end point | none | – | none | the camera at the actor (angles of a zero vector) | the sprite's row (O14) | – |
| C12 | `chsparkle_entrypoint_0`; the registry | – | – (the descriptor: ROM content) | none | – | none | – | the descriptor's data | – |
| C13 | `fxgenlist_entrypoint_0`; wave 5 (stone pillars) | – | – | none | – | none | – | – | – |
| C14 | `fxgenlist_entrypoint_1`; wave 5 (jiggy) | – | – | none | – | none | – | – | – |
| C15 | `fxgenlist_entrypoint_2`; wave 5 (5 explosives) | – | – | none | – | none | – | – | – |
| C16 | `fxgenlist_entrypoint_3`; no caller | – | – | none | – | none | – | – | – |
| C17 | `func_80800000_fxegg`; C18 | the burst table (ROM: kind, sprite, slot rows, ended by kind 0) | – (a search; an unknown kind falls back to kind 1) | **the original never ends** when kind 1 is missing: the ROM's table has it (checked); the port panics "egg burst table lacks kind 1" (a G row) | `kind` compared as it comes | none | the egg kinds of the callers; a kind the table lacks | the table's rows | – |
| C18 | `fxegg_entrypoint_0`; 4c-6 eggs (common), wave 5 (dragon brothers) | – | C17; C19 with the row's sprite and slot; `set_origin(emitter, position)`; `spawn_particles(5)` | none | – | none | each kind; an unknown kind | – | – |
| C19 | `func_8080009C_fxegg`; C18 | – | slot (the row's); `set_asset_type_from(sprite)`; the burst script at the position, to the position, with `scale`; its emitter [D: no `return`, the last call's result] | none | – | none | – | – | – |
| C20 | `func_808000F8_fxegg`; C21, C22, C24 | – | `set_asset(sprite)`; the trail script at the position with `scale` | none | – | none | – | – | – |
| C21 | `fxegg_entrypoint_1`; 4c-6 (normal, ice), wave 5 | – | slot 0xC; C20 with the first trail sprite; the emitter | none | – | none | – | – | – |
| C22 | `fxegg_entrypoint_2`; as C21 | – | slot 0xB; C20 with the second trail sprite; the emitter | none | – | none | – | – | – |
| C23 | `func_808001CC_fxegg`; C24 | – | the flame script at the position with `scale` | none | – | none | – | – | – |
| C24 | `fxegg_entrypoint_3`; 4c-6 (fire), wave 5; and `fxegg_entrypoint_4`; 4c-6 (clockwork) | – | ep3: slot 0x13, C23; ep4: slot 0x21, C20 with the clockwork sprite; the emitter | none | – | none | – | – | – |
| C25 | `fxegg_entrypoint_5`; 4c-6 (grenade, proximity), wave 5 (2) | – | C15 of unit 1 (`spawn_smoke_puff` through `EffectsWorld`) [D: called without its argument: the position in the register]; a velocity: scaled by 0.15, `set_velocity_box` (the scaled velocity with y + 60 and y + 100); the puff script at the position, to the position, with `scale`; the emitter | the six conversions to `s16` (`truncate_to_i32`; the fifth is converted to `int` only, the callee narrows it) | – | `as i16` after each | the velocity none and some | – | – |
| C26 | `fxegg_entrypoint_6`; 4c-6 (golden), wave 5 | – | slot 0x17; `set_velocity_box(v, v)`; `set_asset(the golden sprite)`; the golden script; the emitter | the six conversions (`truncate_to_i32`) | – | `as i16` | any velocity | – | – |
| C27 | `func_80800410_fxegg`; C28 | – | `set_velocity_box(v, v)`; `set_asset(sprite)`; the moving trail script with `scale` | as C26 | – | as C26 | – | – | – |
| C28 | `fxegg_entrypoint_7` (slot 0xB, the second sprite) and `fxegg_entrypoint_8` (slot 0xC, the first sprite); 4c-6 (normal) | – | the slot; C27 | as C26 | – | as C26 | – | – | – |

**Exceptions.** O6: none. O7: C21, C22 and C24's ep4 differ in the slot
and the sprite only, C28's two in the same two values: each pair is one
private helper with the slot and the sprite as arguments (C20, C27 are
those helpers in the original already); no further helper. O9: none.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_80127115 + 0xB` (core `.bss`, written only by `fx/spgold`) | game state | `Effects::sparkle: SparkleState` (T1), the root's field (demand on 4b-4) |
| the 21 sparkle presets, the gold, twinkle, burst, trail, flame, puff, golden scripts; the five sprites of the ambient sparkle; the four generic scripts | ROM content | `ParticleScriptRef` constants and ROM tables by symbol (O14) |
| the egg burst table (kind, sprite, slot) | ROM content | `EggBurstTable` (T3): the rows read from the ROM |
| the ambient sparkle's descriptor | ROM content | `KindDataRef` of the kind's entry (5-0 K2) |
| the slots, sprites, capacities, distances | code literals | named constants (N) |

## 4. Types (ids T…)

- **T1 `SparkleState { pub gold_slot: SlotId }`** (fixed): `Default` is
  `SlotId::NONE` (the `.bss`'s zero), O4 not needed (bt_render's
  `SlotId::NONE` is the original's 0, a valid entry of the table).
- **T2 `SparkleKind(pub i32)`** [O2, O5] (preferred): the index into the
  21 presets; the panic outside 0 to 20 (the source of the narrowing: the
  callers' literals). `EffectsWorld::spawn_sparkle` keeps the interface's
  `kind: i32` and converts.
- **T3 `EggBurstRow { kind: i16, sprite: i16, slot: i16 }`** and
  `EggBurstTable` (fixed): the ROM rows, read at run time (PORTING_GUIDE
  §8); `burst_row(kind) -> EggBurstRow` (C17).
- **`ambient_sparkle_entry<W>() -> ActorInfo<W>`**: update C11, the
  alternative update 4a's `follow_path`, nothing else (draw and spawn are
  the framework's own, filled from the ROM descriptor).
- Real: `SlotId`, `EmitterId` (bt_render), `ParticleScriptRef` (4a g1).

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `fxsparkle_entrypoint_0` | `sparkle::spawn_sparkle_at_int<W>(world, position: &IntVec3, kind: SparkleKind)` | ported (no caller) | C1 | fixed |
| F2 | `fxsparkle_entrypoint_1` | `sparkle::spawn_sparkle<W>(world, position, kind: SparkleKind)`; `EffectsWorld::spawn_sparkle` | ported | C2 | fixed |
| F3 | `fxsparkle_entrypoint_2`, `fxspgold_entrypoint_0` | `sparkle::release_gold_sparkle_slot<W>(world)` (the cache's `sparkle_init` forwards to it) | merged (a call through) | C3, C4 | fixed |
| F4 | `fxspgold_entrypoint_2` | private `sparkle::gold_sparkle_at<W>(world, position) -> EmitterId` | ported | C5 | fixed |
| F5 | `fxsparkle_entrypoint_3`, `fxspgold_entrypoint_1` | `sparkle::reserve_gold_sparkle_slot<W>(world)` (the cache's `sparkle_free` forwards to it) | merged (a call through) | C6, C7 | fixed |
| F6 | `fxtwinkle_entrypoint_0` | `sparkle::spawn_gold_twinkle<W>(world, position)`; `EffectsWorld::spawn_gold_twinkle` (NEW, wave 5) | ported | C8 | fixed |
| F7 | `fxtwinkle_entrypoint_1` | `sparkle::spawn_twinkle<W>(world, position, sprite: i32)`; `EffectsWorld::spawn_twinkle` | ported | C9 | fixed |
| F8 | `fxtwinkle_entrypoint_2` | `sparkle::spawn_slow_twinkle<W>(world, position, sprite: i32)`; `EffectsWorld::spawn_slow_twinkle` (NEW, wave 5) (P: "slow" from the script's use; the porter renames from its content) | ported | C10 | preferred |
| F9 | `func_80800000_chsparkle` | private `sparkle::update_ambient_sparkle<W>(world, actor: ActorIndex)` (an `ActorHook<W>`) | ported | C11 | fixed |
| F10 | `chsparkle_entrypoint_0` | `sparkle::ambient_sparkle_entry<W>() -> ActorInfo<W>` | ported | C12 | fixed |
| F11 | `fxgenlist_entrypoint_0` to `_3` | `generic_presets::{pillar_debris_script, jiggy_script, explosion_script, unused_preset_script}() -> ParticleScriptRef`; `EffectsWorld::` the same three with callers (NEW, wave 5) | ported (4) | C13 to C16 | preferred (names) |
| F12 | `func_80800000_fxegg` | private `egg_effects::burst_row<W>(world, kind: i32) -> EggBurstRow` | ported | C17 | fixed |
| F13 | `fxegg_entrypoint_0` | `egg_effects::spawn_egg_burst<W>(world, kind: i32, position, scale: f32)`; `EffectsWorld::spawn_egg_burst` | ported | C18 | fixed |
| F14 | `func_8080009C_fxegg` | private `egg_effects::burst_emitter<W>(world, sprite: i16, slot: i16, position, scale) -> EmitterId` | ported | C19 | fixed |
| F15 | `func_808000F8_fxegg` | private `egg_effects::trail_on<W>(world, emitter, position, sprite: u16, scale)` | ported | C20 | fixed |
| F16 | `fxegg_entrypoint_1`, `_2`, `_4` | `egg_effects::{spawn_egg_trail_slot12, spawn_egg_trail_slot11, spawn_clockwork_egg_trail}<W>(world, position, scale) -> EmitterId`; `EffectsWorld::` the same | ported (3) | C21, C22, C24 | preferred (names) |
| F17 | `func_808001CC_fxegg` | private `egg_effects::flame_on<W>(world, emitter, position, scale)` | ported | C23 | fixed |
| F18 | `fxegg_entrypoint_3` | `egg_effects::spawn_fire_egg_flame<W>(world, position, scale) -> EmitterId`; `EffectsWorld::spawn_fire_egg_flame` | ported | C24 | fixed |
| F19 | `fxegg_entrypoint_5` | `egg_effects::spawn_egg_smoke<W>(world, position, velocity: Option<&Vec3>, scale) -> EmitterId`; `EffectsWorld::spawn_egg_smoke` | ported | C25 | fixed |
| F20 | `fxegg_entrypoint_6` | `egg_effects::spawn_golden_egg_trail<W>(world, position, scale, velocity: &Vec3) -> EmitterId`; `EffectsWorld::spawn_golden_egg_trail` | ported | C26 | fixed |
| F21 | `func_80800410_fxegg` | private `egg_effects::moving_trail_on<W>(world, emitter, position, velocity, sprite: u16, scale)` | ported | C27 | fixed |
| F22 | `fxegg_entrypoint_7`, `_8` | `egg_effects::{spawn_moving_egg_trail_slot11, spawn_moving_egg_trail_slot12}<W>(world, position, velocity: &Vec3, scale)`; `EffectsWorld::` the same | ported (2) | C28 | preferred (names) |

30 originals: 30 planned (F11 4, F16 3, F22 2), 2 pairs merged by call
through (F3, F5: the `fxsparkle` entry is a call to the `fxspgold` one;
one function with both aliases), none split, deferred or dropped. F1 and
`unused_preset_script`: "No caller in the game (decomp dd255b2)".

The interface's `spawn_egg_effect_1` to `_8` (their (P)) are renamed:
1 `spawn_egg_trail_slot12`, 2 `spawn_egg_trail_slot11`, 3
`spawn_fire_egg_flame`, 4 `spawn_clockwork_egg_trail`, 5 `spawn_egg_smoke`,
6 `spawn_golden_egg_trail`, 7 `spawn_moving_egg_trail_slot11`, 8
`spawn_moving_egg_trail_slot12`; `value` is `scale` (it is the script's
scale). The two trails of the normal and ice eggs keep the slot in the
name because their sprites have no names yet (L1: renamed when the asset
catalogue names them).

Bounds: `SparkleBounds: EffectsState + ParticleWorld + SharedEmitterWorld
+ CameraWorld + RngWorld + EffectsWorld` (stand-ins).

## 6. The cut

`effects/sparkle.rs` (F1 to F10), `effects/generic_presets.rs` (F11),
`effects/egg_effects.rs` (F12 to F22). No original over 25 lines.

## 7. Idioms

- **The cache calls back [D/R-lower].** bt_render's `SharedEmitterCache`
  calls `CacheEnvironment::sparkle_init` and `sparkle_free` from inside
  its `group_init`/`group_free`; F3 and F5 call the same cache's `release`
  and `reserve`. The world's implementation of `CacheEnvironment` cannot
  borrow the cache it is called from: Q-4dL5-4.
- **The phases' names.** The cache's "init" releases the gold slot and its
  "free" reserves it: bt_render named the phases, the leaf names what it
  does.
- **The burst table's search.** C17 loops back with kind 1; the port
  searches twice and panics after the second (T3).
- **F9's draws** are in the order of the C (sprite row, yaw offset,
  height); the vector and angle helpers are `bt_core`'s.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| N1: `D_80127115 + 0xB` | `SparkleState::gold_slot` |
| N2: `chsparkle` | the ambient sparkle (`ambient_sparkle_entry`) |
| N3: `fxgenlist` ep 0 to 3 | `pillar_debris_script`, `jiggy_script`, `explosion_script`, `unused_preset_script` (by their callers; P) |
| N4: `fxegg` ep 1 to 8 | §5 |
| N5: the `unk` float of every egg effect | `scale` |
| N6: `fxtwinkle` ep 0, 2 | `spawn_gold_twinkle`, `spawn_slow_twinkle` (P) |

## 9. For the specification and the adapter

- State: `gold_slot` (`SlotId`; give it 0, a reserved number and the
  table's last).
- Stubs: the cache's `reserve` (a slot or `NONE`), `emitter` (an id),
  `release`; `slot_emitter`, `add_emitter`, the setters,
  `run_particle_script`, `spawn_particles`; the camera's position; the
  random generator for C11 (three draws).
- Thresholds: C2's kind 0, 20, 21 (panic file) and a kind whose preset is
  none; C17's first row, a kind the table lacks (fallback), and a table
  without kind 1 (panic file, a synthetic table); C25's velocity none and
  some; the `s16` conversions at ±32768 and ±2^31 (C25 to C28).
- Adapter: the presets and the burst rows by index from the ROM.
- Unit tests only: F10's descriptor hooks.

## 10. Considered and rejected

- **`gold_slot: Option<SlotId>`:** bt_render's `SlotId::NONE` is the
  original's 0, which the cache treats as an entry; an `Option` would
  add a state the original has not.
- **Eight egg functions as one with an enum:** the callers call each by
  entry point; the helpers C20/C27 already carry the shared part.
- **The ambient sparkle's state in a `KindBlock`:** it has none.

## 11. Open questions

- **Q-4dL5-4 (against bt_render, R-lower). The cache's environment
  re-enters the cache.** `CacheEnvironment::sparkle_init`/`sparkle_free`
  are called from `SharedEmitterCache::group_init`/`group_free` (`&mut
  self`), and the leaf must call the same cache's `release`/`reserve`.
  Options: (a) the two methods take the cache and the manager as
  arguments (`sparkle_init(&mut self, cache, manager)`), recommended;
  (b) the cache returns a "call the sparkle overlay now" step and the
  caller runs it (order kept by the caller). The leaf's F3/F5 take the
  cache's part of the world.
  **Answered (2026-11-18, P2-23):** (a): `sparkle_init` and `sparkle_free` take the cache and the manager as arguments.
- **Q-4dL5-5 (names; L1).** The two trail sprites of the normal and ice
  eggs and the four generic scripts are named by slot and by caller
  until the asset catalogue names the sprites. Recommended: keep (P).
  **Answered (2026-11-18, P2-131):** accepted as (P) until the asset catalogue names them.

## 12. Checks

- [x] The C of all 30 functions read in full; each once in §5.
- [x] Stop points and wraps: C2 (index), C17 (the endless loop), C25 to
      C28 (conversions); "none" elsewhere, checked.
- [x] Thresholds with specials (§9); C11's random context: the three
      draws fixed by the specification's generator.
- [x] Table pointers: the presets, the rows, the sprites by index (O14).
- [x] Closed sets: T2 (O2, O5); `gold_slot` (the cache's sentinel).
- [x] No `&mut` output.
- [x] Grep: no sparkle, twinkle or egg effect type in the crates;
      `SlotId`, `SlotId::NONE` exist (bt_render).
- [x] No values of initialised data (kind 1's presence was checked
      without recording the table).
- [x] Declarations compile (`src/sparkle_presets.rs`).
- [ ] Not checked: the content of the generic scripts (names P); whether
      the egg trails' callers in wave 5 pass the same scales.
