# Plan: `subsystems::effects::mumbo_magic` (group 4d L5, unit 4)

From `su/mumbofx.c` (32), `ch/jujubagfx.c` (8), `fx/mumbo.c` (1); decomp
`dd255b2`. Crate `bt_game_core`. The group's section (§0) and the
progress note: `water_presets.md`.

## 1. Summary

The sparkles of a Mumbo spell (T21 `MagicEffect`): a header and `count`
sparkles in an extra data block of an actor. The holder resets and
randomises them, picks one of four modes with a duration (steady, fade
in, fade out, held), moves them as a rising column or on a sphere around
a centre (optionally turned and offset), fades them in one by one,
blends a sparkle that is not yet faded in from a point near the player,
draws them as one sprite batch, tints the screen by mode and camera
distance, fades the Mumbo music track with the intensity, and may own a
point light whose colour follows the intensity. The spell bag's effect
is a kind that runs such an effect around the bag while it follows the
player or the Mumbo NPC; a one-off preset spawns sparkles on a shared
slot.

Shape: `MagicEffect` is a plain struct (R-object): its pure accessors and
setters are methods; what needs the world (random draws, the camera, the
music, the light, the sprites) is an `EffectsWorld` method that takes
`&mut MagicEffect`. The holder keeps it in a `KindBlock` (R-block) and
takes it out for each call.

## 2. Contract (ids C…)

Unless a row says otherwise: no wrap, nothing not observable. "The
effect" is the block's `MagicEffect`.

