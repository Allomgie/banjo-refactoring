# Plan: the ambient effect kinds (group 4d L5, unit 8)

From `ch/sounder.c` (4), `ch/appearfx.c` (10), `ch/floorbubbles.c` (4),
`ch/hot/floorsmoke.c` (5), `ch/rainripples.c` (4), `ch/drips.c` (6),
`ch/waterfall/fx.c` (5), `ch/weather.c` (17); decomp `dd255b2`. Modules
`effects::{ambient_sounder, appear_fx, floor_bubbles, floor_smoke,
rain_ripples, water_drips, waterfall, weather}` (crate `bt_game_core`).
The group's section (§0) and the progress note: `water_presets.md`.

## 1. Summary

Eight placed actor kinds that make ambience, all reached through the
marker registry (`ge/markersDll`) except the appear effect, which wave 5
starts. The **ambient sounder** plays one of two loop sounds by its
instance number. The **appear effect** rises a swarm of sprites around
an actor that materialises, ducks a music track while it runs, may play
a sound, start a track, link itself to the target and fade the target
in, then fades out. The **floor bubbles** release bursts of bubbles from
ten floor points under water, the **floor smoke** puffs smoke from random
points of its territory (by map variant), the **rain ripples** spawn
ripples at the territory's points while it rains, the **water drips**
drop water from random points of the territory with a splash or a ripple
where they land, the **waterfall** spawns falling water along a segment
near the camera, and the **weather** kinds switch the weather (leaves,
rain, falling weather) when the player crosses a zone line, or start or
clear it.

Shape: one `ActorInfo<W>` getter per kind (eight for the weather), kind
state in `KindBlock` slot 0 and the actor's local (R-local); the appear
effect's start is a deferred call plus two `EffectsWorld` methods (NEW);
the drips' two landing callbacks are `BounceHook<W>` functions (§0.2).

## 2. Contract (ids C…)

Unless a row says otherwise: no wrap, nothing not observable. "The
instance number" is the actor's +0x74 bits 15..7 (4a g3's name; the
kinds use it as a parameter); "the kind value" the low nine bits of
+0x6C (Q-4dL5-15); "the kind state" +0x70 bits 15..10 (4a's
`kind_state()`); "the territory" +0x70 bits 31..25 (4a's
`territory_group()`, stored plus one). The territory's node calls
(`func_800CC5F4` the count, `func_800CC63C` a node, `func_800CD08C` a
random point) are `world::spatial`'s through `SpatialWorld` (R-lower).

