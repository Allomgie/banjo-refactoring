# Plan: `actors::framework::kit::{find, link, chase, marker, zone, section, probe, custom_hits}` (from `su/baddie/find.c`, `link.c`, `su/chase.c`, `su/baddie/marker.c`, `zone.c`, `sect.c`, `3d.c`, `customhits.c`; decomp `dd255b2`)

Read `damage_targets.md` §0 first (files, flag views, up-calls,
questions against the interface plan).

## 1. Summary

Eight small kit modules, 38 functions: searches over the actor array
(`find`), the weak reference to another actor (`link`), the "one chaser
at a time" arbiter (`chase`), the node props of an id (`marker`), the
actor's environment zone (`zone`), actors and the map's sections
(`section`), vertical casts (`probe`), and the hit test against a
model's hit volumes with its one-entry cache (`custom_hits`).

Shape: free functions over `&Framework` where only the framework's state
is read (all of `find` but one, `link`), over `&mut W` where a module
later in the order is asked; `TrackedActor` is a `Copy` kit struct with
methods; two caches are fields of `InteractionKitState`.

## 2. Contract (ids C…)

"Live" means not marked for deletion (lifecycle bit 17). Every loop over
the actors runs from the last actor to the first (`Actors::last` /
`previous`; no call in these loops changes the array). Unless a row says
otherwise: no stop point, no wrap, no random draw.

**find** (`fN` is `subaddiefind_entrypoint_N`)

