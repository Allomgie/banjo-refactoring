# Plan: `subsystems::effects::fire` with `::static_torch` (group 4d L5, unit 5)

From `ch/fire/fx.c` (15), `ch/flamer.c` (12), `ch/statictor.c` (7);
decomp `dd255b2`. Crate `bt_game_core`. The group's section (§0) and the
progress note: `water_presets.md`.

## 1. Summary

Four kinds of fire. The **fire** draws a pool of up to `capacity` flame
sprites around its actor whose number ramps up and down with the state,
spawns at most two a frame towards the camera's side, ages and lifts
them, pushes stray ones back, owns a flickering point light, and plays a
looping sound by distance; with a **sound limiter** in the map, fires
register with it each frame and only the nearest `max_audible` play. The
**flamer** burns on an actor that was set on fire: flames on the
victim's hit volumes, a light that follows it, an end when the victim
stops burning. The **static torch** is a model with a bt_render flame at
its bone 5 and a loop sound. Wave 5 reuses the fire's init, update and
message hooks for its own bonfire and fire pit.

Shape: four `ActorInfo<W>` entries with hook functions; the fire's and
flamer's state in `KindBlock` slot 0 (R-block), the torch's flame
(bt_render's `FlameParticles`) in slot 1; the flame pools of the fire
and the flamer share one ageing helper (O7).

## 2. Contract (ids C…)

Unless a row says otherwise: no wrap, nothing not observable. "Block 0"
is the actor's `KindBlock` slot 0. "Lights on" is the scene's light mode
above 0 (`func_800BF8E4`, `world::scene`).

| Id | Original, callers | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chfirefx_entrypoint_0`, `_1`; the registry | – | – (the two descriptors, ROM) | none | – | none | – | the descriptors' data | – |
| C2 | `func_80800018_chfirefx`; the fire's first update (+0x34) | the actor's behaviour bit (+0x74, the "hot" spawn option), scale, the placement byte (+0x74 bits, `unk74_7`), yaw | the flags (the code's two sets by the bit); the bit cleared; C3 with the scale, the size (the byte as a float), the capacity (the yaw converted) | **the yaw's conversion** (`truncate_to_i32`) | – | none | the bit set and not; yaw 0 to 359 | the placement byte | – |
| C3 | `chfirefx_entrypoint_2`; C2, wave 5 (fire pit, bonfire) | writes block 0 (capacity, counts, scale, flags, size, the sound's near and far, slow spawn), the link, the lifecycle bit 20 | block 0 allocated for `capacity` flames; slow spawn by flags 8 with size ≤ 70, or flags 0x10; the sound limiter found (`find::first_of_id`, the limiter's id) and linked (`TrackedActor::track`, none when absent); the lifecycle bit 20 := the map is the special one (`func_800EA05C`, `world::manager`) | **the conversions** of size (`truncate_to_i32`), near and far (scale × 150, × 850: `truncate_to_u32`) | – | the `as i16` / `as u16` narrowing of size, near, far | size at 70; capacity 0 and more; the limiter present and not | the block's size from the capacity | – |
| C4 | `chfirefx_entrypoint_3`; the fire's update (+0x0C), wave 5 (bonfire) | block 0, the actor's timer (+0x58), state | the timer counted down; state 2: the limit + 2 (at most capacity), and with flags 4 and the main player in the scalding case (`func_800F6438`, not `func_800F6AA4`, `func_800F6478`, near the actor within the size `func_8010CEF8`, state query 0x51 answering 2): wave 5's steam burst (`HotPoolWorld`, scale 0.75); state 1: the limit − 2 (at least 0); C5 (always true): the frame time; C6's ageing with the rise 400 × scale × dt, the push 50 × scale × dt and the bound (0.4 × size)²; flags 1: C7; C8 | as C5, C6, C7 | – | none | states 1, 2 and others; limit at 0 and capacity | – | – |
| C5 | `func_80800884_chfirefx`; C4 | block 0, the timer | count ≥ limit: true; slow spawn: the timer not 0 → true, else the timer := 0.06; the camera's position; up to two flames: **random** per flame: the rise speed (an integer 30..40, × scale), the size (0.8..1.2), the flip (a chance of 0.5), the yaw offset (−90..90), the distance (size/4..size), in this order; the point placed and stored as integers (`bt_core`'s float to int vector) | **the rise speed's conversion** (`truncate_to_i32` of scale × the integer); the point's conversion (in `bt_core`) | – | none | count at the limit; slow spawn with the timer 0 and not | – | the result (always true) |
| C6 | the flame ageing block of C4 and of C14 (one helper, O7) | the flames | per flame: frame + 15 × dt; frame ≥ 9: removed (the last copied in its place, not advanced); else rise and lift, the world point, beyond the bound: pushed back flat towards the actor | **the frame's conversion** (`truncate_to_i32`) | – | none | frame at 9; the bound's distance | the flames' array and count | – |
| C7 | `func_80800C18_chfirefx`; C4, C9 | block 0's light, flags, size; the actor's drawn bit (+0x7C), zone byte (+0x78), behaviour bit | no flames: a light → `fade_out_light(light, 1.6, 1)` (unit 7, through `EffectsWorld`), its result stored; flames: no light → `allocate`, its type (9 or 11 by flags 0x20), radii (r, 3r) with r = max(75, size) × 2.5, position (size × 0.4 above); visible = drawn, or near the player within 3r (`func_8010CAC0`), and not by the zone (`zone::environment_zone_flag`); created or visible: unless the behaviour bit, the position again; **random** the flicker (0.8..1.0) of the ROM colour (`bt_core` int vector scale); the colour | **3r's conversion** for the distance test (`truncate_to_i32`); the colour's (in `bt_core`) | the light id as stored | none | flames 0 and some; a light and none; flags 0x20 | – | – |
| C8 | `func_80800E9C_chfirefx`; C4 | the link, state | the limiter (`TrackedActor::actor`); none or state not 2: C10; else C12 with the limiter | none | – | none | the limiter present and not | – | – |
| C9 | `chfirefx_entrypoint_5`; the fire's message hook (+0x40), wave 5 (2) | block 0 | message 0x95: the link rebound (`TrackedActor::rebind`), the light forgotten (0, not freed), flags 1: C7; `true`; others `false` | as C7 | `message` as it comes | none | 0x95 and another | – | the forgotten light |
| C10 | `func_80800AA8_chfirefx`; C8, C11 | state, the lifecycle bit 20, block 0's near and far, the loop sound (+0x5F) | audible = state 2, and with the bit: not the progress flag 0 (`func_800DA298`); the player's position (`func_8010D640`); beyond far: not; audible: no source → `run_sound_script` with the fire's loop script, stored; a source: its position, `set_source_range(near, far)`, `play_source`; not audible: `audio::stop_loop_sound` (kit) | none | – | **far × far** as `int` (`wrapping_mul`: wraps for far above 46340), then a float | state 2 and not; the distance at far²; far 46341 | – | – |
| C11 | `func_80800F7C_chfirefx`; the limiter's update (+0x0C) | the limiter's block (links, count, `max_audible`), its update bit (+0x7E 0x40) | the fires of the links (`TrackedActor::actor`); the update bit cleared; count := 0; none: return; `max_audible` ≥ found: C10 on each; else the player's position (`func_8010D254`), the squared distances, an insertion sort by distance (stable), C10 on the nearest `max_audible` | none | – | none | 0, 1, `max_audible`, `max_audible` + 1 and 16 fires; equal distances | – | – |
| C12 | `func_8080116C_chfirefx`; C8 | the limiter's block | `links[count]` := the fire (`TrackedActor::track`), count + 1; the limiter's update bit set | **the 17th fire in a frame** writes past the sixteen links (a G row: panic "fire sound limiter holds 16 fires") | – | none | 15, 16, 17 fires | – | – |
| C13 | `func_80800F00_chfirefx`; the limiter's first update (+0x34) | writes the limiter's block | the sixteen links cleared; count 0; `max_audible` := the yaw | **the yaw's conversion** (`truncate_to_i32`) | – | none | – | – | – |
| C14 | `func_80800050_chflamer`; the flamer's update (+0x0C) | block 0 (victim radius, timer, count, light), the actor's position, rotation, scale, state, timer | the victim (`TrackedActor::actor`); present and not dying (`func_801072A8`): its sphere's radius, position, rotation, scale copied; C21; by state: 1 — the victim gone or no longer burning (its behaviour bit 0): C18 and no victim; the timer + 2, at 20: state 2; 2 — the actor's timer runs out, or the victim gone or not burning: C18; 3 — the timer − 1, at 0 with no flames: lights on → `fade_out_light(light, 1.0, 2)` stored, the actor removed (`func_800FFA88`), return; C17 true: C6 with rise 300 × dt, push 50 × dt, bound 1600; lights on: C22 | as C6, C17 | – | none | each state; the timer at 20 and 0; the victim present, dying, not burning | – | – |
| C15 | `func_8080000C_chflamer`; the flamer's first update (+0x34) | writes block 0 | count, timer, cursor 0; lights on: the radius := 400 | none | – | none | lights on and off | – | – |
| C16 | `func_80800434_chflamer`; the flamer's draw (+0x14) | block 0 | the flame sprite; the batch; the base size by the victim's radius (remap 50..200 → 0.6..1.6, × 0.5); per flame a billboard (frame converted, its flip) | **the frame's conversion** (`truncate_to_i32`) | – | none | radius at 50 and 200 | the sprite batch (logged) | – |
| C17 | `func_808007A8_chflamer`; C14 | block 0's count, timer (as the target), cursor | count ≥ timer: 1; while count < timer: `surface_points(victim, up to min(20, timer − count), 2 per volume, cursor)` (kit volume); ≥ 0: a batch; ≤ 0: stop; each point: C19; the number of batches | none | – | none | no victim (the kit's 0: one batch, see §7); the kit's −1 (not drawn) | the cursor | – |
| C18 | `func_80800738_chflamer`; C14 | the victim's behaviour bit 0, the link, the state | a victim: its bit cleared, message 0x2B with 0 (`send_message`); the link cleared; state := 3 | none | – | none | a victim and none | – | – |
| C19 | `func_808008C0_chflamer`; C17 | block 0 | count < timer: **random**: the rise speed (integer 30..40), size (0.8..1.2), flip (a chance of 0.5); the point relative to the actor, stored as integers; count + 1 | the point's conversion (in `bt_core`) | – | none | count at the timer | – | – |
| C20 | `func_80800594_chflamer`; the flamer's message hook (+0x40) | block 0 | 0x95: the link rebound; lights on: a new light (`allocate`), placed := 0; `true`; others `false` | none | `message` | none | 0x95 and another | – | the old light (overwritten) |
| C21 | `func_8080098C_chflamer`; C14 | the loop sound | `audio::update_loop_sound_in_range(actor, position, on, no range, the flamer's sound)` (kit) | none | – | none | – | – | – |
| C22 | `func_808009C0_chflamer`; C14 | block 0 (radius, centre, placed, light) | a victim: its sphere (`func_80103F38`) × 0.75 stored as the radius; else the stored radius and centre; not placed, or the actor's or the centre's 3r in view (`func_800E3E8C`): **random** the flicker of the ROM colour, the centre stored, the light's position, colour, radii (r, 3r); placed := 1 | **the radius's conversion** (`truncate_to_i32`) | – | `as i16` | a victim and none; placed and not | – | – |
| C23 | `chflamer_entrypoint_1`; 4d combat, wave 5 (flyer, walker hit, physics 2) | the victim's lifecycle bit 17, behaviour bit 0; the source marker's flag (+0x18 bit 0) | not dying and not burning: a source with the flag: message 0x92 to it (`func_8010114C`); the bit set; message 0x2B with 1; the deferred call of C24 with the victim's marker | none | – | none | dying, burning, a source with and without the flag, none | – | – |
| C24 | `chflamer_entrypoint_2`; the deferred call of C23 | the victim | the victim of the marker; not dying: a flamer actor spawned at it (`func_801084B0`, the flamer's id); its block 0's link to the victim, its timer **random** 4..6, state 1 | none | – | none | the victim dying before the call; the spawn failing (none) | – | – |
| C25 | `chflamer_entrypoint_0`; the registry | – | – (the descriptor) | none | – | none | – | – | – |
| C26 | `func_80800000_chstatictorch`; the torch's draw (+0x14) | the actor's drawn bit, its local (the flame's point) | the standard draw (`func_80101870`); drawn: bone 5 of the model's pose buffer (`func_80104130`, `func_800DBEFC`) into the local, + 10 up; a flame (block 1): `FlameParticles::draw` | none | – | none | drawn and not; block 1 present and not | – | – |
| C27 | `func_80800090_chstatictorch`; the torch's update (+0x0C) | – | the main player's call `func_8008FB10(position, 40, 0, 1)` (player api); `FlameParticles::update(block 1, the local's point)`; C28 | none | – | none | – | – | – |
| C28 | `func_80800140_chstatictorch`; C27 | the local's flag | `audio::update_loop_sound` (kit) at the local's point or the actor's position by the flag, on, the torch's sound | none | – | none | the flag set and not | – | – |
| C29 | `func_808000E4_chstatictorch`; the torch's first update | – | – (empty) | none | – | none | – | – | – |
| C30 | `func_808000EC_chstatictorch`; the torch's on remove (+0x28) | block 1, the loop sound | a flame: `FlameParticles::free`; a source: `finish_source`, none | none | – | none | – | – | – |
| C31 | `func_80800180_chstatictorch`; the torch's message hook | – | 0x95: `FlameParticles::create(block 1, 15, the torch sprite)`, `start(position, the code's values)`; `true`; others `false` | none | `message` | none | – | – | – |
| C32 | `chstatictorch_entrypoint_0`; the registry | – | – | none | – | none | – | – | – |
| C33 | `chfirefx_entrypoint_4`; the fire's draw (+0x14) | block 0, the drawn bit | culled by view (`func_800E3E8C` with max(75, size) × 2.5 × 0.6): return; drawn := 1; flames: the batch, per flame a billboard (frame converted, flip, alpha 0xC0) | **the frame's conversion** | – | none | in view and not | the batch | – |
| C34 | `chfirefx_entrypoint_6` [D: K&R, `s16` arguments]; wave 5 (bonfire) | writes block 0's near and far | – | none | the low halfwords as they come | none | – | – | – |

**Exceptions.** O6: none. O7: C6 is the repeated ageing block of C4
and C14 (the same steps; only the rise, the push and the bound differ:
arguments); the billboard loops of C16 and C33 differ in the size's
source and stay in their hooks (four calls each). O9: C3 stores the
counts before the conversions of size, near and far (a store before a
stop: the block is the actor's own and a stop ends the game; the
stopping input is a scale or size beyond 2^31 / 150, which no ROM
placement gives) — kept in order.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the fire's block 0 (0x20 + 0x14 × capacity) | game state | `FireState` (T1) in slot 0 |
| the limiter's block 0 (16 links, count, max) | game state | `FireSoundLimiter` (T2) in slot 0 |
| the flamer's block 0 (light, radius, centre, placed, count, timer, 20 flames, cursor, victim radius, link) | game state | `FlamerState` (T3) in slot 0 |
| the torch's block 1 | game state | bt_render's `FlameParticles` in slot 1 |
| the torch's local (the flame's point, a flag) | game state | `TorchLocal` (T5) in the actor's local (R-local) |
| the colours, the sound scripts, the descriptors | ROM content | by symbol (O14) |
| the actor's timer (+0x58), loop sound (+0x5F), lifecycle bits 17 and 20, behaviour bit 0, update bit (+0x7E 0x40), state | 4a's and 5-0's fields | `Actor::timer`, `loop_sound`, the flag words' named bits (L1: the bits this unit reads are named in its use, §8) |

## 4. Types (ids T…)

- **T1 `FireState`** (fixed; `KindState`): `light: i32` (+0x00) [O4 not
  applied: it stores `fade_out_light`'s `int` result; `has_light()`],
  `scale: f32`, `count: i16` (the flames' vector's length is the
  count: `flames: Vec<FireFlame>` with `capacity` reserved), `capacity:
  i16`, `limit: i16`, `slow_spawn: u8` [O1: 0 and 1, tested against 1:
  `bool`], `flags: FireFlags`, `size: i16`, `sound_near: u16`,
  `sound_far: u16`, `limiter: TrackedActor` (+0x18).
- **T1a `FireFlags(pub u16)`** [O2, open]: `LIGHT = 1`, `SCALDS = 4`,
  `SLOW_WHEN_SMALL = 8`, `SLOW = 0x10`, `LIGHT_KIND_9 = 0x20`.
- **T1b `FireFlame`** (0x14): `frame: f32`, `flip: i16` (+0x06),
  `rise_speed: f32`, `point: ShortVec3` (+0x08, relative), `size: f32`
  (+0x10) (preferred: the order from the C's struct views).
- **T2 `FireSoundLimiter`** (fixed): `links: [TrackedActor; 16]`, `count:
  i32`, `max_audible: i32`.
- **T3 `FlamerState`** (fixed): `light: i32`, `radius: i16`, `centre:
  Vec3`, `placed: u8` [O1: `bool`], `timer: i16` (the flames' target),
  `flames: Vec<FireFlame>` (at most 20), `cursor: i32` (the kit's volume
  cursor), `victim_radius: f32`, `victim: TrackedActor`.
- **T5 `TorchLocal`** (fixed; R-local): `flame_point: Vec3`, `at_flame:
  u8` (the flag C28 tests) [O1 kept raw: written by the kind's data].
- **`HotPoolWorld`** (R-up, wave 5's `hot_pool`): `steam_burst(actor,
  scale: f32)`.
- Real: `TrackedActor` (4a g3), `FlameParticles` (bt_render),
  `LightId`, `ShortVec3`.

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chfirefx_entrypoint_0` | `fire::fire_entry<W>() -> ActorInfo<W>` | ported | C1 | fixed |
| F2 | `chfirefx_entrypoint_1` | `fire::fire_sound_limiter_entry<W>() -> ActorInfo<W>` | ported | C1 | fixed |
| F3 | `func_80800018_chfirefx` | private `fire_first_update(world, actor)` | ported | C2 | fixed |
| F4 | `chfirefx_entrypoint_2` | `fire::init_fire<W>(world, actor, scale, size: f32, capacity: i32, flags: FireFlags)`; `EffectsWorld::init_fire` (NEW, wave 5) | ported | C3 | fixed |
| F5 | `chfirefx_entrypoint_3` | `fire::update_fire<W>(world, actor)` (an `ActorHook<W>`); `EffectsWorld::update_fire` (NEW) | ported | C4 | fixed |
| F6 | `chfirefx_entrypoint_4` | `fire::draw_fire<W>(world, actor, gfx)` (a `DrawHook<W>`); `EffectsWorld::draw_fire` (NEW) | ported | C33 | fixed |
| F7 | `chfirefx_entrypoint_5` | `fire::fire_on_message<W>(world, actor, message: Message, argument: i32) -> i32` (a `MessageHook<W>`); `EffectsWorld::fire_on_message` (NEW) | ported | C9 | fixed |
| F8 | `chfirefx_entrypoint_6` | `fire::set_fire_sound_range<W>(world, actor, near: i16, far: i16)`; `EffectsWorld::set_fire_sound_range` (NEW) | ported | C34 | fixed |
| F9 | `func_80800884_chfirefx` | private `spawn_fire_flames(world, actor) -> bool` | ported | C5 | fixed |
| F10 | `func_80800AA8_chfirefx` | private `update_fire_sound(world, actor)` | ported | C10 | fixed |
| F11 | `func_80800C18_chfirefx` | private `update_fire_light(world, actor)` | ported | C7 | fixed |
| F12 | `func_80800E9C_chfirefx` | private `route_fire_sound(world, actor)` | ported | C8 | fixed |
| F13 | `func_80800F00_chfirefx` | private `limiter_first_update(world, actor)` | ported | C13 | fixed |
| F14 | `func_80800F7C_chfirefx` | private `limiter_update(world, actor)` | ported | C11 | fixed |
| F15 | `func_8080116C_chfirefx` | private `register_with_limiter(world, limiter, fire)` | ported | C12 | fixed |
| F16 | – (C6) | private `age_flames(flames: &mut Vec<FireFlame>, centre, dt, rise, push, bound_squared)` | helper (O7) | C6 | fixed |
| F17 | `chflamer_entrypoint_0` | `fire::flamer_entry<W>() -> ActorInfo<W>` | ported | C25 | fixed |
| F18 | `func_8080000C_chflamer` | private `flamer_first_update` | ported | C15 | fixed |
| F19 | `func_80800050_chflamer` | private `flamer_update` (helpers: `follow_victim`, one arm per state) | ported | C14 | fixed |
| F20 | `func_80800434_chflamer` | private `flamer_draw` | ported | C16 | fixed |
| F21 | `func_80800594_chflamer` | private `flamer_on_message` | ported | C20 | fixed |
| F22 | `chflamer_entrypoint_1` | `EffectsWorld::set_on_fire(victim: ActorIndex, source: Option<MarkerId>)` | ported | C23 | fixed |
| F23 | `chflamer_entrypoint_2` | `fire::spawn_flamer<W>(world, arguments: &[u32])` (a `DeferredHook<W>`) | ported | C24 | fixed |
| F24 | `func_80800738_chflamer` | private `extinguish(world, actor)` | ported | C18 | fixed |
| F25 | `func_808007A8_chflamer` | private `spawn_flamer_flames(world, actor, victim: Option<ActorIndex>) -> i32` | ported | C17 | fixed |
| F26 | `func_808008C0_chflamer` | private `add_flamer_flame(world, actor, point)` | ported | C19 | fixed |
| F27 | `func_8080098C_chflamer` | private `update_flamer_sound(world, actor)` | ported | C21 | fixed |
| F28 | `func_808009C0_chflamer` | private `update_flamer_light(world, actor, victim: Option<ActorIndex>)` | ported | C22 | fixed |
| F29 | `chstatictorch_entrypoint_0` | `static_torch::static_torch_entry<W>() -> ActorInfo<W>` | ported | C32 | fixed |
| F30 | `func_80800000_chstatictorch` | private `torch_draw` | ported | C26 | fixed |
| F31 | `func_80800090_chstatictorch` | private `torch_update` | ported | C27 | fixed |
| F32 | `func_80800140_chstatictorch` | private `update_torch_sound` | ported | C28 | fixed |
| F33 | `func_808000E4_chstatictorch` | private `torch_first_update` (empty; the descriptor names it) | ported | C29 | fixed |
| F34 | `func_808000EC_chstatictorch` | private `torch_on_remove` | ported | C30 | fixed |
| F35 | `func_80800180_chstatictorch` | private `torch_on_message` | ported | C31 | fixed |

34 originals: 34 planned (F1, F2 one row each), one helper added (F16),
none merged, split, deferred or dropped.

Bounds: `FireBounds: KindStates + ActorsWorld + FrameworkWorld +
PlayerWorld + CameraWorld + LightingWorld + SoundWorld +
SoundWorldAdditions + ProgressWorld + SceneWorld + ManagerWorld + RngWorld
+ TimeWorld + SpriteWorld + HotPoolWorld + DeferredWorld + EffectsWorld`.

## 6. The cut

`effects/fire/{mod, fire, limiter, flamer}.rs` and
`effects/fire/static_torch.rs`; F16 in `mod.rs`. C4 (73 lines) splits
into the state's ramp (`ramp_fire_limit`, with the steam burst), C5, the
ageing (F16) and the tail; C14 (98) into `follow_victim`, one arm per
state and the tail; C11 (51) into the gathering and the sort
(`nearest_first(fires, distances)`, an explicit insertion sort).

## 7. Idioms

- **The insertion sort** (C11) is written as the C's (adjacent swaps
  while strictly smaller): stable, and a NaN distance stays in place;
  `sort_by` would differ for NaN.
- **C17's victim may be none.** The kit's `surface_points` takes an
  `ActorIndex`; the C passes NULL and the kit answers 0 (one batch). The
  port tests first: none gives 1 (the same result), with a comment.
- **The forgotten lights** (C9, C20): the message 0x95 stores 0 or a new
  id over the old one without freeing it, as the original.
- **far × far** (C10) is an `int` product of two halfwords: `wrapping_mul`
  on `i32`.
- **The removal while ageing** (C6) copies the last flame into the hole
  and does not advance (`swap_remove` without `i += 1`).
- **K&R [D].** C34's halfword arguments arrive as the caller's `int`s; the
  port takes `i16` and the callers narrow (O5: wave 5's literals).

## 8. Names (ids N…)

| Original | Name |
|---|---|
| N1: `chfirefx` ep 0 / ep 1 kinds | the fire, the fire sound limiter |
| N2: block offsets | T1 to T3 |
| N3: the lifecycle bit 20 in a fire | "in the special map" (`FireState` reads it through 4a's flag word; the kind's use) |
| N4: the victim's behaviour bit 0 | `burning` (set by C23, cleared by C18) |
| N5: message 0x2B, 0x92, 0x95 | `BURNING`, `IGNITED_BY`, `RELOAD` (the kinds' message constants, 4a's `Message`) |
| N6: `chhotwaterpoolbits_entrypoint_5` | `HotPoolWorld::steam_burst` |

## 9. For the specification and the adapter

- State: the four blocks with their raw fields; the actor's timer, loop
  sound, state, the named bits; 0, 1, 15, 16 and 17 fires for the
  limiter.
- Stubs: the random generator (C5 five draws per flame, C7 one, C19
  three, C22 one, C24 one), the frame time, the camera's and player's
  positions, the light list, the sound calls, the kit (find, link,
  volume, audio, zone), `send_message`, the deferred call, the spawn,
  `scene_light_mode`, the map id, the progress flag, the player queries,
  the steam burst, bt_render's flame.
- Thresholds: C3's size 70; C4's limit at 0 and capacity; C5's slow
  spawn with the timer 0; C6's frame 9 and the bound; C10's far² and far
  46341 (the wrap); C11 at `max_audible` and +1, equal distances; C12's
  17th (panic file); C14's timer 20 and 0; C16's radius 50 and 200;
  C33's view bound.
- Adapter: the blocks' vectors to counts; the links' records.
- Unit tests only: the four descriptors' hooks.
- DEVIATIONS (Q-4dL5-13, P1-22): C12's 17th fire panics ("fire sound
  limiter holds 16 fires") where the original writes past the links into
  its own count; a glitch candidate. Domain walked (placed fires, ROM):
  at most 10 fires on the limiter's map, so no placement reaches it.

## 10. Considered and rejected

- **Two ageing loops** (as the C): the same block twice; one helper.
- **`light: Option<LightId>`:** the stored value is an `int` result of
  the fader; kept raw (as unit 4).
- **A `Vec` for the limiter's links:** the sixteen are a fixed array the
  overflow writes past; the array with the panic keeps the bound.

## 11. Open questions

- **Q-4dL5-12 (against 5-0 / wave 5). Up-calls of the fire.**
  `HotPoolWorld::steam_burst(actor, scale)` for
  `chhotwaterpoolbits_entrypoint_5` (R-up). Recommended: so.
  **Answered (2026-11-18, P1-16):** one trait per callee module: `HotPoolWorld::steam_burst(actor, scale)` is the one name for `chhotwaterpoolbits_entrypoint_5` (L8 uses it too).
- **Q-4dL5-13 (G row). The limiter's overflow** (C12): panic with a
  unique message and a DEVIATIONS row, a glitch candidate. Recommended:
  keep (the original writes past the links into its own count).
  **Answered (2026-11-18, P1-22):** panic "fire sound limiter holds 16 fires" with a DEVIATIONS row, a glitch candidate; the domain is walked: at most 10 fires on the limiter's map (of 16).

## 12. Checks

- [x] The C of all 34 functions read in full; each once in §5.
- [x] Stop points and wraps per row (C2, C3, C5, C6, C7, C13, C16, C22,
      C33 conversions; C10 the product; C12 the overflow).
- [x] Thresholds with specials (§9); the random contexts named.
- [x] Table pointers: the colours, scripts, descriptors by symbol.
- [x] Flags and closed sets: T1a (O2), `slow_spawn`, `placed` (O1).
- [x] No `&mut` output.
- [x] Grep: `FlameParticles` (bt_render), `TrackedActor` (4a) exist; no
      fire state type in the crates.
- [x] Declarations compile (`src/fire.rs`).
- [ ] Not checked: the exact offsets of the flame record's fields (T1b,
      preferred); what `func_8008FB10` does for the player (4c's name).
