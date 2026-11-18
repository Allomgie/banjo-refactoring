# Plan: `actors::player::movement`, the ground tracker, the water state and the climb target (from `core2/1E9F060.c` (37 functions), `core2/1E79FD0.c` (10), `core2/1E71B00.c` (16); decomp `dd255b2`)

Read `movement_pose.md` §0 first (the group's cut, how its functions are
reached, Q-4c4-1).

## 1. Summary

Three blocks that tell the player where it stands. The **ground tracker**
(owned by the collision block, +0x94's first word) casts vertical probes
under the player each frame and keeps the floor (height, normal, flags,
triangle, its vertices and colours) and the water surface (height,
flags, triangle), in one of four modes: searching, airborne, grounded or
wading, swimming. The **water state** (+0x150) decides whether the player
is below the surface and plays the splash on entry. The **climb target**
(+0xE0) is a pole or wall that an actor offers, with a cooldown after a
release.

Shape: the tracker is a value type with getters and setters (level 1)
and one world function, its update, which the mover of 4b-2 also calls
through `MovementWorld` (§11, Q-4c4-2). The water state's update and the
splash are world functions; the climb target is a block with one world
function (its update sends an interrupt) and one prop search.

## 2. Contract (ids C…)

Stop points: none (no division, no float conversion). Wraps: C3 only.
No random draw except C10's (through bt_core). The tracker's probes are
4b-2's functions; each is one stub (`CollisionWorld`, Q-4c4-3), with its
result record returned.

| Id | Original, callers | Reads / writes | Calls | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| C1 | `func_800C5A10` (4, all in the TU) | `mode`, `search_timer`, `keep_water` | – | mode 1 sets the timer to 5, mode 4 sets `keep_water`, then the mode is stored | modes 1 to 4 (all callers pass literals or C2's result) |
| C2 | `func_800C5E14` (by C5) | the found flags, the heights | – | no water: airborne; water but no floor: swimming; water below the floor: airborne; the depth (water minus position) below -20: airborne, above 100: swimming, else grounded | depth exactly -20 and 100, one ulp either side; water exactly at the floor |
| C3 | `func_800C65E0` (4b-2's `refresh_tracker`, through Q-4c4-2) | the whole tracker | C1; 4b-2 `probe` (the long probe, water surfaces), then C6, C7 or C8 by mode | the found flags move to the previous ones and are cleared; in mode 1 or with the timer not 0: the timer is decremented, **wrapping from 0 to 255** (`wrapping_sub`; mode 1 with the timer 0 reaches it), a long probe down for water, the mode 3 or 2 by its result; then the mode's step; last the previous position := position | mode 1 with timer 0 (the wrap); timer 1; each mode |
| C4 | `func_800C5EB8`, `func_800C5F40`, `func_800C5F8C`, `func_800C5FCC`, `func_800C6038` (the steps) | the floor's or the water's fields | with a triangle: 4b-1 `last_hit_vertices`, `last_hit_colours`, 4b-2 `copy_triangle` (pure, direct) | floor: found := 1, then flags, reserved, height, owner, normal (the stores' order is not observable: no call between them can stop); no floor: the height `NO_FLOOR_HEIGHT`, the normal `NO_FLOOR_NORMAL` (ROM content, T3); water: a fixed height replaces the probe's, the triangle and flags only with a hit, found := 1, height | with and without a triangle; fixed water on and off |
| C5 | `func_800C6060` (C3, mode 2) | as C4 | `ProgressWorld::progress_flag(GameFlag::START_UNDERWATER)`, 4b-2 `probe_in_steps` up to four times, C4, C1 | with the flag (`GameFlag::START_UNDERWATER` (P), 0x6B5; P1-08): a water probe from the fall since the last frame (at most 150) plus 10 down to 5 below; then the floor probe; no floor: no floor (and no water unless found, then grounded if below the surface); a water surface hit: the water stored, grounded if the floor is below the water and the player too, a second floor probe that skips water; a hit facing down that is not two-sided: a probe from just below it; else the floor, then grounded if water was found, else no water | the flag on and off; each branch; the fall exactly 150 |
| C6 | `func_800C6320` (C3, mode 3) | as C4 | `probe_in_steps` twice, C4, C2, C1 | the floor probe (water skipped) stores only a hit facing up; the water probe 50 above and below the last surface; the mode from C2 unless it stays 3 | hit normal y exactly 0 |
| C7 | `func_800C6420` (C3, mode 4) | as C4, `keep_water` | `bt_core::time` frame parity (`func_8001210C(1)`, Q-4c4-5), `probe_in_steps`, C4, C2, C1 | more than 120 above the floor: the floor and the water are probed on alternate frames, the other keeps its previous found flag; the water probe 140 above and below; a miss right after a hit keeps the water once (`keep_water`) | height above floor exactly 120; both parities |
| C8 | getters `func_800C6704`, `670C`, `673C`, `6744`, `674C`, `6754`, `675C`, `6784`, `67C8`, `67D0`, `67D8`, `67E0`, `67E8`, `67F0`, `67F8`, `6840` (callers: the collision block, 4b-2's mover) | read | – | `670C`: the water's found flag, but 0 when the height is `NO_WATER_HEIGHT` (the one test of the sentinel, O4 below); `6784`: with `wading_floor` not 0 the floor is raised to 15 below the water surface | height equal to the raised limit |
| C9 | setters `func_800C68A0`, `68AC`, `68CC`, `68D4`, `68DC`, `68E8` | write | – | `68AC` copies from the caller's second argument, which its definition omits [D]; `68D4` stores the low byte as it comes [O1]; `68E8`: switching the fixed water off while it was on restarts the search (timer 1); the height only when on; then the flag | on to off, off to on |
| C10 | `func_800C5A38` (by `collision`'s init), `func_800C5B84` (restart, by `collision`) | the whole tracker | C1 | every field as listed in T1's doc, the mode 0, then C1 with 1 | – |
| C11 | `func_800A10A0` (the lifecycle) | the water state; the tracker's water height (`collision`), `below_water` (`collision`), the position's y, the vertical velocity, `stable` (`collision`) | C12, `LifecycleWorld::movement_class`, `Player::is_stable` | `below` with a hysteresis of ±2 around the surface minus `surface_offset`; entering below at a vertical speed under -40: the splash; `dived` := 1 when `below`, else 0 when stable or the class is 5 or 10; `contact` := the collision's stable byte, as it is | y exactly at surface ±2; speed exactly -40; classes 5, 10 |
| C12 | `func_800A0E64` (C11; 4d's two swim states) | the position, the water height | `water_found` (`collision`); `PlayerEffectsWorld::play_sound_plain` with a pitch from bt_core's `func_800DC178` on ROM data (T3); `EffectsWorld::spawn_splash`, `spawn_ripple`, `spawn_flat_splash`, `spawn_air_bubbles` (L5's names) and the emitters' `set_velocity_box`, `spawn` (`bt_render::particles`) with their velocity ranges and counts (Q-4c4-4, P4-14) | nothing without water; the effects in the original's order | – |
| C13 | `func_800A0FF0` (the lifecycle, 4c-2's spawn), `func_800A1040`, `func_800A106C` (4d), getters `func_800A0E58`, `0FCC`, `0FD8`, `0FE4` | the water state | – | reset: contact 1, below 0, dived 0, the two depths, the saved slot empty (-1); `push(a, b)` saves the two depths and stores the new ones, `pop` restores them and empties the slot (whether it was full or not) | – |
| C14 | `func_80098538` (the lifecycle), `func_80098658` (C15), `func_80098840` (3, 4d) | the climb target | – | reset clears bottom, top, `offered`, the cooldown, `surface`; offer: only when the cooldown is not above 0 or the bottom differs from the released one: bottom, top, radius, `top_exit` and `surface` (low bytes as they come), `offered` := 1; release: `offered` 0, the released bottom := bottom, the cooldown 0.6 | cooldown exactly 0; a bottom equal in two of three components |
| C15 | `func_80098730`, `func_80098778` (one caller each, 4c-1's API) | as C14 | C14's offer | the kind (1 or 2) is stored whether the offer was taken or not; kind 2 also stores the facing | – |
| C16 | `func_800987CC` (the lifecycle) | the cooldown, `offered` | `ProgressWorld`'s ability test (`func_800C6E38(5)`, 4c T28), `StateMachineWorld::send_interrupt(player, 0xC)` | cooldown := max(cooldown − delta, 0); when offered and the ability is learned: the interrupt; then `offered` := 0 | cooldown below delta |
| C17 | `func_800985C4` (4d's climb) | the position | the prop search (`_gccubesearch_entrypoint_6`, L7's `nearest_prop_with_ids_nearby`, with the ROM list T3), the prop's adjustment (`_gspropctrl_entrypoint_11`, by the name 4a gives; P4-14) | the point is the player's position; `None` without a prop; else the point after the prop's adjustment | – |
| C18 | getters `func_80098590`, `5B8`, `610`, `61C`, `628`, `634`, `640`, `64C` | read | – | results returned (O6); the bytes as they are | – |

Exceptions to O6: none (`func_800C67F8`, `6840`, `675C`, `80098590`
return their arrays and vectors; `func_800C67E8` and `67F0` return the
address of a triangle record: they become a returned copy, C8, N5). O7:
the tracker's store helpers (C4) keep the original's order of calls
(the last hit's vertices and colours before the copy of the triangle).

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `GroundState` (0xA0, heap) behind the collision block's first word | game state | `GroundTracker` (T1), a field of `PlayerCollision` (`collision.md`) |
| its allocation, free and defragmentation (`func_800C5A38`'s `heap_alloc`, `func_800C5BA4`, `func_800C5BC4`) | mechanism | nothing: the tracker is owned (PORTING_GUIDE §6.6) |
| block +0x150 (0x14) | game state | `WaterState` (T2) |
| block +0xE0 (0x34) | game state | `ClimbTarget` (T4) |
| `D_8011A890` (1E9F060's .data), `D_80117EB0` (1E71B00's .data), `D_80125490` (the splash's pitch range) | initialised data | ROM content in `MovementData` (T3), with the physics' defaults (`movement_physics.md`) |
| the hit records, positions of the steps | scratch | locals |

## 4. Types (ids T…)

```rust
/// T1. The ground tracker (`GroundState`, 0xA0 bytes). Owned by `PlayerCollision`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroundTracker {
    pub floor_owner: Option<AssetRef>,       // +0x00, the floor hit's owner (4b-2 `GroundHit::owner`) [O4]
    pub floor_triangle: CollisionTriangle,   // +0x04 (4b-1's record, copied by 4b-2 `copy_triangle`)
    pub water_triangle: CollisionTriangle,   // +0x10
    pub floor_vertices: [Vec3; 3],           // +0x1C
    pub floor_colours: [[u8; 4]; 3],         // +0x40
    pub position: Vec3,                      // +0x4C, where the probes start
    pub previous_position: Vec3,             // +0x58
    pub floor_normal: Vec3,                  // +0x64
    pub floor_height: f32,                   // +0x70 (`NO_FLOOR_HEIGHT` without a floor; used as a number)
    pub water_height: f32,                   // +0x74 (`NO_WATER_HEIGHT`; one equality test, C8) [O4: kept as a number, see §10]
    pub probe_top: f32,                      // +0x78, how far above the position a floor probe starts (4c's `float_78`, L1)
    pub floor_flags: SurfaceFlags,           // +0x7C
    pub water_flags: SurfaceFlags,           // +0x80
    pub floor_skip: SurfaceFlags,            // +0x84
    pub water_skip: SurfaceFlags,            // +0x88
    pub floor_reserved: u16,                 // +0x8C, the floor hit's +0x14 (4b-2 `GroundHit::reserved`)
    pub floor_found: bool,                   // +0x8E [O1: writers store 0, 1 or copy the previous flag]
    pub water_found: bool,                   // +0x8F [O1]
    pub previous_floor_found: bool,          // +0x90 [O1]
    pub previous_water_found: bool,          // +0x91 [O1]
    pub keep_water: bool,                    // +0x92 [O1: literals only]
    pub search_timer: u8,                    // +0x93, wraps (C3)
    pub mode: GroundTrackerMode,             // +0x94 [O2: closed, below]
    pub wading_floor: u8,                    // +0x95 [O1: the setter stores the byte as it comes]
    pub fixed_water_height: f32,             // +0x98
    pub fixed_water: bool,                   // +0x9C [O1: the one setter's one caller passes 1 or 0, `collision.md` C3]
}                                            // +0x96, +0x97, +0x9D..+0x9F: padding nothing writes [O10]

/// T1. The tracker's mode (+0x94) [O2: every writer stores a literal 1 to 4
/// or C2's result; 0 only between the allocation and the set-up's C1].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum GroundTrackerMode { Unset = 0, Searching = 1, Airborne = 2, Grounded = 3, Swimming = 4 }

/// T1. The tracker's handle for 4b-2's mover (`MoverState::ground_tracker`,
/// the original's pointer): the player whose collision block owns it
/// [O14; Q-4c4-2, answers Q-4b2-10's request that 4c own the type].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GroundTrackerRef(pub PlayerSlot);

/// T2. The water state (+0x150, 0x14 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WaterState {
    pub below: u8,                 // +0x00, below the surface (4c's `in_water`, as it is) [O1: C11 stores a comparison]
    pub dived: u8,                 // +0x01, under since it last stood firm (4c's `water_byte_1`, named, L1)
    pub contact: u8,               // +0x02, the collision's stable byte copied (4c's `grounded`)
    pub surface_offset: f32,       // +0x04, how far below the surface counts as under
    pub float_depth: f32,          // +0x08, how far below the surface the collision holds the player in mode 3
    pub saved_surface_offset: f32, // +0x0C, -1 when nothing is saved
    pub saved_float_depth: f32,    // +0x10
}                                  // +0x03: padding [O10]

/// T3. ROM content of the movement (R-1.10): read at boot, held by the
/// world, reached through `MovementWorld::movement_data` (a state accessor).
pub struct MovementData {
    pub no_floor_normal: Vec3,          // `D_8011A890`
    pub climb_props: ClimbPropList,     // `D_80117EB0`, the prop kinds a climb can step onto (the search's argument)
    pub splash_pitch: SplashPitchRange, // `D_80125490` (the argument of bt_core `func_800DC178`; its type follows bt_core's port)
    pub default_gravity: f32,           // `D_80117EF0` (movement_physics.md)
    pub default_terminal_velocity: f32, // `D_80117EF4`
}

/// T4. The climb target (+0xE0, 0x34 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClimbTarget {
    pub bottom: Vec3,              // +0x00
    pub top: Vec3,                 // +0x0C
    pub radius: f32,               // +0x18
    pub released_bottom: Vec3,     // +0x1C
    pub cooldown: f32,             // +0x28
    pub offered: bool,             // +0x2C [O1: literals]
    pub top_exit: u8,              // +0x2D [O1: the low byte as it comes; the climb state tests 2]
    pub kind: ClimbKind,           // +0x2E [O2 newtype: the reset does not write it]
    pub surface: u8,               // +0x2F, the climb sounds' row (4d's table) [O1, raw]
    pub facing: f32,               // +0x30, kind 2 only
}                                  // +0x31..+0x33: padding [O10]
pub struct ClimbKind(pub u8);      // POLE 1, WALL 2 (P)
```

`NO_FLOOR_HEIGHT`, `NO_WATER_HEIGHT` (code literals), the probe flags
`WATER_SURFACES` (bits 5 and 17), `TWO_SIDED` (bit 16) and the material
mask (4b-2's `SurfaceFlags::material`) are constants of
`ground_tracker.rs`; the game flag 0x6B5 is 4b-4's `GameFlag::START_UNDERWATER` (P)
(`FLAG2_6B5_UNK`, Q-4c4-6). Catalogue: `GroundTracker` (origin
`GroundState`; aliases `StateC6060`, `S_C5FCC`), `WaterState`,
`ClimbTarget`, `MovementData`. Searched: 4b-2's `GroundHit`,
`CollisionTriangle`, `SurfaceFlags`, `AssetRef` (used as they are);
nothing of the tracker exists elsewhere.

## 5. Functions (ids F…)

All fixed unless marked P. Block methods take `&self` unless shown.

| Id | Original(s) | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `func_800C5A38` | `GroundTracker::new() -> GroundTracker` | ported (the allocation dropped) | C10 |
| F2 | `func_800C5BA4`, `func_800C5BC4` | – | dropped (free, defragmentation; §3) | – |
| F3 | `func_800C5A10`, `func_800C5B84` | `set_mode(&mut self, mode: GroundTrackerMode)`, `restart(&mut self)` | ported | C1, C10 |
| F4 | `func_800C5E14` | `next_mode(&self) -> GroundTrackerMode` | ported | C2 |
| F5 | `func_800C5EB8`, `func_800C5F40`, `func_800C5F8C` | `store_floor<W: GroundWorld>(world: &mut W, tracker: &mut GroundTracker, hit: &GroundHit, triangle: Option<TriangleHit>)` (`5F40` and `5EB8` with a hit), `GroundTracker::store_no_floor(&mut self, normal: &Vec3)` (`5F8C`, `5EB8` without) | merged: `5EB8` is the shared body of the two, kept as the private `store_floor_fields` | C4 |
| F6 | `func_800C5FCC`, `func_800C6038` | `store_water<W: GroundWorld>(world, tracker, height: f32, triangle: Option<TriangleHit>)`, `GroundTracker::store_no_water(&mut self)` | ported | C4 |
| F7 | `func_800C6060`, `func_800C6320`, `func_800C6420` | `step_airborne`, `step_grounded`, `step_swimming<W: GroundWorld>(world: &mut W, tracker: &mut GroundTracker)` | ported (private) | C5 to C7 |
| F8 | `func_800C65E0` | `update_ground_tracker<W: GroundWorld>(world: &mut W, tracker: &mut GroundTracker)` | ported; reached by 4b-2 through `MovementWorld::update_ground_tracker(GroundTrackerRef)` (Q-4c4-2) | C3 |
| F9 | `func_800C6704`, `func_800C670C`, `func_800C6754`, `func_800C67D0` | `floor_found() -> bool`, `water_found() -> bool`, `wading_floor() -> u8`, `fixed_water() -> bool` | ported (`6704`, `6754`, `67D0` have no caller; kept, §6.8) | C8 |
| F10 | `func_800C673C`, `func_800C6744`, `func_800C674C`, `func_800C675C`, `func_800C6784` | `probe_top() -> f32` (4c's `float_78`), `floor_flags() -> SurfaceFlags`, `floor_reserved() -> u16`, `floor_normal() -> Vec3`, `floor_height() -> f32` (4c §5.4.1) | ported | C8 |
| F11 | `func_800C67C8`, `func_800C67D8`, `func_800C67E0`, `func_800C67E8`, `func_800C67F0` | `floor_owner() -> Option<AssetRef>`, `water_height() -> f32`, `water_flags() -> SurfaceFlags`, `water_triangle() -> CollisionTriangle`, `floor_triangle() -> CollisionTriangle` | ported; the last two return a copy of the record whose address the original returns (N5; no caller writes through it: `collision.md` C10) | C8 |
| F12 | `func_800C67F8`, `func_800C6840` | `floor_colours() -> [[u8; 4]; 3]`, `floor_vertices() -> [Vec3; 3]` | ported, O6 | C8 |
| F13 | `func_800C68A0`, `func_800C68AC`, `func_800C68CC`, `func_800C68D4`, `func_800C68DC`, `func_800C68E8` | `set_probe_top(&mut self, height: f32)`, `set_position(&mut self, position: &Vec3)` (4c §5.4.1), `set_floor_skip(&mut self, skip: SurfaceFlags)` (the new list's §A, found by `shared_4c_v2`), `set_wading_floor(&mut self, value: u8)`, `search_again(&mut self)`, `set_fixed_water(&mut self, enabled: bool, height: f32)` | ported | C9 |
| F14 | `func_800A0E50` | – | dropped (size) | – |
| F15 | `func_800A0FF0`, `func_800A1040`, `func_800A106C` | `WaterState::reset(&mut self)`, `pop_depths(&mut self)`, `push_depths(&mut self, surface_offset: f32, float_depth: f32)` | ported | C13 |
| F16 | `func_800A0E58`, `func_800A0FCC`, `func_800A0FD8`, `func_800A0FE4` | `float_depth() -> f32`, `contact() -> u8` (4c's `grounded`, renamed N6), `below() -> u8`, `dived() -> u8` | ported; `0FD8` and `0FE4` are the bodies of 4c's `Player::in_water` and `water_byte_1` (group 2's facades, R-facade) | C13 |
| F17 | `func_800A10A0` | `update_water<W: WaterBounds>(world: &mut W, player: PlayerSlot)` | ported (a lifecycle step) | C11 |
| F18 | `func_800A0E64` | `splash<W: WaterBounds>(world: &mut W, player: PlayerSlot)` | ported; 4d's swim states call it through `MovementWorld::splash` (R-up) | C12 |
| F19 | `func_80098530` | – | dropped (size) | – |
| F20 | `func_80098538`, `func_80098658`, `func_80098730`, `func_80098778`, `func_80098840` | `ClimbTarget::reset(&mut self)`, `offer_inner(&mut self, bottom: &Vec3, top: &Vec3, radius: f32, top_exit: i32, surface: i32)` (private), `offer`, `offer_with` (4c §5.4.1; the last parameter of `offer_with` is the facing, N7), `release(&mut self)` | ported | C14, C15 |
| F21 | `func_800987CC` | `update_climb_target<W: PlayersState + ProgressWorld + StateMachineWorld>(world: &mut W, player: PlayerSlot, delta: f32)` | ported (a lifecycle step) | C16 |
| F22 | `func_800985C4` | `climb_exit_point<W: PlayersState + PropSearchWorld>(world: &mut W, player: PlayerSlot) -> Option<Vec3>` | ported, O6 (the original fills the caller's vector); 4d calls it through `MovementWorld` (R-up) | C17 |
| F23 | `func_80098590`, `func_800985B8`, `func_80098610`, `func_8009861C`, `func_80098628`, `func_80098634`, `func_80098640`, `func_8009864C` | `bottom() -> Vec3` (4c), `bottom_y() -> f32`, `facing() -> f32`, `kind() -> ClimbKind`, `radius() -> f32`, `surface() -> u8`, `top_exit() -> u8`, `top_y() -> f32` | ported | C18 |

63 originals: 56 ported (four of them merged into two items), 4 dropped
(F2's two, F14, F19), and `func_800C5EB8` kept as a private helper of
F5.

Bounds (blanket-implemented in `ground_tracker.rs`): `GroundWorld` =
`MovementWorld + CollisionWorld + GeometryWorld + ProgressWorld +
FrameClock`; `WaterBounds` = `PlayersState + LifecycleWorld +
PlayerEffectsWorld + EffectsWorld (4b) + MovementWorld + FrameClock`.

Steps: init `ClimbTarget::reset`, `WaterState::reset`; update
`update_climb_target`, `update_water`. (The tracker's set-up and restart
are the collision block's, `collision.md`.)

R-up (to §0.3): `MovementWorld::splash(player)`,
`climb_exit_point(player) -> Option<Vec3>`, `movement_data(&self) ->
&MovementData`; the six `GroundTrackerCalls` of 4b-2 as
`MovementWorld` methods taking `GroundTrackerRef` (Q-4c4-2). Demands on
4b-2 (P4-05): `CollisionWorld::probe` and `probe_in_steps` returning
`(Option<TriangleHit>, GroundHit)` and `copy_hit_triangle(TriangleHit)
-> CollisionTriangle` (Q-4c4-3); the four water effects by L5's names
effects (Q-4c4-4); on the props' owner, the search and the adjustment of
F22 (Q-4c4-4).

## 6. The cut

`movement/ground_tracker.rs` (F1 to F13), `movement/water.rs` (F14 to
F18), `movement/climb_target.rs` (F19 to F23). The longest function is
C5 (`func_800C6060`, 55 lines): no helper beyond F4 to F6; its four
branches are the arms of one `if` chain on the probe's result, in the
original's order.

## 7. Idioms

- C3: the timer's decrement is `wrapping_sub(1)`; the original
  decrements in mode 1 even when the timer is 0.
- C7: "alternate frames" is the frame counter's parity from bt_core's
  time (`func_8001210C(1)`), read once at the start; both halves test it.
- C5: the water probe's height `max(previous y − y, 150) + 10` is
  bt_core's `max_f32` with the operands in the original's order.

## 8. Names (ids N…)

| Id | Original | Name |
|---|---|---|
| N1 | `ray_top` (4c's `float_78`) | `probe_top` |
| N2 | `floor_filter`, `water_filter` | `floor_skip`, `water_skip` (4b-2's `skip`) |
| N3 | `unk_92`, `unk_95`, `unk_0`, `unk_8C`, `unk_1C`, `unk_40`, `unk_4`, `unk_10` | `keep_water`, `wading_floor`, `floor_owner`, `floor_reserved`, `floor_vertices`, `floor_colours`, `floor_triangle`, `water_triangle` |
| N4 | `PlayerCollision::tracker_value_c8`, `tracker_value_e8` (4c Q-4c-7) | `floor_owner() -> Option<AssetRef>`, `water_triangle() -> CollisionTriangle` (Q-4c4-7) |
| N5 | `func_800C67E8`, `67F0` | `water_triangle`, `floor_triangle` |
| N6 | `WaterState::grounded` (4c) | `contact` |
| N7 | `ClimbTarget::offer`'s `first`, `second`, `value` (4c) | `top_exit`, `surface`, `facing` |
| N8 | the climb kinds 1, 2 | `ClimbKind::POLE`, `WALL` (P: kind 2 carries its own facing) |

## 9. For the specification and the adapter

- The adapter maps `GroundTracker` into the 0xA0 bytes the collision
  block's first word points to (a heap block of the case), the mode as a
  byte, the flags as bytes; `GroundTrackerRef` to that address.
- Raw values: `search_timer` 0 to 255; `wading_floor` 0, 1 and 2;
  `mode` 1 to 4 (0 only at the set-up).
- Stubs: the probes (`probe`, `probe_in_steps`) return a hit record and
  a triangle the specification fixes per case (with and without a hit,
  with normal y below, at and above 0, flags with and without the water
  bits and bit 16); `last_hit_vertices`, `last_hit_colours` after each
  stored triangle; `progress_flag`; the frame parity.
- Specials: the rows' last column; C2's -20 and 100; C7's 120; C11's ±2
  and -40; C14's equal bottoms.
- The ROM content `MovementData` is part of the world state the adapter
  maps (three .data symbols of the three TUs).

## 10. Considered and rejected

- `Option<f32>` for the floor and water heights (the mapping's note):
  both are used as numbers in comparisons and differences while they
  hold the sentinel (C5, C6, C7), so the sentinel stays a value; only
  `water_found()` tests it (O4: one test, but the value flows on).
- A `Box<GroundTracker>`: the original's heap block exists only because
  the block layout does; the tracker lives inline (D-20).
- Merging `push_depths` and `pop_depths` into a `Option` slot: the pop
  restores even an empty slot (it copies -1's companion), so the slot is
  two plain floats with the sentinel kept.
- `WaterState`'s bytes as `bool`: `below` and `dived` are handed out as
  bytes by group 2's facades (4c fixes `u8`), `contact` copies a byte of
  the collision block as it is.

## 11. Open questions (ids Q…)

- **Q-4c4-2 (against the 4c interface plan §5.2.1, and answering
  Q-4b2-10).** 4c declares `MovementWorld::update_ground_tracker(&mut
  self, tracker: &mut GroundTracker)`; 4b-2's mover holds the tracker by
  reference in its state and calls six tracker functions (its stand-in
  `GroundTrackerCalls`). A `&mut GroundTracker` beside `&mut self` cannot
  be borrowed when the tracker lives in the world. Options: (a) the six
  calls become `MovementWorld` methods taking `GroundTrackerRef` (the
  owning player's slot), 4c's method changes its parameter so; (b) 4b-2
  calls the block methods on a tracker it borrows out of the world.
  Recommended: (a); planned so (T1, F8, F10, F13).
  **Answered (2026-11-18, P1-12):** (a): the six tracker calls are `MovementWorld` methods taking `GroundTrackerRef`; the mover reaches its state by the same handle.
- **Q-4c4-3 (demand on 4b-2).** The tracker needs the probes
  (`func_800C5BE4`, `func_800C5CC0`), which 4b-2 plans as functions with
  its own bound (`collision_resolve.md` F16, F17), and the copy of a hit
  triangle's record (F15 takes the record, 4c holds a `TriangleHit`).
  Proposed: `CollisionWorld::probe(&mut self, position: &Vec3, from_y:
  f32, to_y: f32, skip: SurfaceFlags) -> (Option<TriangleHit>,
  GroundHit)`, the same for `probe_in_steps`, and
  `copy_hit_triangle(&mut self, hit: TriangleHit) -> CollisionTriangle`.
  Planned so.
  **Answered (2026-11-18, P4-05):** a demand on 4b-2, applied there (part A): the probes and the hit copy reachable from 4c-4 as proposed.
- **Q-4c4-4 (demands on the owners of the effects and the props).** The
  splash (C12) calls `_fxsplash_entrypoint_2`, `_fxripple_entrypoint_0`,
  `_fxsplash25d_entrypoint_0`, `_fxairbub_entrypoint_1`,
  `func_800BA930`, `func_800BA22C`; F22 calls
  `_gccubesearch_entrypoint_6` and `_gspropctrl_entrypoint_11`. No plan
  read names them. Proposed: an `EffectsWorld` (or the owner's trait)
  with `water_splash(point, size) -> Emitter`, `water_ripple(kind,
  point)`, `water_splash_flat(point)`, `air_bubbles(point, size,
  surface, scale) -> Emitter`, `set_velocity_range(emitter, low, high)`,
  `set_emit_count(emitter, n)`; `PropSearchWorld::find_prop(list,
  point) -> Option<PropRef>`, `prop_exit_point(prop, point) -> Vec3`.
  Planned against these names.
  **Answered (2026-11-18, P4-14):** the callees take the names L5 and L7 gave: `EffectsWorld::spawn_splash`, `spawn_ripple`, `spawn_flat_splash`, `spawn_air_bubbles`, the emitters' `set_velocity_box` and `spawn`, and L7's `nearest_prop_with_ids_nearby` (C12, C17); `_gspropctrl_entrypoint_11` keeps 4a's name.
- **Q-4c4-5.** `func_8001210C(1)` (bt_core `time`): the frame parity;
  its Rust name is not in the snapshot's aliases. Planned as a
  `FrameTime` reader; the porter takes bt_core's name.
  **Answered (2026-11-18, P4-03):** the lower-crate follow-up lists it; the porter takes `bt_core`'s name for the frame parity.
- **Q-4c4-6.** The game flag 0x6B5 (`FLAG2_6B5_UNK`) gates the airborne
  water probe; the lifecycle and the camera read it too. Named by this
  use (`AIRBORNE_WATER_PROBE`) until its meaning is known.
  **Answered (2026-11-18, P1-08):** 4b-4 names the flag once: `GameFlag::START_UNDERWATER` (P); this plan reads it by that name (C5, §4).
- **Q-4c4-7 (against 4c §5.4.1, Q-4c-7's placeholders).**
  `PlayerCollision::tracker_value_e8` is declared `-> f32` but
  `func_800C67E8` returns the address of the water triangle's record;
  `tracker_value_c8` is the floor hit's owner. Planned as N4.
  **Answered (2026-11-18, P2-66):** the typed form N4 (and P2-81: 4c-1's facade `water_triangle_of(slot) -> CollisionTriangle`).

## 12. Checks

The list of the planner brief's §10:

- [x] The C of every function was read in full (`1E9F060.c`, `1E79FD0.c`, `1E71B00.c`); every function
      of the mapping for this unit appears once in §5 (checked against
      `scripts/g4fns.py tu`).
- [x] The contract table is complete; stop points and wraps are stated
      for the unit (none where none).
- [x] Thresholds have their bands and specials in the last column.
- [x] Pointers into tables cite O14 or O8 (`GroundTrackerRef` (Q-4c4-2)).
- [x] Closed sets, flags and sentinels cite O1, O2, O4 or O5.
- [x] `&mut` outputs cite O6 (the exceptions listed under §2).
- [x] No duplicate type: grepped the interface declarations
      (`workers/p4c/scratch/src`), the committed `bt-core` and
      `bt-game-core` crates and the written plans of 4a, 4b and 4c.
- [x] One representation per concept.
- [x] Functions over about 80 lines have helpers (`func_800C65E0` by tracker mode); no signature
      over about seven parameters.
- [x] Repeated blocks: the floor and water stores share `store_floor_fields`.
- [x] No positional names left; the P names are listed in §11.
- [x] Initialised data named as ROM content; no values.
- [x] No body, formula or quoted C.
- [x] Every decision has an id; rejected forms in §10.
- [x] Open questions carry the proposal followed ("Planned so").
- [x] The declarations compile (`workers/p4c/g4/src/ground.rs`, `cargo
      check`, 2026-11-17).

Not checked: the effect and prop owners' signatures (Q-4c4-4) beyond the proposals.