| Id | Original, callers | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chsounder_entrypoint_0`; the registry | – | – (the descriptor: update C2, alternative update `follow_path`, draw `func_8010A730`, on remove C3, first update C4, spawn) | none | – | none | – | the descriptor's data | – |
| C2 | `func_80800000_chsounder`; update | the instance number | 0x32 or 0x33: the kit's loop sound (`_subaddieaudioloop_entrypoint_5`, the actor's position, 1, −1, the ROM row of each); others nothing | none | the instance number | none | 0x32, 0x33, another | the ROM rows by symbol | – |
| C3 | `func_80800078_chsounder`; on remove | – | – (empty) | none | – | none | – | – | – |
| C4 | `func_80800080_chsounder`; first update | – | – (empty) | none | – | none | – | – | – |
| C5 | `chappearfx_entrypoint_0`; the registry | – | – (the descriptor: update C7, alternative update `follow_path`, draw C10, on remove C8, first update C6, spawn, message C9) | none | – | none | – | the descriptor's data | – |
| C6 | `func_8080000C_chappearfx`; first update | – | – (empty) | none | – | none | – | – | – |
| C7 | `func_80800014_chappearfx` [D: K&R]; update | slot 0 (T1, T2), the kind state, the actor's timer (+0x58), position | the frame parity (`masked(1)`) clear: C11; state 1: ducked := 1, `fade_track(0x1C, −1, 500)`; `step_timer` done: kind state 2 (`func_80101FDC`), the timer := 1.2; state 2: `step_timer`; alpha := `remap_clamped(timer, 0, 1.2, 16, 255)`; done: ducked 0, `fade_track(0x1C, 0, 500)`, `stop_track_at_zero(0x1C)`, the actor removed (`func_800FFAB0`); else ducked 1 and the fade again; flag 8 and the link valid (kit `_subaddielink_entrypoint_2`): the position := the linked actor's (`_entrypoint_4`); the frame time; per particle: height += dt × rise, angle += dt × orbit, roll += dt × spin; height ≥ max: removed (the last copied over it) | **the alpha's conversion** (float to unsigned, 16 to 255); **per particle two** (`truncate_to_i32`: height, angle) | – | the alpha `as u8`; height and angle `as i16` | states 1, 2, other; done and not; flag 8; the link valid and not; a particle at the max; the last removed | the particles' vector and its length | – |
| C8 | `func_8080031C_chappearfx` [D: K&R]; on remove | ducked | ducked: 0, `fade_track(0x1C, 0, 500)`, `stop_track_at_zero(0x1C)` | none | – | none | ducked and not | – | – |
| C9 | `func_80800360_chappearfx` [D: K&R]; message hook | the link | 0x95: the kit's link refreshed (`_subaddielink_entrypoint_3`), `true`; others `false` | none | `message` | none | – | – | – |
| C10 | `func_808003A0_chappearfx`; draw | slot 0, the activity bit 12 (+0x7C) | the bit := 1; particles: the sprite of the ROM row `kind` (`func_800D674C`); `set_combine_mode` (0 with flag 0x10, else 1); `begin_batch`; `set_keep_small(1)`; per particle: scale = the actor's × the particle's; the point = the position, `add_assign_xz_direction(angle, radius)`, + height; `set_roll`; `draw_batched_billboard(frame, point, size, alpha)`; `end_batch` | **the row** past the table (O5 panic "appear effect kind outside the table") | `kind` | none | count 0 and more; flag 0x10 | the ROM row by index (O14) | – |
| C11 | `func_80800554_chappearfx` [D: K&R]; C7 | slot 0 | count < capacity: **random** (seven draws, in order): the angle (0 to 359), the orbit speed (250 to 350, integer), the rise factor (0.8 to 1.2) × `remap_clamped(max − min, 0, 500, 30, 350)`, the frame (`chance(0.5)`), the scale (0.8 to 1.4), the roll (0 to 360), the spin (−200 to 200, integer); height := min; count + 1 | **two conversions** (`truncate_to_i32`: the angle, the rise) | – | `as i16` each, and the integers' | count at the capacity | – | – |
| C12 | `chappearfx_entrypoint_1`; wave 5 (12 TUs) | the target's marker (its first word) | the deferred call (kit `_chbaddiesetup_entrypoint_4`) of C14 with the marker, flags, kind, the size scale's bits | none | the size scale as float bits [D: the C passes a word] | none | – | the deferred words | – |
| C13 | `chappearfx_entrypoint_2` [D: the declared types are wrong: the first is the actor, the second the flags]; wave 5 (3) | as C12 | C14 at once with the same four | none | as C12 | none | – | – | – |
| C14 | `chappearfx_entrypoint_3`; the deferred call of C12, C13 | the target (from the marker, `func_80106790`), its model's half heights (+0x88, +0x8A), scale; writes the new actor and slot 0 | the appear actor (0x3D9) spawned at the target (`func_80108528`); radius = (the target's radius (`func_80103EAC`) + 20) × size scale; max = max(50, +0x8A × scale); min = min(0, +0x88 × scale); count = `remap_clamped(max − min, 0, 500, 15, 40)`; the block (count particles); the timer 3; the header (capacity, count 0, the radius thrice as the code stores it, max, min, alpha 255, flags, the link's init (kit `_subaddielink_entrypoint_0`), kind); the actor's scale from the ROM row `kind`'s second word (`func_80102FDC`); flag 2: the kit's quick sound (ROM row); 4: `start_track_at(0x10)`; 8: the link to the target's marker (`_subaddielink_entrypoint_1`); 0x20: the target faded in (kit `_subaddiefade_entrypoint_2`) | **four conversions** (`truncate_to_i32`: radius, max, min, count); **the row** (as C10) | `flags`, `kind` | the four stored `as i16`; radius + 400 `as i16` | each flag; kind 0 to 3 and 4; count 15 and 40 | the ROM row (O14) | – |
| C15 | `func_80800000_chfloorbubbles`; update | slot 0 (ten points), the local's surface height (+0x1C), the kind value (the current point) | **random** `next_unit` < 0.1: the capacity `next_int_in(0, 5)`; a new emitter (`manager::add`); `run_script(emitter, the current point, none, 1, ROM script)`; `set_max_y(the surface height)`; `spawn(capacity)`; **random** `next_unit` < 0.75: the kind value := `next_int_in(0, 10)` | **the height's conversion** (`truncate_to_i32`) | the kind value as the point's index | `as i16` | the draws at 0.1 and 0.75; capacity 0 | – | – |
| C16 | `func_8080010C_chfloorbubbles`; first update | writes slot 0, the local's surface height | per point (ten): **random** the angle (0 to 359), the distance (0 to instance number × 10); `set_xz_direction`, + position; the floor between 100 above and 100 below (kit `_subaddie3d_entrypoint_0`) into its height; then the water surface over the actor (kit `_subaddie3d_entrypoint_1`, 500 up) into the local | none | – | none | instance number 0 | – | the local unchanged when no surface is found |
| C17 | `func_80800244_chfloorbubbles`; on remove | – | – (empty) | none | – | none | – | – | – |
| C18 | `chfloorbubbles_entrypoint_0`; the registry | – | – (update C15, alternative update `follow_path`, draw, on remove C17, first update C16, spawn) | none | – | none | – | the descriptor's data | – |
| C19 | `chhotfloorsmoke_entrypoint_0`; the registry | – | – (update C21, alternative update, draw, first update C20, spawn) | none | – | none | – | the descriptor's data | – |
| C20 | `func_8080000C_chhotfloorsmoke`; first update | lifecycle bit 20, the kind value | bit 20 := 1; the current map (`func_800EA05C`): 0xD1: variant 1; 0x12B: bit 20 := 0, variant 2; else variant 0 | none | – | none | the two maps and another | – | – |
| C21 | `func_80800090_chhotfloorsmoke`; update | the kind state, timer | state 1: C22; 2: `step_timer` done: state 1 | none | – | none | states 1, 2, other | – | – |
| C22 | `func_808000FC_chhotfloorsmoke` [D: K&R]; C21 | the variant, territory | variant 1: game flag 0x66F clear: return (state stays 1); **random** the interval 1 to 1.5 (variants 1, 2) or 2 to 3; a random point of the territory's volume (`func_800CD08C`, territory − 1) with the actor's height; C23; state 2; the timer := interval | none | the territory word | none | each variant; the flag set and clear | – | – |
| C23 | `func_808001E8_chhotfloorsmoke` [D: K&R, the position as an `int`]; C22 | the variant, lifecycle bit 20 | the point in view (`camera::current::sphere_is_visible`, 500): `run_script(no emitter, the point 20 below, the point 400 below, 1, the ROM script of variant 2 or the other)`; bit 20 and the flag 0x66F clear: the kit's quick sound (ROM row) | none | – | none | in view and not; bit 20; the flag | the ROM rows by symbol | – |
| C24 | `chrainripples_entrypoint_0`; the registry | – | – (update C26, alternative update, draw `func_80101870`, first update C25, spawn) | none | – | none | – | the descriptor's data | – |
| C25 | `func_8080000C_chrainripples`; first update | writes the local's height (+0x2C) | C27 + 4 | none | – | none | – | – | – |
| C26 | `func_80800040_chrainripples`; update | the local's next point (+0x28) and height, the instance number, territory | the rain (`weather::rain_handle`) present and `is_raining`: count = instance number × the frame time; the territory's node count; count > 0: the emitter of slot 3 (`move_slot_emitter`); per ripple: the node at the next point; **random** the angle (0 to 359), the distance (0 to the node's radius, +0x0C); `add_assign_xz_direction`; height := the local's; `run_script(emitter, point, none, 1, ROM script)`; next + 1, back to 0 at the node count | **the count's conversion** (`truncate_to_i32`) | the territory word | none | raining and not; count 0, 1, more; the wrap of the next point | – | – |
| C27 | `func_808001FC_chrainripples` [D: K&R]; C25 | – | the floor cast from 100 above to 100 below (`floor_below`, the code's filter): a hit: its height; else the actor's | none | – | none | hit and miss | – | – |
| C28 | `chdrips_entrypoint_0`; the registry | – | – (update C31, alternative update, draw, on remove C33, first update C32, spawn) | none | – | none | – | the descriptor's data | – |
| C29 | `chdrips_entrypoint_1`; the landing callback of C31 (`set_last_bounce_callback`) | – | **random** the pitch 1 to 1.4 × 1023; `play_packed_positional(pitch << 21 plus the code's sound, position, the code's volume word)`; `spawn_ripple(0, position)` (unit 1, through `EffectsWorld`) | **the pitch's conversion** (float to unsigned) | – | the pitch `as u16` | – | – | the first argument (unread; the hook type drops it) |
| C30 | `chdrips_entrypoint_2`; as C29 | – | a new emitter of 5 (`manager::add`); `set_box_range(−50, 0, −50, 50, 0, 50)`; `set_min_y(position's height)`; `run_script(emitter, position, none, 1, ROM script)`; **random** pitch; the packed sound (the other code sound) | **the height's and the pitch's conversions** | – | the height `as i16`, the pitch `as u16` | – | – | as C29 |
| C31 | `func_80800260_chdrips` [D: K&R]; update | slot 0 (points), the kind value (current point), the instance number (point count), yaw | **random** `chance(yaw × 0.333 / 360)`: a new emitter of 1; the current point: in water: C29 as the landing callback, else C30; `set_min_y(the point's landing height)`; `run_script(emitter, point, none, 1, ROM script)`; `spawn(1)`; **random** the kind value := `next_int_in(0, count)` | **the height's conversion** | the kind value as the index | `as i16` | the chance at yaw 0 and 360; in water and not | which hook was set (logged) | – |
| C32 | `func_80800394_chdrips`; first update | the territory, writes the instance number, slot 0 | no territory: the actor removed by its marker (`func_800FFA88`), return; the instance number below 51: 60; then − 50 (stored); the block (count points); the node count; per point **random** (three draws): a node `next_int_in(0, nodes)`, the angle (0 to 359), the distance (0 to the node's radius); the point; the floor below (kit 3d entry 0, to 5000 below) as the landing height, else the node's height; the water surface (kit 3d entry 1) else landing − 50; landing below the water: landing := water, in water | none | the territory word | none | no territory; instance number 50, 51, 52 and more; a floor found and not; water above and below | the points' vector | – |
| C33 | `func_808005CC_chdrips` [D: K&R]; on remove | slot 0 | the block resized to 0 (`func_80100074`) | none | – | none | – | – | – |
| C34 | `chwaterfallfx_entrypoint_0`; the registry | – | – (update C36, alternative update the standard, draw, first update C35, spawn, message C37) | none | – | none | – | the descriptor's data | – |
| C35 | `func_8080000C_chwaterfallfx`; first update | writes the local (T7), +0x50, +0x54, the timer, lifecycle bit 20, the territory word's bit 0 | the yaw's direction and its perpendicular (`vec2`); × instance number; end A = position + it (+0x28), end B = position − it (+0x18); length; the cull radius := 0.6 × length (+0x34); the counter (+0x54) := 0; bit 20 := the territory word's bit 0, which is cleared; the drop count (+0x24) := length / 25 + 8; the timer := 0; the rate (+0x50) := count × 1.5 | **the drop count's conversion** (`truncate_to_i32`) | – | none | instance number 0; bit 0 set and not | – | – |
| C36 | `func_80800148_chwaterfallfx`; update | the loop sound (+0x5F), lifecycle bits 19 and 20 | the kit's loop sound (position, 1, 0xC80, ROM row); a loop sound: bit 19 clear: `sfx::set_volume(sound, 11000)`, bit 19 := 1; none: bit 19 := 0; bit 20 clear: C38 | none | +0x5F | none | a sound and none; bit 19; bit 20 | – | – |
| C37 | `func_808001E4_chwaterfallfx`; message hook | – | – (`false` for every message) | none | – | none | – | – | – |
| C38 | `func_808001F8_chwaterfallfx` [D: K&R]; C36 | the local, the rate, the timer, the counter | the camera's position (`camera::view::position`); within 5000 (squared distance below 25 000 000) and **in view (`sphere_is_visible` with the cull radius's bit pattern as a number, G)**: the emitter of slot 0x23; the timer += rate × dt; whole units counted off; per drop: **random** `next_float_in(0, 1)`; the point = `lerp(end A, end B, t)`; the target = the point moved 100 back along the yaw, + 100 up; `run_script(emitter, point, target, scale × 1.15, ROM script)`; the counter + 1, 0 at the drop count | none | the radius's bits | none | the distance at 5000; units 0, 1, more | – | – |
| C39 | `func_80800000_chweather`; the zone rows' condition | – | – (`true`) | none | – | none | – | – | – |
| C40 | `func_8080000C_chweather`, `func_80800050_chweather`, `func_80800094_chweather`; the zone rows' conditions | the player's position (`func_8010D254`) | z < −1700; z > 1700; x > 1700 | none | – | none | each at ±1700 | – | – |
| C41 | `chweather_entrypoint_0` to `_7`; the registry | – | – (eight descriptors: kinds 0x204 to 0x209 with update C43, kind 0x20A with C44, kind 0x20B with C45; each with message C46, draw `func_8010A730`, spawn) | none | – | none | – | the descriptors' data | – |
| C42 | `func_80800138_chweather`; C43, C46 | the kind state (the weather), the actor id (+0x6C bits 20..9) | new 3: the leaves' `start` (`weather::ensure_leaves`); old 3: their `stop`; new 4: the rain (`ensure_rain`), the zone row of the actor's kind, `start`; the row's option: `start_cycle(5, 30, 5, 30)`; old 4: the rain's `stop`; new 5: `allocate_falling`, `start_spawning`; old 5: `allocate_falling`, `stop_spawning`; the kind state := new | **the row** past the six (O5 panic "weather zone row outside the table"; only kinds 0x20A/0x20B reach it, and only with new 4, which their callers never pass) | the actor id | none | each state pair; the option set and not | the ROM row by index (O14) | – |
| C43 | `func_808002A8_chweather`; update of kinds 0x204 to 0x209 | the kind state, the zone row | state 2 and the row's condition true: C42 with the row's state; state not 2 and the condition false: C42 with 2 | as C42 | the row's state | none | each state; the condition both ways | the condition column (a function of this file per row) | – |
| C44 | `func_8080035C_chweather`; update of kind 0x20A | – | `func_8010C500` true: the weather's `start` | none | – | none | true and false | – | the C's missing return value |
| C45 | `func_8080038C_chweather`; update of kind 0x20B | – | as C44 with `clear` | none | – | none | – | – | as C44 |
| C46 | `func_808003BC_chweather`; message hook of all eight | – | 0x95: C42 with 2, `true`; others `false` | none | `message` | none | – | – | – |

**Exceptions.** O6: none. O7: none (the empty hooks C3, C4, C6, C17, C37
are each one descriptor's; see unit 7 §10). O9: none.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the appear effect's slot 0 (header 0x1C, particles 0x14 each) | game state | `AppearFx` (T1) with `Vec<AppearParticle>` (T2) |
| the floor bubbles' slot 0 (ten points), local +0x1C | game state | `[Vec3; 10]`; `FloorBubblesLocal { surface_y: f32 }` (R-local) |
| the rain ripples' local +0x28, +0x2C | game state | `RainRipplesLocal { next_point: i32, height: f32 }` |
| the drips' slot 0 (0x14 each) | game state | `Vec<DripPoint>` (T4) |
| the waterfall's local +0x18 to +0x37 | game state | `WaterfallLocal` (T7) |
| the waterfall's +0x50, +0x54 | 4a's `target_pitch`, `target_yaw` | the rate (an `f32`, as 4a's type) and the counter (an `i32` in an `f32` field: `to_bits`/`from_bits`; a demand, Q-4dL5-19) |
| lifecycle bits 19, 20; territory bit 0; the instance number (written by the drips) | 4a's fields | Q-4dL5-19 |
| the zone table (six rows), descriptors, scripts, sound rows, the appear rows | ROM content | by symbol (O14) |

## 4. Types (ids T…)

- **T1 `AppearFx`** (`KindState`, fixed): `capacity: i16`, `flags:
  AppearFlags`, `radius: i16`, `max_y: i16`, `min_y: i16`, `alpha: u8`,
  `ducked: bool` [O1: 0 and 1], `kind: AppearKind`, `radius_again: i16`
  (+0x10, stored, unread), `cull_radius: i16` (+0x12, radius + 400,
  unread), `link: TargetLink` (the kit's 8 bytes), `particles:
  Vec<AppearParticle>` (the count is the length).
- **T2 `AppearParticle`**: `orbit_speed`, `rise_speed`, `frame`, `angle`,
  `height`, `spin_speed: i16`, `roll: f32`, `scale: f32`.
- **T3 `AppearFlags(pub i32)`** [O2]: `SOUND = 2`, `START_TRACK = 4`,
  `LINK = 8`, `PLAIN_COMBINE = 0x10`, `FADE_TARGET = 0x20`.
  **`AppearKind(i32)`** [O5]: 0 to 3; panic outside ("appear effect
  kind outside the table"). Narrowing's source: the calls (12 TUs for
  C12, 3 for C13) pass literals; no table, no pointer.
- **T4 `DripPoint`**: `position: Vec3`, `landing_y: f32`, `in_water:
  bool` [O1].
- **T5 `FloorSmokeVariant(pub u16)`** [O2]: `OTHER = 0`, `BOILER = 1`,
  `ARENA = 2`.
- **T6 `WeatherState(pub u8)`** [O2, the kind state]: `NONE = 2`,
  `LEAVES = 3`, `RAIN = 4`, `FALLING = 5`.
- **T7 `WaterfallLocal`**: `end_b: Vec3` (+0x18), `drop_count: i32`
  (+0x24), `end_a: Vec3` (+0x28), `cull_radius: f32` (+0x34).
- **T8 `ZoneWeatherRow`**: `state: WeatherState`, `rain_option: i16`
  (from ROM), `condition: ZoneCondition` (an enum of C39/C40's four
  functions; the column's pointers are this file's relocations; the
  adapter checks each row's mapping).
- Real: `BounceHook<W>` (§0.2), `DeferredHook<W>`, `TargetLink` (the
  kit's link, 4c), `EmitterId`.

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chsounder_entrypoint_0` | `ambient_sounder::ambient_sounder_entry<W>() -> ActorInfo<W>` | ported | C1 | fixed |
| F2 | `func_80800000_chsounder` | private `play_ambient_loop` | ported | C2 | fixed |
| F3 | `func_80800078_chsounder` | private `ambient_sounder_on_remove` (empty) | ported | C3 | fixed |
| F4 | `func_80800080_chsounder` | private `ambient_sounder_first_update` (empty) | ported | C4 | fixed |
| F5 | `chappearfx_entrypoint_0` | `appear_fx::appear_fx_entry<W>() -> ActorInfo<W>` | ported | C5 | fixed |
| F6 | `func_8080000C_chappearfx` | private `appear_fx_first_update` (empty) | ported | C6 | fixed |
| F7 | `func_80800014_chappearfx` | private `update_appear_fx` (helper `move_appear_particles`) | ported | C7 | fixed |
| F8 | `func_8080031C_chappearfx` | private `release_ducked_track` | ported | C8 | fixed |
| F9 | `func_80800360_chappearfx` | private `appear_fx_on_message` | ported | C9 | fixed |
| F10 | `func_808003A0_chappearfx` | private `draw_appear_fx` | ported | C10 | fixed |
| F11 | `func_80800554_chappearfx` | private `add_appear_particle` | ported | C11 | fixed |
| F12 | `chappearfx_entrypoint_1` | `EffectsWorld::appear_effect(target: ActorIndex, flags: AppearFlags, kind: AppearKind, size_scale: f32)` (NEW) | ported | C12 | fixed |
| F13 | `chappearfx_entrypoint_2` | `EffectsWorld::appear_effect_now(target, flags, kind, size_scale)` (NEW; calls F14 with the words) | ported | C13 | fixed |
| F14 | `chappearfx_entrypoint_3` | `appear_fx::appear_effect_later<W>(world, arguments: &[u32])` (a `DeferredHook<W>`) | ported | C14 | fixed |
| F15 | `func_80800000_chfloorbubbles` | private `release_floor_bubbles` | ported | C15 | fixed |
| F16 | `func_8080010C_chfloorbubbles` | private `place_floor_points` | ported | C16 | fixed |
| F17 | `func_80800244_chfloorbubbles` | private `floor_bubbles_on_remove` (empty) | ported | C17 | fixed |
| F18 | `chfloorbubbles_entrypoint_0` | `floor_bubbles::floor_bubbles_entry<W>()` | ported | C18 | fixed |
| F19 | `chhotfloorsmoke_entrypoint_0` | `floor_smoke::floor_smoke_entry<W>()` | ported | C19 | fixed |
| F20 | `func_8080000C_chhotfloorsmoke` | private `pick_floor_smoke_variant` | ported | C20 | fixed |
| F21 | `func_80800090_chhotfloorsmoke` | private `update_floor_smoke` | ported | C21 | fixed |
| F22 | `func_808000FC_chhotfloorsmoke` | private `emit_floor_smoke` | ported | C22 | fixed |
| F23 | `func_808001E8_chhotfloorsmoke` | private `floor_smoke_at(world, actor, position: &Vec3)` | ported | C23 | fixed |
| F24 | `chrainripples_entrypoint_0` | `rain_ripples::rain_ripples_entry<W>()` | ported | C24 | fixed |
| F25 | `func_8080000C_chrainripples` | private `rain_ripples_first_update` | ported | C25 | fixed |
| F26 | `func_80800040_chrainripples` | private `spawn_rain_ripples` | ported | C26 | fixed |
| F27 | `func_808001FC_chrainripples` | private `ground_height(world, actor) -> f32` | ported | C27 | fixed |
| F28 | `chdrips_entrypoint_0` | `water_drips::water_drips_entry<W>()` | ported | C28 | fixed |
| F29 | `chdrips_entrypoint_1` | `water_drips::drip_into_water<W>(world, position: &Vec3)` (a `BounceHook<W>`) | ported | C29 | fixed |
| F30 | `chdrips_entrypoint_2` | `water_drips::drip_onto_ground<W>(world, position: &Vec3)` (a `BounceHook<W>`) | ported | C30 | fixed |
| F31 | `func_80800260_chdrips` | private `release_drip` | ported | C31 | fixed |
| F32 | `func_80800394_chdrips` | private `place_drip_points` | ported | C32 | fixed |
| F33 | `func_808005CC_chdrips` | private `free_drip_points` | ported | C33 | fixed |
| F34 | `chwaterfallfx_entrypoint_0` | `waterfall::waterfall_entry<W>()` | ported | C34 | fixed |
| F35 | `func_8080000C_chwaterfallfx` | private `place_waterfall` | ported | C35 | fixed |
| F36 | `func_80800148_chwaterfallfx` | private `update_waterfall` | ported | C36 | fixed |
| F37 | `func_808001E4_chwaterfallfx` | private `waterfall_on_message` (`false`) | ported | C37 | fixed |
| F38 | `func_808001F8_chwaterfallfx` | private `spawn_waterfall_drops` | ported | C38 | fixed |
| F39 | `func_80800000_chweather` | private `always` | ported | C39 | fixed |
| F40 | `func_8080000C_chweather`, `_50`, `_94` | private `player_z_below`, `player_z_above`, `player_x_above` | ported (3) | C40 | fixed |
| F41 | `chweather_entrypoint_0` to `_5` | `weather::zone_weather_entry_204<W>()` to `_209` (by kind id) | ported (6) | C41 | fixed |
| F42 | `chweather_entrypoint_6`, `_7` | `weather::weather_starter_entry<W>()`, `weather_clearer_entry<W>()` | ported (2) | C41 | fixed |
| F43 | `func_80800138_chweather` | private `switch_weather(world, actor, new: WeatherState)` | ported | C42 | fixed |
| F44 | `func_808002A8_chweather` | private `update_zone_weather` | ported | C43 | fixed |
| F45 | `func_8080035C_chweather` | private `start_weather_when_ready` | ported | C44 | fixed |
| F46 | `func_8080038C_chweather` | private `clear_weather_when_ready` | ported | C45 | fixed |
| F47 | `func_808003BC_chweather` | private `weather_on_message` | ported | C46 | fixed |

55 originals: 55 planned (F40 three, F41 six, F42 two), none merged,
split, deferred or dropped.

Bounds: `AmbientBounds: KindStates + ActorsWorld + FrameworkWorld +
SpatialWorld + CameraWorld + ParticleWorld + WeatherWorld + SoundWorld +
MusicWorld + SpriteWorld + RngWorld + TimeWorld + DeferredWorld +
ProgressWorld + PlayerWorld + EffectsWorld`.

## 6. The cut

One file per module, `effects/{ambient_sounder, appear_fx,
floor_bubbles, floor_smoke, rain_ripples, water_drips, waterfall,
weather}.rs`. C7 (58 lines) splits off `move_appear_particles`; C14 (45)
stays whole.

## 7. Idioms

- **Swap removal** (C7): `Vec::swap_remove` copies the last over the
  removed and shortens by one, as the C; the loop index does not advance
  after a removal.
- **The deferred words** (C12 to C14): the size scale as `to_bits`; F13
  hands F14 the same words, so one function reads them.
- **The weather's order** (C42): the new weather starts before the old
  stops (the C's order); a switch to the same state never happens (C43
  and C46 only pass the row's state from 2 and 2 from another), so the
  order is observable only through the calls' log.
- **The zone row** (C42, C43) is indexed by the actor id less 0x204; the
  condition column is an enum dispatched by `match`.
- **`func_8010C500`, `func_8010D254`** (4a's or wave 5's, not in the
  snapshot): through `PlayerWorld` by their original names until named.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| N1: `AppearFX49`, `AppearParticle`, `AFXE_` | T1, T2 (one particle type) |
| N2: `DripPoint49`, `DripActorCount` | T4; the count is the instance number |
| N3: `WeatherPreset`, `WeatherCondition1408` | T8 (one row type) |
| N4: `FloorBubblePoint` | `Vec3` |
| N5: the weather kinds 0x204 to 0x20B | §5 F41, F42 |

## 9. For the specification and the adapter

- State: T1 with flags and kinds 0 to 3 and 4; particles at the max
  height; T4 in and out of water; T7; the weather state pairs; the
  instance numbers at 0, 50, 51, 0x32, 0x33.
- Stubs: the random generator (C11 seven draws; C15 two to four; C16
  two per point; C22 one; C26 two per ripple; C29, C30 one; C31 one or
  two; C32 three per point; C38 one per drop), the frame time and
  parity, the timers, the music (logged), the sprites (logged), the
  particles (logged; the bounce hook set), the floor and water probes
  (found and not), the territory's nodes, the camera (position, sphere
  test), the map id, the game flag, the weather handles, the player's
  position, the kit's link, sound and fade, the deferred call, the spawn.
- Thresholds: C7's timer at 0; C11's capacity; C14's count bounds;
  C15's draws at 0.1 and 0.75; C26's count at 0 and 1; C32's instance
  number at 50/51; C38's distance at 5000 and the units; C40's ±1700.
- Unit tests only: the descriptors; `ZoneCondition`'s mapping per row
  (the adapter compares the ROM's pointers with the enum).
- DEVIATIONS (Q-4dL5-18, P1-23): C38 passes the waterfall's cull radius
  to the sphere test as its bit pattern converted to a number, so the
  view test always passes within the 5000 distance. Reproduced, a glitch
  candidate (performance only, nothing visible).

## 10. Considered and rejected

- **One getter for the eight weather kinds** (a parameter): eight
  originals with their own aliases; a merge needs identical functions.
- **The waterfall's sphere test with the radius as a float** (fixing
  C38): the original converts the radius's bit pattern; the port
  reproduces it (Q-4dL5-18).
- **`AppearFx::count` as a field**: the vector's length is the count;
  the adapter writes it back.

## 11. Open questions

- **Q-4dL5-18 (G, glitch candidate). The waterfall's cull radius** is
  passed to the sphere test as its bit pattern converted to a number (a
  value near 10^9), so the view test always passes within the 5000
  distance. Recommended: reproduce (G), a DEVIATIONS row; a glitch
  candidate (performance only, nothing visible).
  **Answered (2026-11-18, P1-23):** reproduce, with the G row (a DEVIATIONS row, a glitch candidate; §9); no fix.
- **Q-4dL5-19 (against 4a g2, L1). Kind-owned actor bits and fields.**
  Lifecycle bit 20 is used per kind (the halo's drawn, unit 7; the floor
  smoke's sound; the waterfall's "no drops"; L9's "shattered"), bit 19
  by the waterfall (the volume latch); the waterfall reads and clears the
  territory word's bit 0 and keeps an integer counter in `target_yaw`;
  the drips rewrite the instance number. Recommended: neutral views on
  4a's flag types (`kind_bit_19`, `kind_bit_20`, `territory_bit_0`), each
  kind naming its use in a local accessor; `target_yaw`'s bits through
  `to_bits`; a setter for the instance number.
  **Settled (2026-11-18, P3-19):** §E, Q-5c6-7 (a): 4a's neutral accessor per storage field (lifecycle bit 20 is `kind_latch`; bit 19, the territory bit and `target_yaw`'s word likewise neutral), each kind wrapping it in a private view, and a setter for the instance number.
- **Q-4dL5-20 (against 5-0 §5.3). The appear effect's names**
  (`appear_effect`, `appear_effect_now`) and the target as `ActorIndex`
  (the C reads the marker word from the actor; the callers pass actors).
  Recommended as planned.
  **Answered (2026-11-18, P2-167):** L5's names `appear_effect` and `appear_effect_now` in 5-0 §5.3, with the target as `ActorIndex`.

## 12. Checks

- [x] The C of all 55 functions read in full; each once in §5.
- [x] Stop points and wraps per row (the conversions; the appear row;
      the weather row).
- [x] Thresholds with specials (§9); the random draws listed.
- [x] Table pointers by symbol or index (O14); the descriptors' slots
      read; the zone table's function column handled (T8).
- [x] Flags and closed sets: T3, T5, T6 (O2); `AppearKind` (O5, with
      its source); `ducked`, `in_water` (O1).
- [x] No `&mut` output.
- [x] Grep: the weather, particle, sprite, music, sound and vector names
      in the port.
- [x] Declarations compile (`src/ambient_kinds.rs`).
- [ ] Not checked: the port names of the territory node calls
      (`func_800CC5F4`, `func_800CC63C`, `func_800CD08C`), the map id
      (`func_800EA05C`), the flag test (`func_800DA298`) and the player
      calls (not in the snapshot); the kit link's type name in 4c.
