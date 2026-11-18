# Plan: `abilities::eggs::plain` (normal, fire, ice, golden, grenade), `eggs::clockwork`, `eggs::proximity`, `eggs::explosion` (from `overlays/ch/egg/normal.c`, `fire.c`, `ice.c`, `golden.c`, `grenade.c`, `clockwork.c`, `proximity.c`, `splode.c`; decomp `dd255b2`)

Unit U5 of group 4c-6. Read `abilities.md` §0 (G2: stage F's kind
pattern; G3: the near copies) and `eggs.md` (U4: the shared egg state and
library) first.

## 1. Summary

The eight egg actor kinds: five plain eggs (blue, fire, ice, golden,
grenade) that fly or are laid, leave a trail, break on a hit and can be
collected again when they lie near the player; the clockwork egg the
player can take control of (or that explodes); the proximity egg (a mine:
lands, arms, warns the players near it by rumble, explodes); and the
explosion the grenade, proximity and clockwork eggs leave.

Shape: framework kinds in stage F's form (`ActorInfo<W>`, K2
`xxx_entry<W>()`), data block 0 `EggState` (U4 T1) for the seven eggs,
data block 1 `ProximityZones` (T1) for the proximity egg,
`ExplosionState` (T2) for the explosion. The five plain kinds are one
module with `PlainEgg` as the parameter (§6, G3).

## 2. Contract (ids C…)

"Common" names U4's library (`eggs::common`, `eggs::motion`). The trail
tick (C3) is the pattern every trail shares: timer −= dt; the interval
`remap_clamped(age, 0, span, the code's two bounds)`; while the timer is
not above 0: timer += interval, then the effect (O7: in this order).