| Id | Original, callers | Reads / writes | Calls | Raw values, stops | Domain, specials; adapter |
|---|---|---|---|---|---|
| C1 | `f0`; `f7`, kinds | each actor: id (ids 20..9), kind state (territory 15..10), bit 17, position | `distance_squared`, `sqrtf` | an id below 0 matches any; an actor is skipped for the two ids of `NEVER_NEAREST`, for the excluded state, when marked; the first candidate always wins, later ones when strictly nearer; the distance output is written when the pointer is given, **also without a find** (the root of 0) | adapter: the out float |
| C2 | `f1`; kinds | as C1, and each actor's marker | `distance` | as C1, but the distance is not squared, the start value is a large constant of the code, and actors with the asker's marker are skipped; the output is that start value without a find | – |
| C3 | `f2`, `f3`; kinds | id, bit 17 | – | `f2` writes the cursor only on a find; `f3` continues from the caller's cursor; both compare the id with the raw argument (no "any") | adapter: the cursor word |
| C4 | `f4`; `f11`, kinds | id, bit 17 | – | stops collecting when the count **equals** the limit: a limit of 0 or less never stops | limit 1, the exact count, 0 |
| C5 | `f5`; kinds | id, bit 17, position | the caller's distance function per candidate | the radius is squared first: the function must give a squared distance | the function is an I19 callback or an allowed `bt_core` function |
| C6 | `f6`; kinds | id, bit 17 | – | the list ends with -1; an actor is added once per matching entry, so an id listed twice adds it twice | lists with a repeat |
| C7 | `f7`; kinds | writes actor +0x3C (`target`) | C1 with no excluded state | the limit is an integer compared as a float; **Stop:** the result is the distance (or -1) converted to an integer, **after** the store of the target | the stop needs a distance of 2^31: outside any map; spec: positions within ±30000 |
| C8 | `f8`; `link` 3, kinds | each actor's marker number (+0x12 bits 15..1), bit 17 | – | an actor without a marker reads through NULL (the port panics; [A] every actor of the array has one) | – |
| C9 | `f9` | id, bit 17 | – | – | – |
| C10 | `f10`, `f11`; kinds | `f11`: behaviour 15..7 of the first 20 live actors of the id; `f10` writes +0x3C | `f4` with limit 20 | an instance behind the 20th actor of its kind is not found | 21 actors of one id |
| C11 | `f12`; kinds | ids 31..21 (the placement number), bit 17 | – | – | – |
| C12 | `f13`; kinds | props' flag bit 0, markers' has-actor bit, bit 17 | `cubes_around(point)`; per cube its props (group 2's range), `Actors::of_marker` | the original fills a static list of 30 words and ends it with NULL; more than 29 actors write past it (R-4.11: the port panics, DEVIATIONS §1) | adapter: writes the returned list into `D_80136D10` and compares; 29 and 30 actors |

**link** (`lN`), **chase**, **marker**, **zone**, **section**, **probe**, **custom_hits**

| Id | Original, callers | Reads / writes | Calls | Raw values, stops | Domain, specials; adapter |
|---|---|---|---|---|---|
| C13 | `l0`, `l1`, `l5` | the 8 bytes | – | `l1` with no marker clears; the number is the marker's 15 bits as a word | – |
| C14 | `l2`, `l4` | marker +0x12, the actor's bit 17 | `Actors::of_marker` | valid: a marker is held, its number is the stored one, its actor is live; else both fields are cleared; `l4` then hands out the actor ([D]: the callee's result, assembly) | a marker freed and reused (another number) |
| C15 | `l3` | – | `f8` only for a number other than 0 | the marker is cleared first; true when a marker was found | – |
| C16 | `suchase_entrypoint_0`, `_1`; 8 kinds | writes the cache | the frame counter (direct); on a new frame: sense position, C17 | the cache is refreshed once a frame; `_1`: true when there is no chaser or the chaser is the asker's marker | frame equal / different; adapter: the cache block |
| C17 | `func_808000A8_suchase` | props' bit 0, has-actor, lifecycle bits 30 and 29, positions | `cubes_around_and_outside(point)`, per cube its props, `Actors::of_marker`, `distance_squared` | a chaser has bit 30 and not bit 29; strictly nearer wins; the cache's marker is written only on a find (the caller cleared it) | two chasers at equal distance (the first found stays) |
| C18 | `subaddiemarker_entrypoint_0`, `_1`; 9 and 18 kinds | – | `props_with_id(id, 40)`; per prop group 2's `NodeProp::scale` | the first and the last parameter are not read (the actor and a count); `_1` keeps the props whose selector equals the argument | adapter: the out array of 0x18-byte records |
| C19 | `subaddiezone_entrypoint_0`; the manager, the constructor, 2 kinds | territory bit 18; reads and writes presentation 31..24 | `environment_zone_at(position, zone)` unless bit 18 | the result's low byte is stored | bit 18 set and clear |
| C20 | `subaddiezone_entrypoint_1`; `func_8010A874`, 2 kinds | presentation 31..24 | `environment_zone_flag(zone)` | [D] the callee's result is returned (assembly) | – |
| C21 | `subaddiesect_entrypoint_0`; 20 kinds | territory bit 3, lifecycle bit 16, the marker's and prop's bits through F of `damage_targets.md` | `section_holds_point(section)` (4b-1's, was `section_loaded`, P2-34); then by option, in the order of §7 | options are bit tests | every option alone and all; resources acquired or not; visible or not |
| C22 | `subaddiesect_entrypoint_1` | position | `section_at(position)` | [D] the callee's result | – |
| C23 | `subaddiesect_entrypoint_2`; kinds | position, rotation, actor +0x14 (group 2's filter word); writes position y, pitch, roll | `section_floor_below(section, from, to, normal, filter)`; on a hit with snap: `slope_pitch_and_roll`; then group 1's `store_floor_hit` | the cast runs from 100 above to 100 below; pitch and roll are written only when `slope_pitch_and_roll` succeeds | hit and miss, snap on and off |
| C24 | `subaddie3d_entrypoint_0`, `_1`; 2 kinds | – | `floor_below(from, to, normal, filter)` | the two differ only in the filter; the height is written on a hit only | – |
| C25 | `subaddiecustomhits_entrypoint_0`; group 1's `model_of`, 5 kinds | marker +0x0C, behaviour bit 31 | `Marker::set_custom_hits`, group 1's setter of bit 31 | – | – |
| C26 | `…_1` | – | – | hands out the kit's table | – |
| C27 | `…_2`: the table's hit test, called by the collision | actor position, scale; writes the cache on a hit | `Actors::of_marker`, group 1's `cached_model_of(marker)`, group 1's skeleton of the actor (`func_801040A8`), `count_or` of it (`func_800AE0B8`), group 1's `model_has_hit_volumes` (`func_800B2824`), group 1's `drawn_rotation`, `sphere_hits_model`; on a hit the frame counter | 0 without a model or with an empty skeleton; 0 for a scale of exactly 0 (the collision is not asked); the answer passes through; the hit point is the caller's pointer passed on [O6 exception, D7] | scale 0.0; hit and miss |
| C28 | `…_3`; kinds | actor +0x6A (group 1's metric, unsigned), scale | group 1's `model_centre`, `is_point_in_sphere` | true when the point is **outside** the sphere of metric times scale plus margin | on the bound |
| C29 | `…_4`; the collision front-end, kinds | the cache, the actor's marker number | the frame counter only when the number matches; else group 1's `sphere_centre` | the radius output is optional in the original | cache of this frame, of the last frame, of another marker |
| C30 | `…_5`; `core2/1EE27C0.c`, kinds | the prop's bit 1 (`is_model`), actor +0x6A, scale, position | not a model: `markers::bounds`; a model: group 1's metrics (`func_80103328`), the centre is the position | the radius is the metric times scale times a constant of the code | – |

Exceptions:

- **O6, C27 (D7):** the hit point is a pointer the original passes on to
  the collision's function; the oracle compares it as the caller's
  object. `sphere_hits_model` keeps `hit_point: &mut Vec3`.
- **O6, C3:** `f3`'s cursor is the caller's loop position (stage F's
  `ActorCursor` form); it stays `&mut`.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_808001D0_suchase` (frame, marker) | game state with initial values (the frame starts at a value no frame has) | `InteractionKitState::chase: ChaseCache`; `Default` is the original's start |
| `D_80124400` (six of eight words: centre, radius, marker number, frame), handed out by `func_80104124` | game state with initial values (a number no marker has) | `InteractionKitState::custom_hit: CustomHitCache` |
| `D_80136D10` (30 words), handed out by `func_8010413C` | scratch: `f13` fills it before returning it; `f13` is the only user of `func_8010413C` ([A]: `who.py`, 2 references) | the returned `Vec` |
| `B_808001E0_subaddiemarker` (40 pointers) | scratch: filled by the search before every read | the up-call's `Vec` |
| `D_80800350_subaddiecustomhits` (four words: three zero, the hit test) | a table of hooks (R-4.3) | `CustomHitsRef::MODEL`, answered by `HandlerWorld::custom_hits` |

## 4. Types (ids T…)

```rust
// kit/find.rs
pub const NEVER_NEAREST: [ActorId; 2];       // the two ids C1 and C2 skip (Q-g3-24)
pub const INSTANCE_SEARCH_LIMIT: usize = 20; // C10
pub const NEARBY_ROOM: usize = 29;           // C12 [R-4.11]

/// T1. A nearest-actor search's answer.
pub struct Nearest { pub actor: Option<ActorIndex>, pub distance: f32 }

// kit/link.rs
/// T2 (N23). 8 bytes; `Copy`, `Default` (no marker, number 0).
pub struct TrackedActor {
    pub marker: Option<MarkerId>, // +0x00 [O4: one test, non-NULL]
    pub number: i32,              // +0x04
}

// kit/chase.rs
/// T3.
pub struct ChaseCache { pub frame: i32, pub chaser: Option<MarkerId> }

// kit/marker.rs
pub const SEARCH_LIMIT: usize = 40;
/// T4. One found node prop (0x18 bytes of the original's output).
pub struct FoundProp { pub position: Vec3, pub selector: i32, pub yaw: f32, pub scale: f32 }

// kit/section.rs
/// T5 [O2: a bit set of the caller].
pub struct SectionOptions(pub u32);
impl SectionOptions {
    pub const RELEASE_RESOURCES: Self = Self(0x01);
    pub const COLLISION: Self = Self(0x02);
    pub const PROP_FLAG: Self = Self(0x04);
    pub const VISIBILITY: Self = Self(0x08);
    pub const FADE_IN: Self = Self(0x10);
    pub fn has(self, option: Self) -> bool;
}

// kit/probe.rs
/// T6. The filter of a cast.
pub struct ProbeFilter(pub u32);
impl ProbeFilter { pub const GROUND: Self; pub const SURFACE: Self; } // the masks of entry points 0 and 1

// kit/custom_hits.rs
/// T7 [O14]. The marker's +0x0C becomes `Option<CustomHitsRef>`.
pub struct CustomHitsRef(pub NonZeroU16);
impl CustomHitsRef { pub const MODEL: Self; }
pub type HitTestHook<W> = fn(&mut W, MarkerId, &Vec3, f32, &mut Vec3, u32) -> i32;
/// The first three words (P4-01, Q-4b2-4: 4b-2's collision reads them; the
/// framework's one table holds zeros).
pub type CustomSegmentHook<W> = fn(&mut W, MarkerId, &Vec3, &mut Vec3, &mut Vec3, SurfaceFlags) -> Option<TriangleHit>;
pub type CustomSweepHook<W> = fn(&mut W, MarkerId, &Vec3, &mut Vec3, f32, &mut Vec3, i32, SurfaceFlags) -> Option<TriangleHit>;
pub type CustomSphereHook<W> = fn(&mut W, MarkerId, &mut Vec3, f32, &mut Vec3, SurfaceFlags) -> Option<TriangleHit>;
/// T8. A custom-hit table (four words: a segment, a sweep and a sphere
/// hook, then the hit test).
pub struct CustomHits<W> {
    pub segment_hit: Option<CustomSegmentHook<W>>,
    pub sweep_hit: Option<CustomSweepHook<W>>,
    pub sphere_hit: Option<CustomSphereHook<W>>,
    pub hit_test: Option<HitTestHook<W>>,
}
/// T9.
pub struct CustomHitCache { pub centre: Vec3, pub radius: f32, pub marker_number: i32, pub frame: i32 }
/// T10.
pub struct HitSphere { pub centre: Vec3, pub radius: f32, pub from_model_hit: bool }
```

`world_ext.rs` also declares `PosedModel` (the model, position, drawn
rotation, scale and marker `sphere_hits_model` is asked with: five of the
original's ten arguments travel together).

Fields this unit names (L1): none beyond §0.1 and `Actor::target`
(`damage_targets.md`). It reads group 1's metric at +0x6A, the skeleton
behind marker +0x10 and group 2's word at actor +0x14 through their
owners' names.

Catalogue: `TrackedActor` (aliases `BaddieLink1425`, `ALLink` as the
decompilation mistypes it), `ChaseCache`, `CustomHitCache` (alias
`CustomHitSnapshot`), `FoundProp` (`MarkerSearchResult`), `Nearest`,
`SectionOptions`, `CustomHitsRef`, `CustomHits`.

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `f0` | `find::nearest_to_point(framework: &Framework, point: &Vec3, id: Option<ActorId>, excluded_state: Option<u32>) -> Nearest` | ported | C1 |
| F2 | `f1` | `nearest_to_actor(framework, from: ActorIndex, id: Option<ActorId>, excluded_state: Option<u32>) -> Nearest` | ported (a copy that differs, see C2) | C2 |
| F3 | `f2` | `first_of_id(framework, id: i32) -> Option<(ActorIndex, ActorCursor)>` | ported | C3 |
| F4 | `f3` | `next_of_id(framework, id: i32, cursor: &mut ActorCursor) -> Option<ActorIndex>` | ported | C3 |
| F5 | `f4` | `actors_of_id(framework, id: i32, limit: usize) -> Vec<ActorIndex>` | ported | C4 |
| F6 | `f5` | `actors_of_id_within(framework, id: i32, limit: usize, centre: &Vec3, radius: f32, measure: impl Fn(&Vec3, &Vec3) -> f32) -> Vec<ActorIndex>` | ported | C5 |
| F7 | `f6` | `actors_of_ids(framework, ids: &[i16], limit: usize) -> Vec<ActorIndex>` | ported | C6 |
| F8 | `f7` | `target_nearest(framework: &mut Framework, actor: ActorIndex, id: Option<ActorId>, max_distance: i32) -> i32` | ported | C7 |
| F9 | `f8` | `actor_by_marker_number(framework, number: i32) -> Option<ActorIndex>` | ported | C8 |
| F10 | `f9` | `count_of_id(framework, id: i32) -> i32` | ported | C9 |
| F11 | `f10` | `target_instance(framework: &mut Framework, actor: ActorIndex, id: i32, instance: i32) -> bool` | ported | C10 |
| F12 | `f11` | `actor_by_instance(framework, id: i32, instance: i32) -> Option<ActorIndex>` | ported | C10 |
| F13 | `f12` | `actor_by_placement(framework, placement: i32) -> Option<ActorIndex>` | ported | C11 |
| F14 | `f13` | `actors_near<W>(world, point: &Vec3) -> Vec<ActorIndex>` | ported | C12 |
| F15 | `l0` | `TrackedActor::clear(&mut self)` | ported | C13 |
| F16 | `l1` | `TrackedActor::track(&mut self, markers: &Markers, marker: Option<MarkerId>)` | ported | C13 |
| F17 | `l2` | `TrackedActor::validate(&mut self, framework: &Framework) -> bool` | ported | C14 |
| F18 | `l3` | `TrackedActor::rebind(&mut self, framework: &Framework) -> bool` | ported | C15 |
| F19 | `l4` | `TrackedActor::actor(&mut self, framework: &Framework) -> Option<ActorIndex>` | ported | C14 |
| F20 | `l5` | `TrackedActor::copy_to(&self, other: &mut TrackedActor)` | ported | C13 |
| F21 | `suchase_entrypoint_0` | `chase::nearest_chaser<W>(world) -> Option<MarkerId>` | ported | C16 |
| F22 | `suchase_entrypoint_1` | `may_chase<W>(world, actor: ActorIndex) -> bool` | ported | C16 |
| F23 | `func_808000A8_suchase` | `find_nearest_chaser<W>(world, point: &Vec3) -> Option<MarkerId>` | ported | C17 |
| F24 | `subaddiemarker_entrypoint_0` | `marker::props_of_id<W: SpatialWorld>(world, id: i32) -> Vec<FoundProp>` | ported | C18 |
| F25 | `subaddiemarker_entrypoint_1` | `props_of_id_and_selector<W: SpatialWorld>(world, id: i32, selector: i32) -> Vec<FoundProp>` | ported | C18 |
| F26 | `subaddiezone_entrypoint_0` | `zone::refresh_environment_zone<W: ActorWorld + SceneWorld>(world, actor: ActorIndex)` (§5.4); replaces `PendingFramework::refresh_environment_zone` | ported | C19 |
| F27 | `subaddiezone_entrypoint_1` | `environment_zone_flag<W: ActorWorld + SceneWorld>(world, actor: ActorIndex) -> u8` | ported | C20 |
| F28 | `subaddiesect_entrypoint_0` | `section::follow_section<W>(world, actor: ActorIndex, section: i32, options: SectionOptions) -> bool` | ported | C21 |
| F29 | `subaddiesect_entrypoint_1` | `section_of<W>(world, actor: ActorIndex) -> i32` | ported | C22 |
| F30 | `subaddiesect_entrypoint_2` | `probe_section_floor<W>(world, actor: ActorIndex, section: i32, snap_to_floor: bool) -> bool` | ported | C23 |
| F31 | `subaddie3d_entrypoint_0`, `_1` | `probe::height_between<W: SpatialWorld>(world, point: &Vec3, above: f32, below: f32, filter: ProbeFilter) -> Option<f32>` | merged (the two differ in one constant; two aliases; the specification has both entries, each with its filter) | C24 |
| F32 | `subaddiecustomhits_entrypoint_0` | `custom_hits::use_custom_hits<W: ActorWorld>(world, actor: ActorIndex, hits: CustomHitsRef)` (§5.4) | ported | C25 |
| F33 | `…_1` | `custom_hits_table() -> CustomHitsRef` (§5.4) | ported | C26 |
| F34 | `…_2` | `sphere_hits_model<W>(world, marker: MarkerId, centre: &Vec3, radius: f32, hit_point: &mut Vec3, filter: u32) -> i32` | ported | C27 |
| F35 | `…_3` | `misses_bounding_sphere<W>(world, actor: ActorIndex, point: &Vec3, margin: f32) -> bool` | ported | C28 |
| F36 | `…_4` | `hit_sphere<W>(world, actor: ActorIndex) -> HitSphere` | ported | C29 |
| F37 | `…_5` | `target_sphere<W>(world, actor: ActorIndex) -> (f32, Vec3)` (as stage F's `markers::bounds`) | ported | C30 |

38 originals: 37 items (F31 merges two), all ported, all fixed. Planned
helpers:

- **H1 (fixed)** `find::live_actors(framework: &Framework) -> impl
  Iterator<Item = ActorIndex>`: the live actors from the last to the
  first; F1, F2, F5 to F7, F9, F10, F13 are filters over it. (F3, F4 use
  the cursor, since `f3` continues from the caller's.)
- **H2 (fixed)** `find::markers_in_cube<W>(world, cube: CubeRef) ->
  Vec<MarkerId>` (`pub(crate)`): the markers of the cube's props with
  flag bit 0, in the prop array's order. Used by F14, F23 and
  `navigation.md`'s obstacle search: the one block the C repeats three
  times (plus the collision's queries, not in 4a). O7: the range is asked
  once per cube before its props are read, as in each copy.
- **H3 (preferred)** `find::is_candidate(actor: &Actor, id:
  Option<ActorId>, excluded_state: Option<u32>) -> bool`: the common test
  of F1 and F2.

Parameters and results:

- `id: Option<ActorId>` where the original treats a negative id as "any"
  (F1, F2, F8) [O4: one test, `< 0`; the adapter maps every negative id
  to `None`]. `id: i32` where it compares the raw argument (F3 to F5,
  F9 to F12) [O5]: an id that is no actor id matches nothing, and the
  kinds pass constants. Q-g3-25 proposes `ActorId` there.
- `excluded_state: Option<u32>`: the original compares the kind state
  with any `int`; the kinds pass -1 for "none" [O5: narrowed to -1 and 0
  to 63, Q-g3-25].
- F8's result is the original's integer: the distance truncated, or -1
  [O5]; the kinds compare it with constants.
- Lists are returned (`Vec`) [O6]; the original's output arrays and
  their terminators are the adapter's.
- F32's `hits` is §5.4's `CustomHitsRef`: the original stores the word as
  it comes, and every caller passes a table [O5, narrowed].
- F27 returns the zone set's flag byte as it is [O13].

Environment: `SpatialWorld`, `SceneWorld`, `CollisionWorld`,
`EngineWorld`, `ModelWorld`, `HandlerWorld` as §0.2; group 1's functions
by §5.4 of the interface plan (`release_resources`, `store_floor_hit`,
`Actor::start_fade_in`, `cached_model_of`, `model_centre`,
`sphere_centre`, `drawn_rotation`, the skeleton, the model metrics); the
props through `PendingFramework::cube_prop` until group 2's are ported.

## 6. The cut

One file per original TU (each is one component); `find.rs` in the
order: constants, `Nearest`, H1 to H3, the searches by id, by number,
instance and placement, the two that set `target`, `actors_near`. No
function is over 60 lines.

`follow_section` (F28) in two private halves (preferred):
`leave_unloaded_section(world, actor, options)` and
`enter_loaded_section(world, actor, options)`.

## 7. Idioms

- F1: "found" is `Option<(ActorIndex, f32)>` during the search; a
  candidate replaces the best when there is none or it is strictly
  nearer. The distance returned without a find is the root of zero.
- F5 to F7: push, then stop when `len == limit`; not `take(limit)` (a
  limit of 0 collects everything, C4).
- F7: for each actor the whole list is walked; no `contains`.
- F12: the first `INSTANCE_SEARCH_LIMIT` of F5, then `find`.
- F17: three conditions in the original's order (the marker's number,
  then the actor's flag); on any failure with a marker held, clear both.
- F18 clears the marker before the search and keeps the number.
- F21: read the frame counter, compare, and only then read the sense
  position; F22 calls F21 every time.
- F28's order, section not loaded: release the resources (option and
  `resources_acquired`), clear collidable, clear the prop flag, clear
  `visible`. Loaded: set collidable, set the prop flag, then with
  `VISIBILITY`: start the fade-in if `FADE_IN` and not yet visible, set
  `visible`.
- F34: the collision is asked with the actor's values read before the
  call (pattern §5.3 of the interface plan); the cache is written after
  it.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| "kind" of `find.c` | **actor id** (N3) |
| `unk70_10` | the **kind state** (group 2's `kind_state()`) |
| `unk74_7` | **instance number** |
| ids 31..21 ("unique id") | **placement number** (N9) |
| link's "id" | the marker's **number** (stage F's `MarkerStamp::number`) |
| chase's "chasing" / "dead" bits | `chases` (30) / `player_driven` (29): the second is not "dead" |
| `marker.c`'s "marker" | **node prop** (N8); "type" is the prop's **selector** |
| `sect.c`'s "section" | the map's **section** (`world::spatial::map_sections`) |
| `3d.c`'s masks | **ground** and **surface** filters (Q-g3-26) |
| custom hit "snapshot" | the custom-hit **cache** |

## 9. For the specification and the adapter

- The actor array as stage F's specs build it, here with ids, kind
  states, instance numbers, placement numbers and bit 17 drawn from
  small sets, so that matches occur: ids from four values (two of them
  `NEVER_NEAREST`'s).
- Thresholds: C1, C2 (two candidates at equal distance: the earlier in
  the walk stays), C5 (the squared radius), C7 (`dist < max`), C17
  (equal distances), C28 (the sphere's bound).
- C12 and C17: the cube list a stub's object of up to three cubes, each
  with a prop range over a block of props; props with and without bit 0,
  markers with and without an actor.
- C16: the state block of two words; the frame counter's word; special:
  the stored frame equal to the counter.
- C27: stubs in the row's order; `func_800AE0B8` and `func_800B2824` are
  ported lower functions (`allow`, or stubs if the model is a stub's
  object: the porter says which); the cache block as state.
- C29: the cache with the actor's number and this frame; with another
  frame; with another number.
- Unit tests: `TrackedActor` round trip; `FoundProp` from a prop;
  `SectionOptions::has`; the panic of C12.
- The manager's and the constructor's specifications move
  `_subaddiezone_entrypoint_0` from `stubs` to `allow`.

## 10. Considered and rejected

- **Iterator adaptors on the actor array as the only API** (the
  mapping's note): every original keeps its entry point (PORTING_GUIDE
  §6.8); `live_actors` is the adaptor they share.
- **A generational handle for `TrackedActor`:** decision A1 has no
  generations; marker and number are the original's own check
  (interface plan §10).
- **`enum ChaseState` or lazily computed arbiter:** the cache is two
  words the oracle compares; `Option<MarkerId>` is the one typed part.
- **Merging `nearest_to_point` and `nearest_to_actor`:** they differ in
  the measure, the start value, the tie rule and the own-marker test.
- **`trait HitShape`** (the mapping's note for `custom_hits`): the table
  is data the marker points to, tested hook by hook (A4).
- **A `Vec3` in/out for the hit point of F34:** the pointer goes on to a
  stub (D7).
- **`Option<ZoneIndex>` for the environment zone:** the byte is passed
  to the zone model's functions as it is and 0 is their own "none".

## 11. Open questions

Against the interface plan: Q-g3-6, 8, 9, 10 (§0.4 of
`damage_targets.md`).

- **Q-g3-24. The two actor ids the nearest searches skip.** One is the
  id stage F names `KEEPS_LINKED_ACTOR` (`manager.rs`); the other has no
  name yet. Assumed: `NEVER_NEAREST` holds both; wave 5 names the kinds.
- **Q-g3-25. Domains [O5].** (1) `id: i32` in F3 to F5, F9 to F12:
  recommended `ActorId` once the registry's ids are typed (wave 5); (2)
  `excluded_state` narrowed to -1 and 0 to 63; (3) F32's `hits` never
  NULL. Recommended: accept (2) and (3).
- **Q-g3-26. The names of the two cast filters.** The mapping calls the
  second "water or material"; its two callers are floor bubbles and a
  fish. Assumed: `GROUND` and `SURFACE`.
- **Q-g3-27. `kit::marker`'s name.** The module searches node props, not
  markers (N4, N8). Options: (a) keep the mapping's `kit::marker`; (b)
  `kit::node_props`. Recommended: (b), with the mapping changed.
  Assumed: (a).

## 12. Checks

- [x] All 38 functions read in full; each once in §5.
- [x] Stop points: C7; wraps: none (checked: the only arithmetic on
      integers is counting).
- [x] Thresholds in §9.
- [x] Tables: `CustomHitsRef` [O14]; the cubes and props by `CubeRef`,
      `CubePropRef`.
- [x] Sentinels: O4 for ids, markers, results; O5 where raw.
- [x] `&mut` outputs: C27 (D7), C3 (cursor); named above.
- [x] Grep: `Tracked`, `Link`, `Chase`, `CustomHit`, `Nearest`,
      `FoundProp` in the crates and `types.toml`: none.
- [x] Repeated block: H2; O7 checked.
- [x] Declarations compile (`workers/p4a/g3/src/kit/{find,link,chase,
      marker,zone,section,probe,custom_hits}.rs`).
- [ ] Not checked: group 2's names for the prop range and the node
      prop's fields (the plans are written in parallel; H2 and F24 name
      what they need); the arguments `func_800B1F8C` takes beyond the
      eight this unit passes on.