| Id | Original, callers | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `sumumbofx_entrypoint_0`; C25, 4d golden goliath and mumbo transformations, wave 5 (9) | writes the block: sprite, count, position (the actor's), distance fade off | the block's allocation (`KindBlock`, slot `block`) | none | `sprite` sign-extended to the word | none | counts 1 to 40 (the callers' literals) | the block's size from `count` | the other fields (not cleared: the holders call C3 next) [A: every caller calls C3 before any read] |
| C2 | `sumumbofx_entrypoint_1`; C27, 4d, wave 5 (15) | the light, the music mode | a light: C17; music mode 2: the Mumbo track's volume to 0 (`MusicWorld`, `func_800FCAE0`) and `stop_track_at_zero`; the block freed | none | `music_mode` 1, 2 and others (only 2 acts) | none | each music mode; a light and none | – | – |
| C3 | `sumumbofx_entrypoint_2`; C25, 4d, wave 5 | writes the header (spawned, unused, mode 0 keeping the dirty bit, the light none, drawn 0, music mode 2, tint none, times 0, intensity 0, scale 1) and every sparkle | **random**: per sparkle, in order: the period, the phase (0 to the period), the angle, the second speed (+0x0C), the first speed (+0x08) — five draws | none | – | none | count 0 and more | – | – |
| C4 | `sumumbofx_entrypoint_3`; C25, 4d mumbo, wave 5 (3) | every sparkle | **random**: per sparkle: period, phase, angle, elevation (0 to `max_offset`), first speed, second speed — six draws (an order of its own) | none | – | none | – | – | – |
| C5 | `sumumbofx_entrypoint_4`; C25, 4d, wave 5 | every fade 1, the fade sum = count, intensity 1; the dirty bit when the intensity changes | – | none | – | none | intensity 1 and not | – | – |
| C6 | `func_808003E4_sumumbofx`; C10, C11 | a sparkle's position | the player's position (`func_8010D254`); the point at the sparkle's angle and radius 40; its height: elevation × 0.75 brought below `max_height` by repeated subtraction; the blend by the fade | none [A: the loop ends; `max_height` is the code's 125] | – | none | fade 0 and 0.99; elevation above 125 | – | – |
| C7 | `sumumbofx_entrypoint_5`; 4d, wave 5 (all users) | the fades, the fade sum, spawned, the spawn clock | per sparkle up to `spawned`: the fade's step (at least 0.02) or 1 when ≥ 0.98; `spawned` = the remap of the clock over `spawn_time` to 0..count; the clock + the frame time; `true` when all are in | **`spawned`'s conversion** (`truncate_to_i32` then `as i16`) | – | the `as i16` | `spawn_time` 0 (the remap's empty range); fade 0.98 | – | – |
| C8 | `func_8080060C_sumumbofx`; C10, C11 | a sparkle's phase, size, fade | the phase + the frame time, wrapped once by the period; by mode: 2 the progress reversed, 1 and 2 the size from the sine of the phase × progress × scale; 0 the fade + 0.02 (at most 1) then as 3; 3 the size without progress | none | – | none | each mode; the phase at the period | – | – |
| C9 | `sumumbofx_entrypoint_26`; C10, C11, C14, wave 5 (3) | time left, duration | – (1 − time left / duration) | none (a duration 0 gives an infinity or NaN, no stop here) | – | none | duration 0 | – | – |
| C10 | `sumumbofx_entrypoint_6`; 4d, wave 5 (4) | the sparkles `first..last`, the effect's position | C9; per sparkle: C8; the elevation + the first speed, over `max_height`: 0 and, unless mode 1 or 2, size 0.25; the angle + the second speed (0 above 359); the point at the angle and `radius`, its height the elevation, + the centre; a rotation: turned by it (`rotate_xyz`); an offset: added; fade < 1: C6; after the loop: an offset is copied to the effect's position | **the range**: outside `0..count` the original reads past the block (O5: panic "magic sparkle range outside the effect"; the source: the callers' literals against their counts) | – | none | `first`/`last` at 0 and `count`; the rotation and the offset none and some | – | – |
| C11 | `sumumbofx_entrypoint_7`; C27, 4d, wave 5 | as C10 | C9; per sparkle: C8; the elevation + 0.15 × the first speed, above 359 brought down by 360s and, unless mode 1 or 2, size 0.25; the angle + 0.3 × the second speed (0 above 359); the point on the sphere (`bt_core`, elevation, angle, `radius`); then as C10 | as C10 | – | none | as C10 | – | – |
| C12 | `sumumbofx_entrypoint_8`; C29, 4d, wave 5 | writes `drawn` 1 | the sprite of `sprite` (`func_800D674C`); bt_render's sprite batch: the mode, begin, the option, per sparkle with size > 0.005 one billboard at its position with its size, the alpha from the intensity; end | **the alpha's conversion** (`truncate_to_i32` of intensity × 127 + 128) | – | none | size 0.005 and above | the sprite batch's calls (logged) | – |
| C13 | `sumumbofx_entrypoint_9`; 4d mumbo, wave 5 (8) | tint, mode, times, distance fade | none for tint −1; the factor by mode (1: the time's remap up, 0 and 3: 1, 2: down); distance fade: the main player's camera position (`func_800F54E4`, `func_800F5A00`), the squared distance to the fade centre: below near: as is, above far: 0, else × the remap; `tint_active_scissor(gfx, strength × factor, colour)` (bt_render's writes the caller's display list) | none | – | none | each mode; the distance at near², far² and between | – | – |
| C14 | `sumumbofx_entrypoint_14`; C27, 4d, wave 5 (all) | intensity, dirty, drawn, music mode, time left | mode 2/1: intensity = 1 − C9 / C9 and dirty when it changed; drawn and intensity > 0.1 and music mode 2: the volume (1, or by distance as C13 with the fade centre) and the Mumbo track's volume fade (`func_800FCAE0`); drawn = 0; the time left counted down (`bt_core::time`); dirty: cleared, a light: C16 | **the volume's conversion** (`truncate_to_i32` of intensity × 20000 × scale) | – | none | intensity at 0.1; each mode; the distance bands | – | – |
| C15 | `sumumbofx_entrypoint_15` to `_18`; C25, C27, 4d, wave 5 | the mode (keeping the dirty bit), time left and duration | C20 | none | – | none | each of the four | the mode byte (adapter composes the mode and the dirty bit) | – |
| C16 | `func_80800F8C_sumumbofx`; C14, C18 | the light colour, intensity | the colour's blend from black (`lerp_int_rgb`); the light's colour (`func_800C8E84`) | none | – | none | intensity 0 and 1 | – | – |
| C17 | `sumumbofx_entrypoint_13`; C2 | the light | `reset_to_defaults(light)` (the light list's free) | none | the light id as stored (`i16`) | none | – | – | the light stays recorded (the C does not clear it) |
| C18 | `sumumbofx_entrypoint_12`; wave 5 (2) | writes the light colour, the light | the colour copied; `allocate` (its id stored as `i16`); C16; C19 [D: the position passed through]; `set_radii(light, radii)` | none | – | the id's narrowing to `i16` (`as i16`) | – | – | – |
| C19 | `sumumbofx_entrypoint_11` [D: K&R, the position in the second register]; C18, wave 5 (1) | the light | `set_position(light, position)` | none | as C17 | none | – | – | – |
| C20 | `sumumbofx_entrypoint_20`; C15, wave 5 (4) | time left, duration | – | none | – | none | – | – | – |
| C21 | `sumumbofx_entrypoint_10`; 4d golden goliath, wave 5 (2) | fade sum, count, intensity | – (255 − the mean fade × intensity × 255) | **the conversion** (`truncate_to_i32`; count 0 gives a NaN or infinity: the stop) | – | none | count 0; the mean fade 0 and 1 | – | – |
| C22 | `sumumbofx_entrypoint_19`, `_21` to `_25`, `_27`, `_28`; C25, C27, 4d, wave 5 | the music mode (the argument's low byte, O1), time left, intensity, scale, the tint (strength, colour), the fade centre and the squares of near and far | – (`_27`: time left ≤ 0 [D: `_21` called without its argument, which stays in the register]) | none | the music mode as it comes | the `as u8` of the music mode | time left 0 | – | – |
| C23 | `fxmumbo_entrypoint_0`; no caller | – | slot 0xD; the script at the position; `spawn_particles(count)` | none | – | none | – | – | – |
| C24 | `chjujubagfx_entrypoint_0`; the registry | – | – (the descriptor, ROM) | none | – | none | – | – | – |
| C25 | `func_8080000C_chjujubagfx`; C26, C27 | the actor's state | `start_animation(actor, state)` (4a); 2: C1 (block 1, ten sparkles, the bag's sprite), C3, the scale, C5, C4 (a full turn), C15 fade in (0.5), intensity 0, music mode 0; 4: the progress flag cleared (`func_800DA524`), C15 fade out (0.5), the following stopped (the actor's lifecycle bit 20) | none | – | none | states 2, 4 and others (nothing) | – | – |
| C26 | `func_80800100_chjujubagfx`; first update (+0x34) | the actor's target (+0x3C, 4a's `Option<MarkerId>`), the lifecycle bit | the main player's transformation (`func_8010D278`); not Mumbo: the nearest Mumbo NPC (`find::nearest_to_point`, radius and id literals) and its marker stored; Mumbo: the actor placed at the main player's anchor (`func_8008FE94`); the bit cleared; C25 with 2 | none [the original reads the found actor's marker without a test: **a stop** when no Mumbo NPC is near (`BadAddress`); O5 panic "no Mumbo NPC for the spell bag", a G row] | – | none | Mumbo and not; an NPC found and not | – | – |
| C27 | `func_808001A8_chjujubagfx`; update (+0x0C) | the effect, the actor's state, the lifecycle bit, the target | the progress flag (`func_800DA298`): C25 with 4; not stopped: by the transformation, the NPC's bag point (wave 5 `chnewmumbo_entrypoint_0`, through `NpcMumboWorld`) with the target's actor, or the anchor; by state 2, 3, 4: C14, C11 (radius 28, sparkles 0 to 10, the bag's offset and turn, ROM vectors); 2: time left 0 → C15 steady (10), C25 with 3; 4: intensity < 0.05 → the actor removed (`func_800FFAB0`) | none (the target's actor: `func_80106790` of a marker that may be gone: the framework's own test) | – | none | the time left exactly 0; intensity 0.05 | the two ROM vectors | – |
| C28 | `func_80800174_chjujubagfx`; on remove (+0x28) | the block | a block: C2 | none | – | none | – | – | – |
| C29 | `func_808003D4_chjujubagfx`; draw (+0x14) | – | C12 with the block's effect | as C12 | – | none | – | – | – |
| C30 | `chjujubagfx_entrypoint_1`; the deferred call of C31 | – | the player's position; the spell bag's actor spawned there (`func_80108474`) | none | – | none | – | – | – |
| C31 | `chjujubagfx_entrypoint_2`; 4d mumbo, wave 5 | – | the deferred call of C30 (`chbaddiesetup_entrypoint_0`) | none | – | none | – | – | – |


**Exceptions.** O6: none (C6 and C10/C11 change the sparkles they own).
O7: C10 and C11 share the tail per sparkle (centre, rotation, offset,
blend) and the copy of the offset after the loop: one private helper
`place_sparkle` (O7 checked: the motion before it differs, the tail is
the same calls in the same order); C15's four entries are one private
`begin_mode(mode, duration)`. O9: C7's, C12's, C14's, C21's conversions
lie before any store of their result.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the effect's block (0x64 + 0x2C × count bytes, an actor's data block) | game state | `MagicEffect` (T1) in a `KindBlock` slot (R-block) |
| the bag kind's state: the actor's state number, target, lifecycle bit | game state (4a's `Actor` fields) | 4a's `kind_state`, `target` (+0x3C), the lifecycle flag |
| the spell bag's offset and turn vectors; the descriptor; the preset's script | ROM content | by symbol (O14) |
| the Mumbo track, the progress flag, the sprite, the radii, the times | code literals | constants |

## 4. Types (ids T…)

- **T1 `MagicEffect`** (fixed; the interface's T21 with the owner's
  fields), `impl KindState`:
  - `sprite: i32` (+0x00), `intensity: f32` (+0x04), `fade_sum: f32`
    (+0x08), `scale: f32` (+0x0C), `time_left: f32` (+0x10), `duration:
    f32` (+0x14), `spawn_clock: f32` (+0x18), `position: Vec3` (+0x1C),
    `fade_centre: Vec3` (+0x28), `near_squared: f32`, `far_squared: f32`
    (+0x34, +0x38), `light_colour: IntRgb` (+0x3C), `tint_colour: IntRgb`
    (+0x48), `tint_strength: i32` (+0x54; −1 none: O4 not applied, the
    value is multiplied, a newtype `TintStrength` with `NONE`) [O2].
  - `spawned: i16` (+0x5A), `unused_5c: i16` (+0x5C: written by C3, read
    by nothing; kept for the state's comparison).
  - `light: i16` (+0x5E) [O4 not applied: the stored id is narrowed and
    used without a test by C19; `has_light()` = not 0].
  - `mode: MagicMode`, `dirty: bool` (+0x60: the mode in bits 1 to 7,
    the dirty bit 0) [O3 not needed: every writer writes one of four
    modes or the bit; the adapter composes the byte].
  - `drawn: u8` (+0x61) [O1: 0 and 1 only, but read as a flag only →
    `bool`] — preferred `bool`.
  - `music_mode: u8` (+0x62) [O1: the setter stores its argument's low
    byte; `plays_music()` = 2].
  - `fades_with_distance: bool` (+0x63) [O1: 0 and 1].
  - `sparkles: Vec<MagicSparkle>` (count = its length; `count: i16` at
    +0x58 is derived by the adapter).
- **T2 `MagicSparkle`** (fixed): `angle` (+0x00), `elevation` (+0x04;
  the height in a column, the second angle on a sphere: O3, one field
  with two readings), `elevation_speed` (+0x08), `turn_speed` (+0x0C),
  `position: Vec3` (+0x10), `size` (+0x1C), `phase` (+0x20), `period`
  (+0x24), `fade` (+0x28).
- **T3 `MagicMode`** [O2] (fixed): `Steady = 0` (entry 17), `FadeIn = 1`
  (15), `FadeOut = 2` (16), `Held = 3` (18); the interface's
  `begin_magic_mode_0..3` (P) are named after them.
- **T4 `NpcMumboWorld`** (R-up, wave 5's `actors::npc::mumbo`):
  `npc_mumbo_bag_point(&mut self, mumbo: ActorIndex) -> Vec3` (O6: the
  callee writes its output once).
- Real: `IntRgb` (`bt_core::math::color`), `LightId`, `DisplayList`,
  `Rng`, `DrawHook<W>` (4a g3).

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `sumumbofx_entrypoint_0` | `EffectsWorld::create_magic_effect(actor, block: u32, count: i32, sprite: i16)` | ported | C1 | fixed |
| F2 | `sumumbofx_entrypoint_1` | `EffectsWorld::free_magic_effect(actor, block: u32)` | ported | C2 | fixed |
| F3 | `sumumbofx_entrypoint_2` | `EffectsWorld::reset_magic_effect(effect)` | ported | C3 | fixed |
| F4 | `sumumbofx_entrypoint_3` | `MagicEffect::randomise(&mut self, rng, max_offset)` | ported | C4 | fixed |
| F5 | `sumumbofx_entrypoint_4` | `MagicEffect::fill(&mut self)` | ported | C5 | fixed |
| F6 | `func_808003E4_sumumbofx` | private `blend_from_player(world, sparkle, max_height, radius)` | ported | C6 | fixed |
| F7 | `sumumbofx_entrypoint_5` | `EffectsWorld::fade_in_magic_effect(effect, spawn_time) -> bool` | ported | C7 | fixed |
| F8 | `func_8080060C_sumumbofx` | private `animate_sparkle(world, effect_mode, scale, sparkle, progress)` | ported | C8 | fixed |
| F9 | `sumumbofx_entrypoint_26` | `MagicEffect::progress(&self) -> f32` | ported | C9 | fixed |
| F10 | `sumumbofx_entrypoint_6` | `EffectsWorld::update_magic_column(effect, max_height, radius, first: i32, last: i32, centre, offset: Option<&Vec3>, rotation: Option<&Vec3>)` (Q-4dL5-9) | ported | C10 | fixed |
| F11 | `sumumbofx_entrypoint_7` | `EffectsWorld::update_magic_sphere(effect, radius, first, last, centre, offset: Option<&Vec3>, rotation: Option<&Vec3>)` (Q-4dL5-9) | ported | C11 | fixed |
| F12 | `sumumbofx_entrypoint_8` | `EffectsWorld::draw_magic_effect(effect, gfx: &mut DisplayList)` | ported | C12 | fixed |
| F13 | `sumumbofx_entrypoint_9` | `EffectsWorld::apply_magic_tint(effect, gfx: &mut DisplayList)` (Q-4dL5-10) | ported | C13 | fixed |
| F14 | `sumumbofx_entrypoint_14` | `EffectsWorld::update_magic_effect(effect)` | ported | C14 | fixed |
| F15 | `sumumbofx_entrypoint_17`, `_15`, `_16`, `_18` | `EffectsWorld::{begin_magic_steady, begin_magic_fade_in, begin_magic_fade_out, begin_magic_held}(effect, duration)` (the interface's `begin_magic_mode_0..3`, their (P)); one private `MagicEffect::begin_mode` | ported (4) | C15 | fixed |
| F16 | `func_80800F8C_sumumbofx` | private `update_light_colour(world, effect)` | ported | C16 | fixed |
| F17 | `sumumbofx_entrypoint_13` | private `free_magic_light(world, effect)` | ported | C17 | fixed |
| F18 | `sumumbofx_entrypoint_12` | `EffectsWorld::create_magic_light(effect, position, radii: &[f32; 2], colour: &IntRgb)` (NEW, wave 5) | ported | C18 | fixed |
| F19 | `sumumbofx_entrypoint_11` | `EffectsWorld::set_magic_light_position(effect, position)` (NEW, wave 5) | ported | C19 | fixed |
| F20 | `sumumbofx_entrypoint_20` | `MagicEffect::set_duration(&mut self, duration)` | ported | C20 | fixed |
| F21 | `sumumbofx_entrypoint_10` | `MagicEffect::alpha(&self) -> i32` | ported | C21 | fixed |
| F22 | `sumumbofx_entrypoint_19`, `_21`, `_22`, `_23`, `_24`, `_25`, `_27`, `_28` | `MagicEffect::{set_music_mode(u32), time_left(), intensity(), set_intensity(f32), set_scale(f32), set_tint(TintStrength, &IntRgb), is_finished() -> bool, fade_with_distance(centre, near, far)}` | ported (8) | C22 | fixed |
| F23 | `fxmumbo_entrypoint_0` | `mumbo_magic::spawn_magic_sparkles<W>(world, position, count: i32)` | ported (no caller) | C23 | fixed |
| F24 | `chjujubagfx_entrypoint_0` | `mumbo_magic::spell_bag_entry<W>() -> ActorInfo<W>` (update F26, alternative update `follow_path`, draw F28, on remove F27, first update F25b) | ported | C24 | fixed |
| F25 | `func_8080000C_chjujubagfx` | private `set_bag_state(world, actor, state: AnimationIndex)` | ported | C25 | fixed |
| F25b | `func_80800100_chjujubagfx` | private `bag_first_update(world, actor)` (an `ActorHook<W>`) | ported | C26 | fixed |
| F26 | `func_808001A8_chjujubagfx` | private `bag_update(world, actor)` | ported | C27 | fixed |
| F27 | `func_80800174_chjujubagfx` | private `bag_on_remove(world, actor)` | ported | C28 | fixed |
| F28 | `func_808003D4_chjujubagfx` | private `bag_draw(world, actor, gfx)` (a `DrawHook<W>`) | ported | C29 | fixed |
| F29 | `chjujubagfx_entrypoint_1` | `mumbo_magic::spawn_spell_bag<W>(world, arguments: &[u32])` (a `DeferredHook<W>`) | ported | C30 | fixed |
| F30 | `chjujubagfx_entrypoint_2` | `EffectsWorld::spawn_spell_bag_effect()` | ported | C31 | fixed |

41 originals: 41 planned (F15 four, F22 eight), none merged, split,
deferred or dropped. F23: "No caller in the game (decomp dd255b2)".

Bounds: `MagicBounds: KindStates + ActorsWorld + PlayerWorld + CameraWorld
+ LightingWorld + MusicWorld + SpriteWorld + ScissorWorld + ProgressWorld
+ RngWorld + TimeWorld + NpcMumboWorld + DeferredWorld` (stand-ins).

## 6. The cut

`effects/mumbo_magic/{mod, effect, spell_bag}.rs`: T1 to T3 and F1 to
F22 in `effect.rs`; F23 in `mod.rs`; F24 to F30 in `spell_bag.rs`. The
longest originals (C10, C11, C14, C27: 46 to 48 lines) get their helpers:
`place_sparkle` (C10, C11), `music_volume_scale(world, effect) -> f32`
(C14's distance part, shared with C13's distance factor: one helper
`distance_factor(world, effect) -> Option<f32>` with the two callers'
bands), and C27's `follow_owner(world, actor)` and one arm per state.

## 7. Idioms

- **R-object.** The holder (`spell_bag`, the transformations, wave 5)
  takes `MagicEffect` out of the actor's block, calls, and stores it back;
  `create_magic_effect` and `free_magic_effect` work on the block itself.
- **The two random orders.** C3 draws the second speed before the first;
  C4 the first before the second. Both are kept.
- **The mode byte.** `& 0xFF01` on a byte keeps the dirty bit; the port
  writes `mode` and leaves `dirty`.
- **`progress()` with a duration 0** gives an infinity or a NaN, as the
  original: C14 then stores it and the dirty test is true; the music
  volume's conversion is behind `intensity > 0.1`, false for a NaN.
- **K&R [D].** C19 and `_27` take registers the C does not name; the port
  passes the position (C19) and the effect (`_27`) explicitly.
- **C26's missing NPC** is a G row (the original stops); the port panics
  with a unique message.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| N1: the header's offsets | T1 |
| N2: the sparkle's offsets | T2 |
| N3: the modes 0 to 3 | `Steady`, `FadeIn`, `FadeOut`, `Held` |
| N4: `chjujubagfx` | the spell bag (`spell_bag_entry`) |
| N5: the last argument of entries 6 and 7 | `rotation` (Euler angles for `rotate_xyz`) |
| N6: entry 9's argument | `gfx` (the caller's display list, which `tint_active_scissor` writes; Q-4dL5-10) |
| N7: `chnewmumbo_entrypoint_0` | `NpcMumboWorld::npc_mumbo_bag_point` |

## 9. For the specification and the adapter

- State: the whole block (header and sparkles); `music_mode` 0, 1, 2, 3;
  `light` 0 and an id; the mode byte with the dirty bit set and not;
  `tint_strength` −1 and values; `fades_with_distance` both.
- Stubs: the random generator (C3 five draws per sparkle, C4 six), the
  frame time, the player's and camera's positions, the music calls, the
  light list (an id), the sprite batch (logged), `tint_active_scissor`,
  the progress flag, `find::nearest_to_point` (found and not), the NPC's
  bag point, the spawn.
- Thresholds: C7's fade at 0.98 and the step's floor 0.02; C8's phase at
  the period; C10's elevation at `max_height`, the angle at 359; C11's
  elevation above 359 by several turns; C12's size at 0.005; C13/C14's
  distances at near² and far²; C14's intensity at 0.1; C27's time left
  exactly 0 and intensity at 0.05; C21 and C9 with count 0 and duration
  0 (stop files); C26 without an NPC (panic file).
- Adapter: `count` from the vector's length; the mode byte from `mode`
  and `dirty`; the block's address; the light id's sign extension.
- Unit tests only: F24's descriptor hooks; the R-object round trip.

## 10. Considered and rejected

- **`MagicEffect` methods taking the world** (`fn update(&mut self,
  world)`): the interface's R-object form puts world calls on
  `EffectsWorld`; kept.
- **`light: Option<LightId>`:** C19 uses the stored value without a test;
  an id that converts to 0 would differ. Kept raw with a predicate.
- **An enum with payload for the column and sphere motion:** the same
  sparkle may be moved by either in turn (the holders choose per frame);
  the fields keep one layout (O3).
- **Separate helpers for C13's and C14's distance:** the same calls with
  the same bands.

## 11. Open questions

- **Q-4dL5-9 (against the interface F8). The last parameter of
  `update_magic_column` and `update_magic_sphere`.** Both are an optional
  rotation (Euler angles) that turns each sparkle's point; the interface
  has `out: &mut Vec3` and `argument: i32`. Recommended: `rotation:
  Option<&Vec3>` for both, and `offset: Option<&Vec3>` (the C tests both
  for NULL).
  **Answered (2026-11-18, P2-110):** `rotation: Option<&Vec3>` and `offset: Option<&Vec3>` for both; the interface F8 is corrected.
- **Q-4dL5-10 (against the interface F8). `set_tint`'s colour and
  `apply_magic_tint`'s argument.** The colour is an integer RGB vector
  (`IntRgb`, copied as such), the argument a scissor handed to
  `tint_active_scissor`. Recommended: `set_tint(TintStrength, &IntRgb)`,
  `apply_magic_tint(effect, scissor: i32)`.
  **Answered (2026-11-18, P2-111):** `set_tint(TintStrength, &IntRgb)` and `apply_magic_tint(effect, gfx: &mut DisplayList)`: bt_render's `tint_active_scissor` takes `list: &mut DisplayList` (checked in `crates/bt-render/src/effects/tint.rs`), so the word is the caller's display list.
- **Q-4dL5-11 (against 5-0 / wave 5). `chnewmumbo_entrypoint_0` as an
  up-call.** Recommended: `NpcMumboWorld::npc_mumbo_bag_point(mumbo) ->
  Vec3` (R-up; the callee copies a vector of the NPC's local block).
  Wave 5's Mumbo implements it.
  **Answered (2026-11-18, P1-16):** one trait per callee module (R-up): `NpcMumboWorld::npc_mumbo_bag_point`, implemented by wave 5's Mumbo.

## 12. Checks

- [x] The C of all 41 functions read in full; each once in §5.
- [x] Stop points: C7, C12, C14, C21 (conversions), C10/C11 (range),
      C26 (no NPC); wraps: C7 `as i16`, C18 `as i16`, C22 `as u8`.
- [x] Thresholds with specials (§9); C3/C4's random context fixed by the
      generator.
- [x] Table pointers: none beyond the ROM vectors and the descriptor.
- [x] Flags and closed sets: T3 (O2), `music_mode`, `drawn`,
      `fades_with_distance` (O1), `tint_strength` (O2), `light` (O4 not
      applied, with reason).
- [x] No `&mut` output.
- [x] Grep: no magic effect type in the crates; `IntRgb`,
      `lerp_int_rgb`, `rotate_xyz`, `remap_clamped`, `LightList`
      exist.
- [x] Declarations compile (`src/mumbo_magic.rs`).
- [ ] Not checked: the port names of the sprite batch calls
      (`func_800E2588` and the four after it) and of `func_800D674C`; the
      speed fields' offsets in `MumboSpark29` (C4's order).