| Id | Original, callers | Reads / writes | Calls, in order | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| C1 | `cheggnormal_entrypoint_0`, `cheggfire_entrypoint_0`, `cheggice_entrypoint_0`, `chegggolden_entrypoint_0`, `chegggrenade_entrypoint_1`, `cheggclockwork_entrypoint_0`, `cheggproximity_entrypoint_0`, `cheggsplode_entrypoint_0` (the registry, Q-5-7) | – | – | the descriptors (ROM content): their hooks are taken from the C (R-hook): update, the shared hook +0x10, draw (`_subaddiedraw25d_entrypoint_2`; proximity C21; explosion 4a `draw_nothing`), on_remove (common `on_remove`; clockwork C13), handlers (common `hit_handlers`; proximity the standard getter), first_update (common `first_update`; fire C6; explosion C39), +0x38, on_message (common `on_message`; clockwork C17; proximity C20; explosion C40) | – |
| C2 | the five plain updates `func_80800194_cheggnormal`, `func_808000B8_cheggfire`, `func_80800114_cheggice`, `func_80800110_chegggolden`, `func_80800164_chegggrenade` | the actor's state (5-0's state bits of +0x70), scale, `FINISHED`, `QUIET` | state 1 (fired): unless common `hit_test`: velocity zero (bt-core `is_zero`) → finished; else the trail, common `update`, common `expired` → finished. State 2 (laid): unless `hit_test`: scale := `remap_clamped(age, …)`; contact → the bounce sound (golden: bt-audio `play_packed_positional` with the code's words; others common `bounce_sound`); common `settled` → finished; else `near_collect_point` → common `collect`; else trail, `update`. Then finished: common `finish`; grenade: finished and not `QUIET` → 4a `DeferredCalls::push(C9, the marker)` | other states: nothing; the C's order; grenade **[D]** `int` without `return`: void (a hook) | state 1, 2, 0; each test; grenade with `QUIET` (stays finished, nothing more: as the original) |
| C3 | the trails `func_80800000_cheggnormal`, `_cheggice`, `_cheggfire`, `_chegggolden`, `_chegggrenade`, `func_808001CC_cheggproximity`, `func_80800048_cheggclockwork` (C2, C14, C23) | trail timer, age | the tick; effects (bt-render `fxegg_entrypoint_*`): normal/ice: with `VELOCITY_TRAIL` the velocity × 1/8 and one of two sprites by a draw, else one of two others by a draw; fire: no effect in the tick, then one flame per frame on even frames (`masked(1)`); golden: only with fewer than 3 panes (`pane_count`), the direction (velocity × 1/2) before the tick, its own span; grenade/proximity: the velocity (common `velocity`) before the tick, the aimed sprite; clockwork: one sprite | **random**: normal/ice one draw (`next_unit`) per tick, in order | timer exactly 0; interval at both bounds; panes 2 and 3 |
| C4 | the plain launches `cheggnormal_entrypoint_1`, `cheggfire_entrypoint_1`, `cheggice_entrypoint_1`, `chegggolden_entrypoint_1`, `chegggrenade_entrypoint_2` (U3's laid way) | scale, the state | common `clip_launch(from, at)`; `spawn_egg(the kind's id, at, owner)`; normal: homing mode `Off`; scale; sprite speed; `set_bounces(1)`; `set_fall` (the code's two values); `set_velocity`; state 2; normal: `VELOCITY_TRAIL` := 0 | **[D]** fire, ice, golden, grenade call the clip with one argument (the end point is their second argument, in the register); normal passes four (two ignored) | – |
| C5 | `cheggnormal_entrypoint_2`, `cheggfire_entrypoint_2`, `cheggice_entrypoint_2`, `chegggolden_entrypoint_2`, `chegggrenade_entrypoint_3` (U3's fired way) | scale, the state, `VELOCITY_TRAIL` | clip; spawn; scale; `set_bounces(0)`; `set_fall` (the code's values); sprite speed; velocity; state 1; normal: `VELOCITY_TRAIL` := `func_800F693C(owner)` (4c-1 facade) | – | the facade true/false |
| C6 | `func_80800228_cheggfire` (fire's first_update) | – | common `first_update` (**[D]** without arguments: the actor in the register), common `attach_light` with the overlay's colour record | – | – |
| C7 | `chegggrenade_entrypoint_0`, `cheggproximity_entrypoint_2` (deferred hooks, C2, C19) | owner | **[D]** `of_marker()` without arguments: the marker (the hook's word) in the register; C31 (the actor, the owner, `EggTypes` kind of the marker's id); common `remove(false)` | the two are the same code (§6) | – |
| C8 | `cheggclockwork_entrypoint_1` (U3, both ways) | `EggState`, `CONTROLLABLE` | clip (four arguments, two ignored); spawn (the clockwork's id); C15 (the history from `from`); `CONTROLLABLE` := the fifth argument's low bit; scale, sprite speed, `set_bounces(1)`, `set_fall`, velocity; state 2 | in this order | flag 0 and 1 |
| C9 | `func_80800124_cheggclockwork` (update) | scale, age, result | `hit_test_as(false)`: hit → 2 if `in_first_person_class_of` (P) (`func_800F693C(owner)`; P4-08) else 1. Else: scale; contact → bounce sound, 1; velocity zero → 1; age > 1 → common `finish`, 2; trail; common `update`. Then 1 or 2 and not C10 → 3; a result → 4a `defer_message(actor, result)`; none → C15 | O7: later tests overwrite the result in the C's order | each branch; age 1 ±1 ulp |
| C10 | `func_80800270_cheggclockwork` (C9, C11) | owner | `in_cutscene` (4b), `is_locked(owner)`, `input_fully_locked` (P) (`func_800F8088(owner)`, 4c-1 facade; P4-09) | all false → true | each |
| C11 | `func_808002DC_cheggclockwork` (C17) | history, owner, rotation y | 1: C10 true → C12, `send_interrupt_at(owner, 0x4C, position)`; then common `finish`. 2: C19 at the history's newest point with the rotation y's bits, the owner, 1; `mark_for_deletion`. 3: common `finish` | other values: nothing | 1 to 3 and another |
| C12 | `func_808006E8_cheggclockwork` (C11) | position, history | `clockwork_fits_at` (`func_800F6DE0`, 4c-1 facade: a valid point; P4-09) of the position, then of the three history points newest first; the first valid → position; none → the oldest | – | each point valid/invalid |
| C13 | `func_80800000_cheggclockwork`, `func_808007B4_cheggclockwork` (on_remove) | history | `send_interrupt_from(owner, 0x4D, the marker)`; the history freed (drop); common `on_remove` | – | – |
| C14 | `func_80800048_cheggclockwork` | – | C3 (the C's do/while after an `if` is the same loop) | – | – |
| C15 | `func_808007DC_cheggclockwork`, `func_80800850_cheggclockwork` (C8, C9) | history | `07DC`: allocate (bt-core: the handle block becomes `Box<[Vec3; 3]>`), three copies of the point; `0850`: shift by one, newest := position | the handle table's "full" answer (0) is not ported (bt-core's rule) | – |
| C17 | `func_808003B4_cheggclockwork` (on_message) | `CONTROLLABLE` | 5 → C11(2); 0x3D → argument 1 without `CONTROLLABLE` becomes 2, C11(argument); 0x2C, 0x9F → C11(3) | `true` for these, `false` else | each; argument 1 with/without the flag |
| C18 | `cheggclockwork_entrypoint_2` (deferred, C19) | – | the point from the three words; C32 (the point, the yaw from the word's bits as `f32`, owner, kind 5, the flag) | – | – |
| C19 | `cheggclockwork_entrypoint_3` (C11; 4d `bs/babykaz`) | – | 4b `play_positional_sound_later` (the code's values); four particle scripts (`create_from_script`, the overlay's records, counts of the code); `DeferredCalls::push(C18, x, y, z, the yaw word, owner, flag)` | in this order | – |
| C20 | `func_808000A8_cheggproximity` (on_message) | `paused`, `FINISHED` | 0x4F → `mark_for_deletion`; 0x45, 0x78 → `paused` := true; 0x40 → C25(6), `FINISHED` | `true` for these, `false` else | each |
| C21 | `func_80800164_cheggproximity` (draw) | the render mode (2 bits of +0x78), alpha (+0x9B) | alpha not 0xFF → mode 1 for the call; `_subaddiedraw25d_entrypoint_1`; mode restored | – | alpha 0xFF and 0xFE |
| C22 | `cheggproximity_entrypoint_1` (U3, fired way) | rotation y | clip; spawn (the proximity's id); scale; rotation y := `atan2_degrees(velocity x, z)`; `set_bounces(0)`; `set_fall`; velocity; sprite speed | the state stays the spawn's | – |
| C23 | `func_80800330_cheggproximity` (update), `func_8080048C`, `func_80800510` | the state, `FINISHED`, `QUIET`, `dialog` | 1: unless `hit_test`: velocity zero → C25(3); else trail, `update`, age > the code's bound → C25(2). 2: unless `hit_test`: zero → C25(3); trail, `update`, `expired` → `FINISHED`. 3, 4: C24. 5, 6: C26. Then `FINISHED` and not `QUIET`: `dialog` → `send_to_actor_id(0x2C4, 0x74, marker)`; state 6 → `DeferredCalls::push(C7, marker)`, else `mark_for_deletion` | **[D]** `8048C` is K&R `int` without `return`: void | each state; the age bound ±1 ulp |
| C24 | `func_80800588_cheggproximity`, `func_808005EC_cheggproximity` | `paused`, age | not paused: C28; not C29 and `step_timer(age)` → C25(4) (`0588`) or C25(5) (`05EC`) | the age is the countdown here | paused; timer done |
| C25 | `func_80800718_cheggproximity` (C20, C23, C24, C26) | `dialog`, gravity, age, zones | 4a `set_actor_state`; 1: dialog off; 2: `set_fall` (the code's values); 3: not collidable, dialog on, bounce sound, age := 1, `send_to_actor_id(0x2C4, 0x73, marker)`; 4: age := 3.5; 5: all eight zones and previous zones := `Out`, `play_pooled_sound(4, territory bit 0, position, script)`; 6: nothing | the C's fall-through from 5 into 6 is empty | each state |
| C26 | `func_80800650_cheggproximity` (state 5), `func_808006A4_cheggproximity` (state 6) | alpha, `FINISHED` | `0650`: C28 (**[D]** without arguments: the actor in the register), C29's rumble half (`0AFC`), alpha below 0x79 → C25(6), else alpha −= 8. `06A4`: C28, C30; the zone of `best` is `Near` → `FINISHED` | `best` none: the C indexes the zones with −1 and reads the word before the array (the last squared distance's bits): reproduced as that read (DEVIATIONS G-1) | alpha 0x79, 0x78; best none |
| C28 | `func_80800874_cheggproximity` (61 lines; C24, C26) | zones, distances, `best`, `paused` | for each slot below `slot_count`: zone `Out`; considered (state not 3 or not the owner; not paused; present; not `is_busy` (`func_800F6CC8`)) → position, `distance_squared_xz`, dy; zone from the distance bounds of the code, then the dy bounds per zone with the C's fall-through (2 → 1 → 0 → out); a zone not `Out` competes for `best` (strictly nearer); previous := zone, zone := the new one (for every slot) | `best` none when no zone | each bound ±1 ulp; dy bounds each side; ties |
| C29 | `func_80800BF4_cheggproximity` (C24), `func_80800AFC_cheggproximity` (C26) | `best`, zones, rumble timers, `dialog` | `0BF4`: best some and its zone `Close` → dialog → `send_to_actor_id(0x2C4, 0x74, marker)` (a fourth argument, ignored); `give_item(best, the proximity item, 1)`; common `egg_sparkle(position, the proximity kind)`; `mark_for_deletion`; true. `0AFC`: not paused: each slot below `slot_count` in a zone: previous `Out` → timer 1, rumble; else `step_timer` done → timer 1, rumble (4c-2 `rumble(Players::get(slot), 1, 0.25)`) | – | each |
| C31 | `cheggsplode_entrypoint_1` (C7) | `ExplosionState` | 4a `spawn_at_actor(the explosion's id, source)`; spare := false, kind, owner; kind 6 → state 3, radius of the code; kind 4 → state 2, C35; other kinds: neither | the spawn's `None`: the original reads through NULL: panic `"explosion: no actor"` (N-1, glitch candidate) | kinds 4, 5, 6 |
| C32 | `cheggsplode_entrypoint_2` (C18) | as C31 | 4a `spawn_at_point(id, point, yaw truncated to i32)`; owner, kind; spare := the flag is 0; kind 5 → state 4, C35 | as C31 (N-1) | flag 0/1 |
| C35 | `func_80800548_cheggsplode` (C31, C32) | – | `slot_in_use(owner)`, `in_first_person_class_of(owner)` (P) (`func_800F693C`) | the larger or the smaller radius of the code | each |
| C36 | `func_8080000C_cheggsplode` (49 lines; C37), `func_808007D4_cheggsplode` | time, the state, spare, light | previous time; time += dt; progress := time × the code's rate; crossing 0.12 (strictly after, strictly before) → two particle records, a third outside multiplayer; progress > 1 → 1, state 5; radius from 50 to the maximum by progress; not spare, owner in use, 4a `collect_players_within(position, radius)` → each `next_player` that `is_noticeable` → `shoot(player, owner, egg_hit_kind(kind), 5, position)`, C38; then (spare re-read: C38 may have set it) not spare → `set_querier(7)`, 4b `hit_markers_in_radius_as(position, radius, slot 2, no filter, 0, marker, the marker kind of C37)`, `clear_querier`; light → size from the radius | O7: spare is read twice, the players first | time crossing 0.12 at both sides; prev = 0.12 exactly (no effect ever); progress 1 ±1 ulp |
| C37 | `func_8080035C_cheggsplode` (update) | the state, light | 2, 3 → C36 with marker kind 0x26F; 4 → with 0x270; 5: light → the fader (stored); `mark_for_deletion` | – | each state |
| C38 | `func_80800778_cheggsplode` (C36, C39) | spare | not multiplayer, `slot_in_use(player)`, `is_busy(player)` (`func_800F6CC8`) → spare := true | **[D]** K&R void | each |
| C39 | `func_8080041C_cheggsplode` (first_update) | owner, time, position, light | owner not in use → the main player (local only); time := 0; 4b `start_shake_at` (**random**: 4b's draws); controller rumble of the owner's pad (`func_800F54F0`, bt-input `request`); position.y += 60; particle record; kind not 5 → C41; `play_pooled_sound(6, true, …)`; light := none (overwrites a light set by message 0x95 before: as the original); owner in use → C38 | in this order | owner in use or not; kind 5 |
| C40 | `func_808002A8_cheggsplode` (on_message) | spare, light | 0x9F → not multiplayer: spare := true; 0x95 → `map_light_state` > 0: new light, colour (record), placed | `true` for both (0x9F also in multiplayer), `false` else | each |
| C41 | `func_808006F0_cheggsplode` (C39) | – | emitter (`func_800B53A4(6)`), its texture by the state (3: one id, else another), the record, the emitter's count 6 | – | state 3 and other |

**Exceptions.** O6: none. O7: C3 (timer before effect), C9's result,
C36's spare. **DEVIATIONS:** N-1 (spawn `None`), G-1 (C26's read before
the zone array). **Random:** C3 (normal, ice), C39 (4b's shake).

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| egg data block 0 | game state | U4's `EggState` (`trail_timer`, `clockwork_history`, the kinds' flag bits `VELOCITY_TRAIL` 0x10, `CONTROLLABLE` 0x08) |
| proximity data block 1 (0xAC) | game state | `ProximityZones` (T1) |
| explosion data block 0 (0x14) | game state | `ExplosionState` (T2) |
| clockwork handle block (0x24) | game state (heap) | `Box<[Vec3; 3]>` in `EggState` (bt-core's memory rule) |
| the eight descriptors, the particle and sound records, the light colours | initialised data | ROM content (G5); the descriptors' hooks from the C (C1) |

## 4. Types (ids T…)

```rust
/// The five plain egg kinds (one module, G3).
pub enum PlainEgg { Normal, Fire, Ice, Golden, Grenade }
/// T1. Data block 1 of the proximity egg (0xAC bytes).
pub struct ProximityZones {
    pub dy: [f32; 8],          // +0x00
    pub distance: [f32; 8],    // +0x20 (squared, horizontal)
    pub zone: [Zone; 8],       // +0x40
    pub previous: [Zone; 8],   // +0x60
    pub rumble: [f32; 8],      // +0x80
    pub best: Option<PlayerSlot>, // +0xA0 [O4: -1]
    pub paused: bool,          // +0xA4 [O1: literal 1; zero block]
    pub dialog: bool,          // +0xA8 [O1: literals 0/1]
}
#[repr(i32)] pub enum Zone { Out = -1, Far = 0, Near = 1, Close = 2 } // [O2: literals]
/// The proximity egg's states (the actor's state bits) [O2: C25's literals].
#[repr(u8)] pub enum ProximityState { Thrown = 1, Falling = 2, Landed = 3, Arming = 4, Fading = 5, Armed = 6 }
/// T2. The explosion's data block 0 (0x14 bytes).
pub struct ExplosionState {
    pub owner: PlayerSlot,     // +0x00
    pub kind: EggKind,         // +0x04 (an s16) [O5: C31's kind from `EggTypes`, C32's 5]
    pub spare: bool,           // +0x06 [O1: 0/1 writers only] (players are not hit)
    pub time: f32,             // +0x08
    pub max_radius: f32,       // +0x0C
    pub light: Option<LightId>, // +0x10 (P2-97)
}
/// C11's argument (the message 0x3D carries any word) [O2 not closed].
pub struct ClockworkEnd(pub i32); // HAND_OVER 1, EXPLODE 2, REMOVE 3
```

Catalogue: `PlainEgg`, T1, `Zone`, `ProximityState`, T2,
`ClockworkEnd`. `LaunchWay` is U3's.

## 5. Functions (ids F…)

All fixed unless marked (P). Bounds: `EggKindBounds` = U4's
`EggActorBounds` plus `RenderWorld` (particles), `RngWorld`,
`CameraWorld` (C39), `DeferredCallsWorld` (stand-in in `src/up.rs`).

| Id | Original(s) | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | the five plain getters (C1) | `normal_egg_entry<W>()`, `fire_egg_entry`, `ice_egg_entry`, `golden_egg_entry`, `grenade_egg_entry` → `fn plain_entry<W>(kind: PlainEgg) -> ActorInfo<W>` | ported (copies that differ: the hooks) | C1 |
| F2 | the five plain updates | `update_normal<W>(world, actor)` … `update_grenade` (the descriptors' hooks) → `fn update<W>(world, actor, kind: PlainEgg)` | ported (copies that differ: trail, golden's sound, grenade's end) | C2 |
| F3 | normal's and ice's trails | `fn sparkle_trail<W>(world, actor)` | ported; ice's merged (same code once `VELOCITY_TRAIL` is clear, which no ice launch sets) | C3 |
| F4 | fire's, golden's trails | `fn flame_trail<W>`, `fn gold_trail<W>` | ported | C3 |
| F5 | grenade's and proximity's trails | `fn aimed_trail<W>` | ported; proximity's merged (duplicate) | C3 |
| F6 | `func_80800228_cheggfire` | `fire_first_update<W>(world, actor)` | ported [D] | C6 |
| F7 | the five laid launches, the five fired | `launch<W>(world, kind: PlainEgg, way: LaunchWay, from: &Vec3, at: &Vec3, velocity: &Vec3, owner: PlayerSlot) -> ActorIndex` | ported (copies that differ: the id; normal's extra stores) [D] | C4, C5 |
| F8 | `chegggrenade_entrypoint_0`, `cheggproximity_entrypoint_2` | `burst_later<W>(world, args: &[u32])` (a `DeferredHook<W>`) | ported; proximity's merged (duplicate) [D] | C7 |
| F9 | `cheggclockwork_entrypoint_0` | `clockwork_egg_entry<W>()` | ported | C1 |
| F10 | `func_80800000_cheggclockwork`, `func_808007B4_cheggclockwork` | `fn clockwork_on_remove<W>` | ported; `07B4` merged (the drop) | C13 |
| F11 | `func_80800048_cheggclockwork` | `fn clockwork_trail<W>` | ported | C14 |
| F12 | `func_80800124_cheggclockwork` | `fn clockwork_update<W>` | ported | C9 |
| F13 | `func_80800270_cheggclockwork` | `fn can_hand_over<W>(…) -> bool` | ported | C10 |
| F14 | `func_808002DC_cheggclockwork` | `fn end_clockwork<W>(…, end: ClockworkEnd)` | ported | C11 |
| F15 | `func_808003B4_cheggclockwork` | `fn clockwork_on_message<W>(…) -> bool` | ported | C17 |
| F16 | `cheggclockwork_entrypoint_1` | `clockwork::launch<W>(world, from, at, velocity, owner, controllable: u32) -> ActorIndex` | ported | C8 |
| F17 | `cheggclockwork_entrypoint_2` | `fn blast_later<W>(world, args: &[u32])` (a `DeferredHook<W>`) | ported | C18 |
| F18 | `cheggclockwork_entrypoint_3` | `clockwork::explode<W>(world, at: &Vec3, yaw_bits: u32, owner: PlayerSlot, flag: i32)` (4d calls it through the `AbilitiesWorld` method of the same name, 4c §6.4, P2-100) | ported | C19 |
| F19 | `func_808006E8_cheggclockwork` | `fn return_to_valid_point<W>` | ported | C12 |
| F20 | `func_808007DC_cheggclockwork`, `func_80800850_cheggclockwork` | `fn start_history`, `fn push_history` | ported | C15 |
| F21 | `cheggproximity_entrypoint_0` | `proximity_egg_entry<W>()` | ported | C1 |
| F22 | `cheggproximity_entrypoint_1` | `proximity::launch<W>(world, from, at, velocity, owner) -> ActorIndex` | ported | C22 |
| F23 | `func_808000A8_cheggproximity`, `func_80800164_cheggproximity` | `fn proximity_on_message<W>`, `fn proximity_draw<W>` | ported | C20, C21 |
| F24 | `func_80800330_cheggproximity`, `func_8080048C`, `func_80800510` | `fn proximity_update<W>`; `fn fly<W>(…, falling: bool)` (`048C`, `0510`: copies that differ in the end test) | ported [D] | C23 |
| F25 | `func_80800588`, `func_808005EC` | `fn count_down<W>(…, next: ProximityState)` | ported (copies that differ: the next state) | C24 |
| F26 | `func_80800650`, `func_808006A4` | `fn fade<W>`, `fn armed<W>` | ported [D]; G-1 | C26 |
| F27 | `func_80800718_cheggproximity` | `fn enter<W>(…, state: ProximityState)` | ported | C25 |
| F28 | `func_80800874_cheggproximity` | `fn update_zones<W>`; helper `fn zone_of(distance: f32, dy: f32) -> Zone` (the bounds and the fall-through) | ported | C28 |
| F29 | `func_80800BF4`, `func_80800AFC` | `fn pick_up<W>(…) -> bool`, `fn rumble_near<W>` | ported | C29 |
| F30 | `cheggsplode_entrypoint_0` | `explosion_entry<W>()` | ported | C1 |
| F31 | `cheggsplode_entrypoint_1`, `_2` | `explosion::spawn_at_actor<W>(world, source: ActorIndex, owner: PlayerSlot, kind: EggKind)`, `explosion::spawn_at<W>(world, at: &Vec3, yaw: f32, owner, kind, flag: i32)` | ported | C31, C32 |
| F32 | `func_80800548_cheggsplode` | `fn blast_radius<W>(…, owner) -> f32` | ported | C35 |
| F33 | `func_8080000C_cheggsplode`, `func_808007D4_cheggsplode` | `fn blast<W>(…, marker_kind: i32)`; helpers `fn hit_players`, `fn hit_markers` (the C's two halves) | ported; `07D4` merged (`is_noticeable`) | C36 |
| F34 | `func_8080035C_cheggsplode`, `func_808002A8_cheggsplode`, `func_8080041C_cheggsplode` | `fn explosion_update<W>`, `fn explosion_on_message<W>`, `fn explosion_first_update<W>` | ported | C37, C40, C39 |
| F35 | `func_808006F0_cheggsplode`, `func_80800778_cheggsplode` | `fn blast_emitter<W>`, `fn spare_players_if<W>(…, player)` | ported [D] | C41, C38 |

69 entries: 5 merged (ice's trail, proximity's trail, proximity's burst,
`07B4`, `07D4`), 64 ported, none dropped.

## 6. The cut, and the near copies (G3)

- `eggs/plain.rs`: `PlainEgg`, F1 to F8. `eggs/clockwork.rs`: F9 to F20.
  `eggs/proximity.rs`: T1, `Zone`, `ProximityState`, F21 to F29.
  `eggs/explosion.rs`: T2, F30 to F35. The trail tick: one private
  `fn trail_tick<W>(world, actor, span: f32, effect: impl FnMut(&mut W))`
  in `plain.rs`, used by all seven trails.
- **Duplicates** (one function): ice's trail = normal's (the flag test
  is false for every ice egg: no writer); proximity's trail = grenade's;
  proximity's deferred burst = grenade's.
- **Copies that differ** (one function, the difference a parameter or an
  arm): the five getters (the update hook; fire's first_update); the five
  updates (trail, golden's bounce sound, grenade's end); the ten launches
  (the id; normal's two stores; the way); proximity's two flights (the
  expiry test of state 2) and two count-downs (the next state).
- **Separate:** fire's, golden's, clockwork's trails (other effects and
  gates); the clockwork, proximity and explosion kinds.
- F28 (61 lines): the zone helper takes the distance and dy and returns
  the zone (the C's fall-through as a loop down the zones); the entry
  keeps the slot loop, `best` and the shift.
- F33 (49 lines): the players' half and the markers' half, in the C's
  order (O7 on `spare`).

## 7. Idioms

- C2 grenade: finished with `QUIET` (message 0x98) does nothing further:
  the egg stays finished; ported as it is.
- C7: the deferred hook's word is the marker; the C passes the address of
  its local actor variable to the explosion's spawn, which is
  `spawn_at_actor`'s "actor by reference" (not a point; checked against
  the assembly's argument).
- C28: the dy cascade is the C's intended fall-through (each zone tests
  its own height window, then tries the next farther one).
- C36: progress uses the code's reciprocal constant (the C multiplies);
  the port multiplies by the same constant, not divides.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| egg flag 0x10, 0x08 | `VELOCITY_TRAIL` (normal), `CONTROLLABLE` (clockwork: the launch's "not in a drone state", U3) |
| proximity +0xA4, +0xA8 | `paused` (P: messages 0x45, 0x78), `dialog` (the tutorial's messages to actor 0x2C4, P) |
| proximity states 1 to 6 | `Thrown`, `Falling`, `Landed`, `Arming`, `Fading`, `Armed` (P) |
| explosion +0x06 | `spare` (players are not hit) |
| `ClockworkEnd` 1, 2, 3 | `HAND_OVER` (the player takes the clockwork, interrupt 0x4C), `EXPLODE`, `REMOVE` |
| marker kinds 0x26F, 0x270 | the explosion's area-hit kinds (grenade/proximity, clockwork) |

## 9. For the specification and the adapter

- State: `EggState`, `ProximityZones`, `ExplosionState`, the history
  block; the actors' state bits, scale, alpha, render mode, rotation;
  the deferred calls and messages queued; the querier.
- Adapter: `Zone` from the i32 (−1 to 2); `best` −1 → `None`; the
  history handle → the block (0 → `None`); `PlainEgg` from the actor id.
- Specials: C3 timer 0; C9 age 1; C23's bound; C26 alpha 0x79/0x78 and
  `best` none (G-1); C28 every distance and dy bound; C36 0.12 crossing
  and progress 1; N-1 (panic test).
- Random: C3 (normal, ice), C39 (4b's shake): the RNG's state is part of
  the case.

## 10. Considered and rejected

- Five plain modules: three of the five trails, the five updates and the
  ten launches are copies (G3); one module keeps one copy.
- A trait per plain kind (`trait PlainKind`): an enum with `match` arms
  is shorter and the descriptors need plain fn hooks anyway.
- `Zone` as `Option<ZoneIn>`: `Out` is a stored value (−1) the rumble
  compares with; an enum value keeps the layout.
- Correcting C26's read before the array: defined behaviour (G-1).

## 11. Open questions (ids Q-4c6-…)

- **Q-4c6-21. Facades the eggs need from 4c-1** (names): `func_800F6DE0`
  (a valid point), `func_800F8088` (a player test), beside U4's
  Q-4c6-20 list. The rest is declared (`is_locked`, `slot_in_use`,
  `is_noticeable`, `shoot`, `send_interrupt_at`, `rumble`).
  **Answered (2026-11-18, P4-09):** 4c-1's names: `func_800F6DE0` is `clockwork_fits_at(&position) -> bool`, `func_800F8088` `input_fully_locked` (P).

## 12. Checks

- [x] The C of every function read in full; 69 entries in §5 once each.
- [x] Contract complete; random draws named (C3, C39).
- [x] Thresholds with specials (§9).
- [x] Pointers into tables: the overlays' records by reference (O14).
- [x] Closed sets: O1/O2 per field (T1, T2, `ClockworkEnd` not closed).
- [x] No `&mut` out-parameter.
- [x] No duplicate type (`EggState` is U4's; `LaunchWay` U3's).
- [x] Functions over ~80 lines: none; F28, F33 cut anyway (§6).
- [x] Declarations compiled (`src/egg_kinds.rs`).
- Not checked: the [D] rows' assembly (C2 grenade, C4, C6, C7, C23,
  C26, C38); whether N-1 is reachable; which actor kind 0x2C4 is.
