# Plan: `actors::framework::kit::{route, util, bounce, multi}` (from `su/baddie/routeDll.c`, `Dll.c`, `bounce.c`, `multi.c`; decomp `dd255b2`)

Read `damage_targets.md` §0 first (files, flag views, up-calls,
questions against the interface plan).

## 1. Summary

`route`: steering inside a territory. A territory group is a set of
upright cylinders (volumes) and a second set of cylinders an actor must
stay out of (blockers), both `world::spatial`'s. The module keeps, per
group in use, which volumes overlap (the neighbour graph, counted by its
users), tries a heading and up to eight alternatives 30 degrees apart
against three tests (blockers, staying inside the chain of overlapping
volumes, a wall probe), finds another marker in the way, and keeps the
actor's volume up to date as it moves. `util`: thirteen unrelated helpers
(territory assignment, the activity radius, the drill test, a ground
rectangle of two node props). `bounce`: a hop to a target and a bouncing
body. `multi`: one request for every player of the party.

Shape: `RouteGraphs` in `InteractionKitState`; the steering step is the
entry point `steer` over the original's nine statics, which stay
functions (each is compared on its own); `SteerResult` and `Hop` are kit
structs the kind embeds (§4.6 of the interface plan).

## 2. Contract (ids C…)

`rN` is `subaddierouteDll_entrypoint_N`, `r:XXXX` the static
`func_8080XXXX_subaddierouteDll`; `uN`, `bN`, `mN` the entry points of
`Dll.c`, `bounce.c`, `multi.c`. "Group" and "volume" are the actor's
territory views (§0.1), -1 for none. Unless a row says otherwise: no stop
point, no wrap, no random draw. The territory getters are
`SpatialWorld`'s six (Q-g3-28: how the oracle runs them).

**route: the graphs**

| Id | Original, callers | Reads / writes | Calls | Raw values, stops | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `r:0000`; `r1` | writes the directory (`D_80135A90`: a handle and the group count) and clears `D_80135A94` | `territory_group_count` | with no groups the directory stays absent | the adapter derives handle and count from `RouteGraphs::groups`; `D_80135A94` is left out of the state (no reader) |
| C2 | `r0`; `gs/worldDll` (map unload) | frees every graph and the directory | – | – | – |
| C3 | `r:011C`, `r:024C`; `r1` | – | `territory_volume_count`, `territory_volume` for every pair | two volumes are neighbours when the squared ground distance of their centres is **below** the square of the sum of their radii (integer sum, then float) | touching cylinders are not neighbours; `r:011C`'s results (the block's size and offsets) are the heap block's layout: dropped (D-20) |
| C4 | `r1`; kinds, the constructor | territory group; the respawn record's group (its word +0xC, bits 31..20) when the actor has none | C1 on first use, group 2's `RespawnRecords::of_actor`, `territory_volume_count`, then either the user count plus one or C3 for every volume | **Wrap:** the user count is an `s16` (`wrapping_add`). With no group from either source the original indexes slot -1 (the port panics; G) | – |
| C5 | `r2`; kinds | the actor's own group (not the respawn record's: an actor C4 served from its record releases slot -1; G, reported) | – | the count drops (`wrapping_sub`); at 0 the graph is freed | – |

**route: the steering step**

| Id | Original, callers | Reads / writes | Calls | Raw values, stops | Domain, specials; adapter |
|---|---|---|---|---|---|
| C6 | `r3`, `r:0564` | the result's 0xC bytes | – | `r3` zeroes all of it; `r:0564` only the block bits and the obstacle (the obstacle's position stays) | – |
| C7 | `r4`; kinds | the marker's number | the frame counter masked with 3 (direct) | true in one frame of four, by the number's low two bits | – |
| C8 | `r:05B0`, `r5` | writes `target_yaw` (+0x54) | `short_to_float`, `yaw_between_points`, `normalize_degrees`, group 1's `Actor::facing_target(40)` and `turn_yaw` | `r5`: with `OBSTACLE` in the block the actor turns away from the obstacle's position (the opposite heading; no turn while it faces it within 40 degrees), else plain `turn_yaw` | – |
| C9 | `r6`; kinds | – | group 1's `turn_randomly(mask, 0, chance, min, max)` | false at once with any of the three bits of `KEEPS_HEADING`; the two offsets are integers made floats; the second parameter is not read | – |
| C10 | `r7`; about 25 kinds | actor position; writes `target_yaw`; the result | C6 (block and obstacle only), `r:183C` with the anchor, `cubes_around_and_outside`, `r:0D88` with `FIND_OBSTACLE`, `signed_angle_difference`, then `r:160C` for the wanted heading and, alternating, four steps of 30 degrees to each side, the side of the goal first | `SWAP_HEADINGS` swaps the two headings first; true at the first heading that passes; at most nine tries | the goal exactly at the heading (difference 0: the positive side first) |
| C11 | `r:160C` | writes `target_yaw` on success | `r:06D0` unless `IGNORE_BLOCKERS`, `r:0828` unless `IGNORE_VOLUMES`, `r:0A74` unless `IGNORE_WALLS` | **Random:** one integer in -20..20 is drawn for the wall probe's heading, only when the first two passed and walls are not ignored | – |
| C12 | `r:06D0` | adds `BLOCKER` | `territory_blocker_count`, `set_xz_direction`; per blocker from the last to the first: `territory_blocker`, `ray_circle_intersection_xz`, `min_f32` | blocked when the step meets a blocker's circle at two points, both ahead, the nearer within the step | the step ending on the circle |
| C13 | `r:0828`, `r:0F34` | adds `LEAVES_TERRITORY` | `territory_volume`, `is_point_in_circle_xz`, `ray_circle_intersection_xz`, `max_f32`; `r:0F34`: the graph's list of the volume, `territory_volume` and `is_point_in_circle_xz` per unvisited neighbour | the step is walked from volume to overlapping volume until its end lies in one (true) or no unvisited neighbour holds the crossing point (false); the visited list has room for 31 volumes (R-4.11: the port panics) | a step across three volumes; a ring of volumes |
| C14 | `r:0A74` | adds one of the two wall bits | `territory_volume_has_walls` unless `ALWAYS_PROBE_WALLS`; `markers::radius`, `floor_below(from, to, normal, actor's +0x14)`, `yaw_of_xz_vector`, `signed_angle_difference` | passes without a probe when the volume has no walls; the probe runs at 0.6 of the marker's radius above the actor; on a hit the side of the wall decides the bit; a hit with no ground direction adds no bit and still fails | – |
| C15 | `r:0D88`, `r:16F0`, `r:1784` | writes the result's position, obstacle, `OBSTACLE` | `markers::radius` (the actor's), the cubes (the caller's list, or `cubes_around_and_outside`), H2 of `search_links.md` per cube; per marker `r:1784` (→ `r:16F0`; for an actor: `Actors::of_marker`, `markers::radius` of the **asker**; for the player: `main_player_hit_sphere`), `distance_squared` | the first marker whose sphere overlaps the actor's sphere (0.7 of its radius, shifted 0.6 of that ahead) is the obstacle. **Stop:** its centre is stored as three `s16`, each converted before its store (`float_to_short`): a component of 2^31 stops after the earlier ones were stored | `AVOID_ACTORS`, `AVOID_PLAYER` each alone; a blocking and a passable actor; stop case: an obstacle at x = 3e9 |
| C16 | `r:183C` | actor position, scale, +0x62 (group 1's radius, unsigned) | `distance_xz_octagon`, `min_f32`, `max_f32` | the step is at most the distance to the anchor and at least 1.2 times scale times radius | – |

**route: following the territory**

| Id | Original, callers | Reads / writes | Calls | Raw values, stops | Domain; adapter |
|---|---|---|---|---|---|
| C17 | `r8`; kinds | writes the volume (territory 9..4) or the position | `territory_blocker_count`, per blocker `territory_blocker` and the height and circle tests; `territory_volume` of the actor's; the graph's neighbours with `territory_volume` each | inside a blocker: the position is reset to the fallback, true. Inside its volume: false. Inside a neighbour: the volume becomes that neighbour, false. Else reset, true. Heights are strict; the third and fourth parameters are not read | on each height bound |
| C18 | `r9`; kinds | as C17 | as C17 with `is_point_in_cylinder`, and inside a blocker: reset at once with the option, else `slide_out_of_circle(position, fallback, centre, radius)` (false: true is returned without a reset), then a second pass over the other blockers | **the decompilation of this function is a repair of a partial match** (the mapping's note): the porter ports it from the assembly of the pinned build and reports where the C differs | Q-g3-29 |

**util**

| Id | Original, callers | Reads / writes | Calls | Raw values, stops | Domain; adapter |
|---|---|---|---|---|---|
| C19 | `u0`; 13 kinds | the marker's `outside_cubes` bit (stamp bit 0) | only when the bit is clear: `prop_flag` (saved), set the bit, group 1's `sync_marker_rotation`, `replace_prop_flag(saved)` | the marker's prop moves to the cube outside the grid and keeps its flag | – |
| C20 | `u1`, `u2`; `1EA9160`, the constructor, kinds | writes territory group and volume | `territory_group_at(point)`; with a group: `zone_volume_at(point, group, 0)` | the group is stored plus one in seven bits **and read back**: a result of 127 stores 0 and counts as none. The volume is stored plus one in six bits | results -1, 0, 126, 127 |
| C21 | `u3`; kinds | group, volume; writes the volume | `zone_volume_at(position, group, volume)` | false without a group or volume and when the point lies in no volume | – |
| C22 | `u4`, 158 refs | writes activity 31..16 | `actor_info` only when not `everywhere` | the radius becomes the descriptor's `activity_radius`, or 0 | – |
| C23 | `u5`; 10 kinds (their message handlers) | the other marker's kind and `actor_slot` | `attack_on(slot, actor's marker)`, `standing_on(slot)` only after a drill attack | false for a marker whose kind is not 0; the slot is the marker's index field (for a player's marker: the player's slot) | – |
| C24 | `u6`, `u7`, `u:0260`; 10 and 7 kinds | writes position x and z | `u6`: `main_player`, `attack_on`; the frame counter's lowest bit (direct) | `u6`: true unless the main player drills the actor; then the actor is shaken and false. The shake adds the amount to x and z with one sign for both | [D] `u7` passes its two arguments on (assembly) |
| C25 | `u8`, `u9` (no caller in the game) | – | `u9`: `set_progress_flag(flag)`; both: `Actors::of_marker`, `set_collidable(false)` | the result is the marker's actor ([D], assembly) | – |
| C26 | `u10`; 2 kinds | – | `props_with_ids([id], 2)` | the rectangle between the first two props' x and z; with fewer than two props the original reads an unset pointer (the port panics; G) | – |
| C27 | `u11`; kinds | group, volume, position | `add_assign_xz_direction`, `zone_volume_at` | true without a group; the two integers are a heading and a distance | – |
| C28 | `u12`; 2 kinds | – | two draws `Rng::next_int_in` (x range, then z range) | **Random:** two draws. **Wrap:** each result is stored as `s16` | – |

**bounce, multi**

| Id | Original, callers | Reads / writes | Calls | Raw values, stops | Domain; adapter |
|---|---|---|---|---|---|
| C29 | `b0`; `ch/jigsaw/bitcont` | the hop; the position | `subtract`, `scale_assign` | the flight time is counted in fixed steps of a sixtieth until the height falls below the target's while moving down. **No end** for a gravity of 0 or more with the target below (the budget runs out; the port loops likewise: the specification keeps gravity negative). **Stop:** a flight time of 0 (launch speed not above 0 and the target not below) makes the factor infinite, and a zero component of the distance then stops in the scaling of `velocity`, after the subtraction stored all three | gravity in [-3000, -100]; launch speed in [1, 2000]; stop case: launch speed 0, target at the position |
| C30 | `b2` | `hop.velocity.y`, `hop.target.y`, `hop.gravity`; position y | the frame's delta (direct) | true when at rest or when the floor was reached in this frame (the speed is halved and turned) | landing exactly on the floor |
| C31 | `b1` | the body's position, velocity, floor, gravity | delta, `scale_into`, `add_assign` | as C30 for all three axes; on landing the ground speed is cleared | – |
| C32 | `m0`, `m1`, `m2`; minigame kinds | – | per slot 0..7: `is_present`, `set_control_lock` (or `_with`), `force_state` for a state other than 0 | – | – |
| C33 | `m3` | – | per slot: `is_present`; for a present player `first_prop_with_id(id, None)`, `place`, `set_rotation`, `snap_player_camera` | the id advances for every slot, present or not; a missing prop reads through NULL (the port panics) | – |
| C34 | `m4` | – | per present slot: `camera_of`, `fix_camera` | – | – |
| C35 | `m5` | the marker's kind and `actor_slot` | `eggs_have_owners`; then `egg_owner(marker)`, or the slot of a kind-0 marker, or `main_player` | – | – |
| C36 | `m6` | – | per present slot: `player_position_of`, `distance_squared_xz`; for a player **outside** the radius: `yaw_between_points`, `sqrtf`, `set_xz_direction`, `add_assign`, `move_to` | players outside are put on the circle at their height; players inside are left alone | on the bound |

Exceptions:

- **O6 / O7, C15 (D9-like).** The obstacle's position is written in
  place with `bt_core`'s `float_to_short` into
  `result.obstacle_position`, component by component; not built as a
  value and assigned. Stopping input: C15's row [O9].
- **O6, C10 to C15.** `result: &mut SteerResult` is the kind's own state
  between steps (its obstacle position survives a step that finds none),
  not an output.
- **O6, C29.** `Hop::plan` writes `velocity` in place through `subtract`
  and `scale_assign` (the stop lies between the two). Stopping input:
  C29's row [O9].

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_80135A90` (handle, group count), the directory block (a handle and a user count per group), the graph blocks | game state behind heap handles (D-20) | `InteractionKitState::routes: RouteGraphs` |
| `D_80135A94` | written (cleared) by `func_801015BC`, read by nothing ([A]: `who.py` finds the one call) | nothing; not in the specification's state |
| `B_808018E0_subaddierouteDll` (32 halfwords) | scratch of `r:0828` and `r:0F34`: written before every read | a local `Vec<i16>` of `stays_in_territory` |

## 4. Types (ids T…)

```rust
// kit/route.rs
/// T1. A volume or blocker as `SpatialWorld` hands it out (0x18 bytes there).
pub struct TerritoryVolume { pub centre: Vec3, pub radius: i16, pub half_height: i16 }

/// T2. One group's graph.
pub struct RouteGraph {
    pub neighbours: Vec<Vec<u8>>, // per volume, the overlapping volumes, ascending
    pub users: i16,
}
/// T3. `None`: no directory (before the first use, after `free`).
pub struct RouteGraphs { pub groups: Option<Vec<Option<RouteGraph>>> }

/// T4 [O2: the caller's bit set; the tests are bit tests].
pub struct SteerOptions(pub u32);
// AVOID_PLAYER 0x1, AVOID_ACTORS 0x2, IGNORE_VOLUMES 0x100, IGNORE_BLOCKERS 0x200,
// IGNORE_WALLS 0x400, FIND_OBSTACLE 0x800, ALWAYS_PROBE_WALLS 0x2000, SWAP_HEADINGS 0x4000

/// T5. The result's halfword +0x06.
pub struct SteerBlock(pub u16);
// LEAVES_TERRITORY 0x1, BLOCKER 0x2, OBSTACLE 0x4, WALL_ON_ONE_SIDE 0x8,
// WALL_ON_OTHER_SIDE 0x10, KEEPS_HEADING 0x1C

/// T6. 0xC bytes; `Copy`, `Default`.
pub struct SteerResult {
    pub obstacle_position: ShortVec3, // +0x00
    pub block: SteerBlock,            // +0x06
    pub obstacle: Option<MarkerId>,   // +0x08 [O4]
}

/// T7. The two headings of a step.
pub struct Headings { pub wanted: f32, pub goal: f32 }

/// T8 [O2: the five values `r:16F0` returns and `r:1784` switches on].
pub enum ObstacleKind { Actor, Player, Own, Other, PassableActor }
/// T9.
pub struct ObstacleSphere { pub centre: Vec3, pub radius: f32 }

// kit/util.rs
pub const DRILL_ATTACK: i32;   // the attack C23 and C24 look for (Q-g3-30)
/// T10. Four `s16`, in this order.
pub struct GroundRect { pub min_x: i16, pub min_z: i16, pub max_x: i16, pub max_z: i16 }

// kit/bounce.rs
pub const FLIGHT_STEP: f32;    // the literal step of C29
/// T11. 0x20 bytes (eight floats); `Copy`.
pub struct Hop { pub target: Vec3, pub launch_speed: f32, pub velocity: Vec3, pub gravity: f32 }
/// T12. The four values of the caller's block (0x38 bytes) `step_bounce` uses.
pub struct Bouncer<'a> { pub position: &'a mut Vec3, pub velocity: &'a mut Vec3, pub floor: f32, pub gravity: f32 }

// kit/multi.rs
pub const CONTROL_LOCKED: i32; pub const CONTROL_FREE: i32; // the modes C32 passes
```

`ObstacleKind` is an enum [O2]: the classifier's five results are
produced by this code alone and consumed by one `match`; the original's
numbers stay in the adapter (`r:16F0`'s return value). `SteerOptions`
has no bit for 0x1000: the option "limit the step to the anchor's
distance" is the presence of `steer`'s `anchor` (Q-g3-13).

Catalogue: `RouteGraphs` (origin `D_80135A90`; aliases `RouteAllocation`,
`RouteSlot`, `RouteEntry`, `RouteDirectory62`), `TerritoryVolume`
(`SubaddieRouteNode`, `RouteSphere1506`, `RoutePlane49`,
`Broad51RouteNode`), `SteerResult` (`RouteResult1506`), `Hop`,
`GroundRect`.

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `r:0000` | `RouteGraphs::init(&mut self, group_count: i32)` | ported | C1 |
| F2 | `r0` | `RouteGraphs::free(&mut self)` | ported | C2 |
| – | `r:011C` | – | **dropped**: it computes the size and the offsets of the heap block that `RouteGraph` replaces (D-20); see Q-g3-28 | C3 |
| F3 | `r:024C` | `neighbours_of<W: SpatialWorld>(world, group: i32, volume: i32) -> Vec<u8>` | ported | C3 |
| F4 | `r1` | `acquire_route<W: ActorWorld + SpatialWorld>(world, actor: ActorIndex)` | ported | C4 |
| F5 | `r2` | `release_route(framework: &mut Framework, actor: ActorIndex)` | ported | C5 |
| F6 | `r3` | `SteerResult::reset(&mut self)` | ported | C6 |
| F7 | `r:0564` | `SteerResult::clear_block(&mut self)` | ported | C6 |
| F8 | `r4` | `is_turn_frame<W: ActorWorld + EngineWorld>(world: &W, actor: ActorIndex) -> bool` | ported | C7 |
| F9 | `r:05B0` | `turn_away_from<W>(world, actor: ActorIndex, point: &ShortVec3, limit: f32, speed: f32, acceleration: f32)` | ported | C8 |
| F10 | `r5` | `turn_after_step<W>(world, actor: ActorIndex, obstacle: &ShortVec3, block: SteerBlock, limit: f32, speed: f32, acceleration: f32)` | ported | C8 |
| F11 | `r6` | `turn_randomly_unless_blocked<W>(world, actor: ActorIndex, block: SteerBlock, mask: u32, chance: f32, min_offset: i32, max_offset: i32) -> bool` | ported | C9 |
| F12 | `r7` | `steer<W: SteerWorld>(world, actor: ActorIndex, result: &mut SteerResult, headings: Headings, distance: f32, options: SteerOptions, anchor: Option<&Vec3>) -> bool` | ported | C10 |
| F13 | `r:160C` | `try_heading<W: SteerWorld>(world, actor, result: &mut SteerResult, heading: f32, distance: f32, options: SteerOptions) -> bool` | ported | C11 |
| F14 | `r:06D0` | `clear_of_blockers<W>(world, actor, result: &mut SteerResult, heading: f32, distance: f32) -> bool` | ported | C12 |
| F15 | `r:0828` | `stays_in_territory<W>(world, actor, result: &mut SteerResult, heading: f32, distance: f32) -> bool` | ported | C13 |
| F16 | `r:0F34` | `next_volume<W>(world, point: &Vec3, group: i32, volume: i32, visited: &mut Vec<i16>) -> Option<usize>` | ported | C13 |
| F17 | `r:0A74` | `clear_of_walls<W: SteerWorld>(world, actor, result: &mut SteerResult, heading: f32, distance: f32, options: SteerOptions) -> bool` | ported | C14 |
| F18 | `r:0D88` | `find_obstacle<W: SteerWorld>(world, actor, result: &mut SteerResult, heading: f32, options: SteerOptions, cubes: Option<&[CubeRef]>) -> bool` | ported | C15 |
| F19 | `r:16F0` | `obstacle_kind(framework: &Framework, own: MarkerId, other: MarkerId, options: SteerOptions) -> ObstacleKind` | ported | C15 |
| F20 | `r:1784` | `obstacle_sphere<W: SteerWorld>(world, own: MarkerId, other: MarkerId, options: SteerOptions) -> Option<ObstacleSphere>` | ported | C15 |
| F21 | `r:183C` | `limit_step(framework: &Framework, actor: ActorIndex, distance: f32, anchor: &Vec3) -> f32` | ported | C16 |
| F22 | `r8` | `follow_territory<W>(world, actor: ActorIndex, fallback: &Vec3) -> bool` | ported | C17 |
| F23 | `r9` | `follow_territory_sliding<W: … + PhysicsWorld>(world, actor: ActorIndex, fallback: &Vec3, reset_at_once: bool) -> bool` | ported (from the assembly) | C18 |
| F24 | `u0` | `util::leave_cube_grid<W>(world, actor: ActorIndex)` | ported | C19 |
| F25 | `u1` | `assign_territory<W: ActorWorld + SpatialWorld>(world, actor: ActorIndex) -> bool` (§5.4's `route_at_position`, Q-g3-14) | ported | C20 |
| F26 | `u2` | `assign_territory_at<W>(world, actor: ActorIndex, point: &Vec3) -> bool` | ported | C20 |
| F27 | `u3` | `refresh_territory_volume<W>(world, actor: ActorIndex) -> bool` | ported | C21 |
| F28 | `u4` | `reset_activity_radius<W: ActorWorld>(world, actor: ActorIndex, everywhere: bool)` | ported | C22 |
| F29 | `u5` | `is_drilled_by<W: ActorWorld + PlayerWorld>(world, actor: ActorIndex, other: MarkerId) -> bool` | ported | C23 |
| F30 | `u6` | `shake_if_drilled<W>(world, actor: ActorIndex, amount: i32) -> bool` (false when it shook) | ported | C24 |
| F31 | `u7` | `shake<W: ActorWorld + EngineWorld>(world, actor: ActorIndex, amount: i32)` | ported | C24 |
| F32 | `u:0260` | `shake_point(point: &mut Vec3, counter: &FrameCounter, amount: i32)` | ported | C24 |
| F33 | `u8` | `make_marker_passable<W: ActorWorld>(world, marker: MarkerId) -> ActorIndex`; no caller in the game but F34 | ported | C25 |
| F34 | `u9` | `flag_and_make_passable<W: ActorWorld + ProgressWorld>(world, marker: MarkerId, flag: ProgressFlag) -> ActorIndex`; no caller in the game | ported | C25 |
| F35 | `u10` | `GroundRect::between_props<W: SpatialWorld>(world, id: i32) -> GroundRect` | ported | C26 |
| F36 | `u11` | `stays_in_territory_after<W>(world, actor: ActorIndex, heading: i32, distance: i32) -> bool` | ported | C27 |
| F37 | `u12` | `GroundRect::random_point(&self, rng: &mut Rng) -> [i16; 2]` | ported | C28 |
| F38 | `b0` | `Hop::plan(&mut self, position: &Vec3)` | ported | C29 |
| F39 | `b1` | `bounce::step_bounce(body: Bouncer<'_>, time: &FrameTime) -> bool` | ported | C31 |
| F40 | `b2` | `Hop::step_height(&mut self, position: &mut Vec3, time: &FrameTime) -> bool` | ported | C30 |
| F41 | `m0` | `multi::lock_players<W: PlayerWorld>(world, state: i32)` | ported | C32 |
| F42 | `m1` | `lock_players_with<W: PlayerWorld>(world, state: i32, argument: i32)` | ported | C32 |
| F43 | `m2` | `release_players<W: PlayerWorld>(world)` | ported | C32 |
| F44 | `m3` | `place_players_at_props<W>(world, first_id: i32)` | ported | C33 |
| F45 | `m4` | `fix_cameras<W>(world, place: i32)` | ported | C34 |
| F46 | `m5` | `owner_of<W: ActorWorld + PlayerWorld>(world, marker: MarkerId) -> PlayerSlot` | ported | C35 |
| F47 | `m6` | `keep_players_within<W: PlayerWorld>(world, centre: &Vec3, radius_squared: f32)` | ported | C36 |

48 originals: 47 ported, 1 dropped; all fixed. `SteerWorld` is a
blanket trait for the steering step's bounds (`ActorWorld + SpatialWorld
+ PlayerWorld + EngineWorld + ModelWorld + PendingFramework`): eight
functions share them.

Parameters:

- F12 has seven parameters; `Headings` joins the two angles that
  `SWAP_HEADINGS` swaps.
- F23's `reset_at_once: bool` [O1]: the original tests one bit of a word
  the kinds pass; the adapter derives it.
- F28's `everywhere: bool` [O1]: only tested.
- F9 to F11 pass the three (or four) numbers on to group 1's `turn_yaw`
  and `turn_randomly`; the names are group 1's.
- F38 to F40 take no world: the kind copies its state out and in
  (§4.6); the frame's time is `EngineWorld::frame_time()` at the call
  site.
- F46 returns the slot as it comes [O5].
- F26, F36: the integers are the original's [O5].

## 6. The cut

- `route.rs`, four parts: the graphs (F1 to F5), turning (F8 to F11),
  the steering step (F12 to F21, the entry point first, then the tests
  in the order `try_heading` runs them, then the obstacle search),
  following (F22, F23).
- `steer` (51 lines in the C) stays one function over its nine statics.
  The alternating probe is a private `probe_sides(world, actor, result,
  from: f32, first_step: f32, distance, options) -> bool` (preferred).
- F22 and F23 share "is the position inside this cylinder at its
  height"; they differ in the test they use (two strict comparisons and
  a circle test in F22, `is_point_in_cylinder` in F23) and stay separate
  [copies that differ]; the walk over the neighbours is a private
  `neighbour_holding(world, group, volume, test) -> Option<u8>`
  (preferred) taking the test as a closure.
- `util.rs`: in the order of the entry points; `GroundRect` first.
- `bounce.rs`, `multi.rs`: as declared.

## 7. Idioms

- F4: the graph is `(0..count).map(|volume| neighbours_of(world, group,
  volume))` collected; the original's two passes over the pairs are one
  (Q-g3-28).
- F3: ascending over the other volumes; the count is the list's length.
- F12: the wanted heading is tried once; then `for _ in 0..4` with the
  two running headings, the goal's side first; each new heading is
  normalised before its try.
- F14 walks the blockers from the last to the first.
- F15 is a loop without a counter: it ends by one of the three results
  of the circle test or by `next_volume` finding nothing. `visited`
  starts as the actor's volume alone.
- F16's result is the neighbour's **place in the list**, which the
  caller stores as the next volume, as the original does (G: it is not
  the neighbour's own index; reported, kept).
- F18: the original's `pos` is one float the vector helpers write
  through (a buffer overrun on its stack that happens to work); the port
  uses a `Vec3`.
- F26 reads the group back through the view after storing it.
- F30, F31: the sign is `counter.masked(1) != 0`.
- F44: the id counts up for every slot, also the absent ones.
- F47: "outside" is `radius_squared < distance_squared`.
- F38: a `while` over (speed, height, time); no closed form (R-4.5a).

## 8. Names (ids N…)

| Original | Name |
|---|---|
| "route", "node" of the route helpers | **territory group**, **volume** (N20; Q-4a-8: confirmed) |
| the group's second list (`func_800CC61C`, `func_800CC684`) | **blockers** |
| the volume's flag bit 0 (`func_800CC6CC`) | the volume **has walls** |
| the "route slot" count | the graph's **users** |
| result flags | **block** bits |
| `Dll.c` 0 ("freeze") | leave the cube grid |
| `Dll.c` 4 ("sound timer") | the **activity radius** (the bits are stage F's `radius`) |
| `Dll.c` 5, 6 ("riding") | **drilled** (attack 0xB with the player standing on the actor) |
| `Dll.c` 8, 9 ("despawn") | make passable (they clear `collidable`) |
| `Dll.c` 10, 12 ("bounds", "rect") | **ground rectangle** |
| `bounce.c`'s actor data | a **hop** |
| `multi.c` 6 ("push out") | keep players **within** |

## 9. For the specification and the adapter

- State: `D_80135A90` and the blocks behind its handles. The adapter
  builds the directory and each graph block from `RouteGraphs` (the
  offsets table, then per volume a count byte and the indices, each
  list padded to four bytes). **The padding bytes of the lists are not
  written by the original** (the block is not cleared): the comparison
  has to leave them out; if the harness cannot mask bytes of a served
  heap block, that is a missing feature to report, not to design
  around.
- The territory: per case a table of one or two groups with up to five
  volumes and three blockers (Q-g3-28 decides whether as stubs' objects
  or as the zone table's state).
- Thresholds: C3 (centres exactly the sum of the radii apart), C12 (the
  nearer crossing at the step's end), C13 (the step's end on a circle),
  C16 (both bounds), C17 / C18 (the height bounds, the circle), C30 /
  C31 (the floor), C36 (the radius).
- C11: the RNG's state words; the draw happens only on the path of its
  row.
- C15 and C29: the stopping inputs of their rows.
- C19: the marker with the bit set (nothing is called) and clear.
- C20: the stub results of its row.
- C29: `gravity` and `launch_speed` in the ranges of its row, in a
  specification file of its own, so that the loop ends.
- Unit tests: `RouteGraphs` acquire, acquire, release, release frees;
  the panics of C4 (no group), C13 (32 volumes), C26 (one prop);
  `GroundRect::random_point` stays inside.
- `r9` (C18): the porter compares against the original in the oracle as
  every function; the decompiled C is only a guide there.

## 10. Considered and rejected

- **`Rc` graphs** (the mapping's note): the count is an `s16` the oracle
  compares, and acquire and release are entry points.
- **`steer` returning the result:** the kind's `SteerResult` keeps its
  obstacle position across steps, and the position is stored through a
  stop point (C15).
- **`enum SteerOutcome`:** the block bits accumulate over the nine tries
  and the kinds test them singly afterwards.
- **A closed form for the flight time:** R-4.5a; the step loop's result
  differs in the last bits.
- **`Hop` and the bouncing body as one type:** the two layouts and the
  two steps differ (C30, C31).
- **`multi` as methods of the party** (the mapping's note): 4c's
  decision; the functions only make up-calls and can move without a
  change.
- **Reading the anchor from `Actor::local`:** Q-g3-13.

## 11. Open questions

Against the interface plan: Q-g3-9, 11, 13, 14, 15 (§0.4 of
`damage_targets.md`).

- **Q-g3-28. How the oracle runs the six territory getters and the two
  cube-list functions.** They are plain reads of `world::spatial`'s
  tables. Options: (a) they run for real (`allow`) over the zone table
  as state of the case; the adapter's world answers the same methods
  from that state without a log; the port may then ask them in any
  order (one pass in F4, and `r:011C` is dropped); (b) they are stubs:
  every call is logged, the port must make the original's calls in the
  original's order, and `r:011C` is ported as a pass that only counts
  (`neighbour_counts`), called by F4 before the lists are built.
  Recommended: (a); it needs the layout of the zone table in the
  specification (two lists of 0x18-byte records per 0x1C-byte group).
  Assumed: (a). Under (b) F4's cut and one function change; nothing
  else.
- **Q-g3-29. `r9` is not a verified decompilation.** Planned from the C's
  shape; the porter works from the assembly. If the assembly shows
  another signature or another use of the option word, F23 changes and
  the porter reports it as a deviation from the plan with the evidence.
- **Q-g3-30. The player's attack 0xB.** Named `DRILL_ATTACK` from its
  callers (the Bill Drill's plates and boulders); the type of
  `PlayerWorld::attack_on`'s result is 4c's.
- **Q-g3-31. Three bugs of the original kept or turned into panics:**
  F5 releases by the actor's own group although F4 may have acquired by
  the respawn record's (slot -1); F16's result is a place in the
  neighbour list used as a volume index; F35 with fewer than two props.
  Recommended: report them (category G) with their reachability when
  the kinds are ported; the port panics where the original leaves its
  blocks (PORTING_GUIDE §6.2).

## 12. Checks

- [x] All 48 functions read in full; each once in §5 (one dropped, with
      the argument).
- [x] Stop points: C15, C29; wraps: C4, C5, C28; random: C11, C28; the
      rest checked "none" (the other float-to-integer steps of the TUs
      are integer-to-float).
- [x] Thresholds in §9.
- [x] Tables: the territory by up-call; the graphs owned; no raw
      pointer.
- [x] O1, O2, O4, O5 cited; `&mut` outputs named with their reason; the
      two stop-point exceptions have their inputs [O9].
- [x] Grep: `Route`, `Steer`, `Territory`, `Hop`, `Bounce`, `Rect` in the
      crates: `bt_core` has rectangles of screen coordinates only
      (`bt_render::gfx`), none for the ground plane; `subsystems::physics`
      will have its own bounce (`chbounce`), which is another component.
- [x] Long functions: none over 80 lines in the C (`r7` 51, `r9` 55,
      `r:0828` 45).
- [x] Repeated block: the cube walk is H2 of `search_links.md`.
- [x] Declarations compile (`workers/p4a/g3/src/kit/{route,util,bounce,
      multi}.rs`).
- [ ] Not checked: `r9` against the assembly (Q-g3-29); the callers'
      values of the steering options beyond the constants named here
      (a kind may pass further bits: they are ignored, as in the
      original); the layout of the graph block's padding against a run.
