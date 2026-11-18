# Plan: bt_game::subsystems::collision, the query core (from core2/1EA0210.c, 1EA5130.c, 1EA6B20.c, the collision part of 1EC3810.c; decomp FORK HEAD)

> **Group 4b-2 (motion), planner run of 2026-11-16/17: all seven units written, declarations compiled.** Seven units:
> `collision.md` (this), `collision_resolve.md`, `collision_volumes.md`,
> `physics.md`, `physics_steps.md`, `paths.md`, `timers.md`. The questions
> that concern more than one unit are in §11 of this plan (Q-4b2-1 to
> Q-4b2-9); the others are in their unit's plan. Declarations: the `rust`
> blocks of each plan are the file `workers/p4b/g2/src/<unit>.rs` of the
> scratch crate (extracted by `scripts/extract.py`), checked with
> `cargo check`.
>
> **Answers applied (2026-11-18):** all 30 ids of the group (catalog
> `QUESTIONS_W4_OPUS.md`, case checks `CASE_CHECKS_W4.md`); the Part 4
> demands on 4b-2 (P4-05, P4-14) in `collision_resolve.md`,
> `physics.md`, `physics_steps.md`, `paths.md`, `timers.md`. Round 2
> (`APPLY_DECISIONS.md`): #8 the mover's argument `MoverAt` (T9 of
> `collision_resolve.md`, Q-4b2-10); #15 the `TimerExpiry` ids
> (`timers.md` §3). **Open:** none.

## 1. Summary

The collision registry: up to eight providers (the map, the props of the
cube grid), each answering a segment, a sweep and a sphere query; the three
dispatchers ask every provider and keep the last hit and its owner. Beside
it: the querier (who asks: a player, a projectile), the hook called when a
query hits a marker, the cube-props provider (every cube the query touches,
then the outside cube; in each cube the static model props and the markers'
models or custom hits), and two marker searches along a sweep and around a
set of spheres. Shape: one state struct `Collision<W>` (S6 of the
interface), free functions generic over the world, the providers an enum
(T22) dispatched by `match`.

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_800C6920` | – | C2 | none | 100 when nothing is hit | none | any | – | – |
| C2 | `func_800C696C` | – | C3 | none | – | none | any | – | the normal of the hit |
| C3 | `func_800C6A7C`, `func_800C6B78`, `func_800C6C94` [D] | r `providers`; w `hit_owner` (cleared first, set on each hit) | per provider: g1 `map_segment_hit`/`map_sweep_hit`/`map_sphere_hit` and `map_hit_model`, or C10's three | none | – | none | any | `providers` from the registry's entries (function addresses → variants) | – |
| C4 | `func_800C69FC` | r `hit_owner` | – | none | – | none | – | – | – |
| C5 | `func_800C6A28`, `func_800C6A08` [D] | w `providers` (append) | – | none | – | none | the two providers of the game | the entries' four words → the variant; an unknown address: the adapter fails | – |
| C6 | `func_800C6A60` | – | – | none | – | none | – | – | – |
| C7 | `func_800C6A68` | w `providers` (emptied), `hit_owner` | – | none | – | none | – | – | – |
| C8 | `func_800CB840`, `func_800CB854`, `func_800CB870` | rw `querier` | – | none | mode as stored (O2) | none | any | – | – |
| C9 | `func_800CD230` | w `query_margin` | – | none | – | none | any | – | – |
| C10 | `func_800CD23C`, `func_800CD3A8`, `func_800CD544` | r `query_margin` | g1 `cube_range`, `cube_at_coordinates`, `outside_cube`; C11 | none | – | none | any | – | the `y - 1` of the range (internal) |
| C11 | `func_800EA628`, `func_800EAA2C`, `func_800EADFC` | r props, markers, actors, `querier`, `on_marker_hit`; w prop flag `solid` (segment only), carry slot (C11's call of `physics::carry_contact`) | `prop_asset_id`, the asset cache (`touch`/`get`/`end_use`), `collision_section`, `model_vertices`, `vertex_extent`, `sphere_may_touch_segment`, g1 `model_*_hit`, custom hits, C12, `measure_model`, `acquire_resources`, `cached_model_of`, `vertices_for`, `end_model_use`, `model_of`, the hit hook | none | – | none | a cube of the grid | – | – |
| C12 | `func_800EB350` [D] | r actor position, scale, metric | `measure_model`, `sphere_may_touch_segment` | none | – | none | – | – | – |
| C13 | `func_800CD6B4` | w marker `struck_part` on a custom hit | the hit test, `marker_bounds` | none | – | none | `count >= 0` | – | – |
| C14 | `func_800CD820` | r `querier`, props, markers, actors | g1 `cubes_around_and_outside`, `custom_hit_bounds`, handlers' `accepts_hit`, C13 | **the conversion of length / (2 radius) to an integer** (before any store) | – | none | radius may be 0 (the callers pass 38 to 80) | – | – |
| C15 | `func_800CDBA8` | r as C14; w `marker_hits`, marker `struck_part` | as C14 | none | – | **the 33rd hit writes beside the block: panic (G, glitch candidate)** | `count >= 1` (the one caller passes the player's spheres) | – | – |
| C16 | `func_800CDFA8` | r `marker_hits` | – | none | – | none | an index below the last count | – | the caller's u8 gets a 32-bit store (O8, see §7) |
| C17 | `func_800EA600`, `func_800EA614` | w `on_marker_hit` | – | none | – | none | – | hook address → hook value (the adapter's table) | – |

**Exceptions.** None to O6 or O7: every query returns its hit and writes
the caller's `to` / `normal` through `&mut` because the callee's
interface (g1's model queries, the providers) does (O6's "pointer passed on
to a stub": C3, C10, C11). C14's stop point lies before any store (O9:
stopping input in §9, no exception needed).

**G rows (DEVIATIONS).** G1: C15 beyond 32 hits panics ("collision:
more than 32 marker hits"), a glitch candidate (the player's spheres
against a crowd). G2: C11's sweep hands the hit hook a model prop's head
read as a marker: reproduced (Q-4b2-1, P1-23: defined but wrong
behaviour; the three hooks of the game only store the word). G3: C11's segment in querier mode 1 with an
asker outside 0..7 indexes the carry slots out of range: panic
("collision: carry slot beyond the eight players"), not reachable by the
game (the player's physics passes its slot).

## 3. State (ids T)

| Id | Original | Rust | Rule |
|---|---|---|---|
| T1 | `D_8012AA40` (entries, end) | `Collision::providers: Vec<CollisionProvider>` | interface S6 (fixed); R-4.11: a ninth registration panics |
| T2 | `D_8012AAC4` | `Collision::hit_owner: Option<AssetRef>` | interface S6; O4 (one test, non-NULL) |
| T3 | `D_8012AE70`, `D_8012AE74` | `Collision::querier: CollisionQuerier` | interface T21 |
| T4 | `D_80132DD0`, `D_80132DD4` | `Collision::on_marker_hit` | interface S6, hook type Q-4b2-1 |
| T5 | `D_8012B010` | `Collision::query_margin: f32` | new field; set by `gc/cubeDll` |
| T6 | `D_8012AF70`, `D_8012AFF0` (alias, +0x80) | `Collision::marker_hits: MarkerHits` | new field; O8: `D_8012AFF0` is `spheres` |
| T7 | `D_801259A0` | `Collision::bound_factors: BoundFactors` | ROM content (D-18; Q-4b2-6) |

```rust
//! `bt_game::subsystems::collision` (plan `collision.md`).
use bt_core::math::vec3::{IntVec3, Vec3};

use crate::iface::types::{Asker, CollisionProvider, CollisionQuerier};
use crate::standins2::*;

/// S6 [fixed: the interface's four fields; the rest new]. `D_8012AA40` and
/// the module's other words.
pub struct Collision<W> {
    /// T1.
    pub providers: Vec<CollisionProvider>,
    /// T2.
    pub hit_owner: Option<AssetRef>,
    /// T3.
    pub querier: CollisionQuerier,
    /// T4: the hook and its argument.
    pub on_marker_hit: Option<(MarkerHitHook<W>, i32)>,
    /// T5: added to every cube-props query's reach.
    pub query_margin: f32,
    /// T6.
    pub marker_hits: MarkerHits,
    /// T7.
    pub bound_factors: BoundFactors,
    /// `collision_resolve.md` T1 (`D_801357C0`).
    pub slide_side: f32,
    /// `collision_resolve.md` T2 (`D_8011A930`, ROM content).
    pub surface_kinds: crate::collision_resolve::SurfaceKinds,
    /// `collision_volumes.md` T1 (`D_80127EE0`).
    pub last_hit_sphere: i16,
}
```

## 4. Types (ids T)

```rust
/// T8 [fixed, Q-4b2-1 (a), P1-23]. Called when a query hits a marker:
/// the target (a marker, or a model prop's head read as one: G2) and the
/// argument registered with it.
pub type MarkerHitHook<W> = fn(&mut W, Option<MarkerId>, i32);

/// T9 [fixed; R-4.11: 32 places, the original does not check]. The result
/// list of `markers_hit_by_spheres` (`D_8012AF70`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MarkerHits {
    /// +0x00: the markers hit.
    pub markers: [Option<MarkerId>; MarkerHits::ROOM],
    /// +0x80 (`D_8012AFF0`): the index of the sphere that hit each.
    pub spheres: [u8; MarkerHits::ROOM],
}
impl MarkerHits {
    pub const ROOM: usize = 32;
}

/// T10 [fixed: ROM content, Q-4b2-6]. The two factors of `D_801259A0`:
/// the sweep's reach (`sweep`) and the sphere set's reach (`spheres`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoundFactors {
    pub sweep: f32,
    pub spheres: f32,
}

/// T11 [preferred]. Querier modes the module tests or the game stores
/// (T21's `mode`, O2: an open set, the setter stores any value).
impl CollisionQuerier {
    /// The player's physics; `asker` is `Asker::Player(slot)`.
    pub const PLAYER: i16 = 1;
}
```

T21's `asker` is the enum `Asker { None, Player(PlayerSlot),
Actor(ActorIndex) }` of the interface (Q-4b2-3 (b), P2-37): mode 1 holds
`Player`, modes 3 to 7 (egg, stinger, ping, torpedo, egg splode) hold
`Actor`, the cleared querier `None`. The adapter maps the original's word
by the mode (the slot in mode 1, the actor's address otherwise, O14).

`CollisionProvider` (T22), `CollisionQuerier` (T21), `Asker`, `SurfaceFlags`,
`TriangleHit`, `PlacedModel`, `CubeRef` exist (interface, group 1); no
type here duplicates one (grepped the interface, the g1 plans and
`mapping/types.toml` for `MarkerHits`, `BoundFactors`, `MarkerHitHook`).

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_800C6920` | `floor_height_or_default` | ported | C1 | fixed |
| F2 | `func_800C696C` | `floor_height_between` (`CollisionWorld`) | ported | C2 | fixed |
| F3 | `func_800C6A7C` | `segment_hit` (`CollisionWorld`) | ported | C3 | fixed |
| F4 | `func_800C6B78` | `sweep_hit` | ported | C3 | fixed |
| F5 | `func_800C6C94` [D] | `sphere_hit` (`CollisionWorld`) | ported | C3 | fixed (centre: Q-4b2-2) |
| F6 | – | `provider_segment_hit`, `provider_sweep_hit`, `provider_sphere_hit`, `provider_owner` | helpers (the dispatch of one provider) | C3 | preferred |
| F7 | `func_800C69FC` | `hit_owner` | ported | C4 | fixed |
| F8 | `func_800C6A28`, `func_800C6A08` [D] | `register_provider` (`CollisionWorld`) | merged: the variant carries the owner getter (`CubeProps` has none) | C5 | fixed |
| F9 | `func_800C6A60` | `init_collision` | ported (does nothing) | C6 | fixed |
| F10 | `func_800C6A68` | `reset_providers` | ported | C7 | fixed |
| F11 | `func_800CB840` | `set_querier` | ported | C8 | fixed |
| F12 | `func_800CB854` | `querier` | ported, O6: the out-parameter becomes the returned pair | C8 | fixed |
| F13 | `func_800CB870` | `clear_querier` | ported | C8 | fixed |
| F14 | – | `source_bit` | helper (C14, C15) | – | preferred |
| F15 | `func_800CD230` | `set_query_margin` | ported | C9 | fixed |
| F16 | `func_800CD23C` | `cube_props_segment_hit` | ported | C10 | fixed |
| F17 | `func_800CD3A8` | `cube_props_sweep_hit` | ported | C10 | fixed |
| F18 | `func_800CD544` | `cube_props_sphere_hit` | ported | C10 | fixed |
| F19 | – | `query_cubes` | helper: the range of F16 to F18, one lower in y | C10 | preferred |
| F20 | `func_800EA628` | `cube_segment_hit` | split: F21, F22 | C11 | fixed |
| F21 | – | `static_prop_segment_hit`, `static_prop_sweep_hit`, `static_prop_sphere_hit` | helpers: a model prop | C11 | preferred |
| F22 | – | `marker_segment_hit`, `marker_sweep_hit`, `marker_sphere_hit` | helpers: a marker's prop | C11 | preferred |
| F23 | `func_800EAA2C` | `cube_sweep_hit` | split: F21, F22 | C11 | fixed |
| F24 | `func_800EADFC` | `cube_sphere_hit` | split: F21, F22 | C11 | fixed |
| F25 | – | `static_prop_pose` | helper (three copies) | C11 | preferred |
| F26 | `func_800EB350` [D] | `misses_bounds` | ported | C12 | fixed |
| F27 | `func_800CD6B4` | `sphere_path_hits_marker` | ported | C13 | fixed |
| F28 | `func_800CD820` | `first_marker_on_sweep` | split: F29, F30, F31 | C14 | fixed |
| F29 | – | `sweep_spheres` | helper: count, stride, first centre | C14 | preferred |
| F30 | – | `marker_candidate` | helper (C14, C15: the prop and actor tests) | C14, C15 | preferred |
| F31 | – | `handlers_accept` | helper (C14, C15: the handler's `accepts_hit`) | C14, C15 | preferred |
| F32 | `func_800CDBA8` | `markers_hit_by_spheres` | split: F30, F31, F33 | C15 | fixed |
| F33 | – | `spheres_bound` | helper: the centre and radius of the set | C15 | preferred |
| F34 | `func_800CDFA8` | `marker_hit` | ported, O6: returns the pair | C16 | fixed |
| F35 | `func_800EA600`, `func_800EA614` | `set_marker_hit_hook`, `clear_marker_hit_hook` | ported | C17 | fixed |

Counts: 27 originals (`func_800C6A28` included, which the extractor's
list missed); planned 26 (as Rust items), merged 1 (`func_800C6A08`
into `register_provider`), split 5, deferred 0, dropped 0.

**R-up on `CollisionWorld` for the cube grid's set-up** (P4-05:
Q-4dL7-48). L7's `cube_grid` sets the margin and registers the cube
props' provider in one call, as the answer has it:
`CollisionWorld::register_collision_providers(&mut self, cell_size: f32)`
runs F15 `set_query_margin(cell_size)` (`func_800CD230`) and then F8 with
`CollisionProvider::CubeProps` (`func_800C6A08`), whose three queries are
F16 to F18 (`func_800CD23C`, `func_800CD3A8`, `func_800CD544`).
`CollisionWorld::set_query_margin(&mut self, margin: f32)` stays for F15's
own callers.

```rust
/// The world this module needs (F, preferred: one bound for the module).
pub trait CollisionEnv:
    CollisionState + ActorWorld + HandlerWorld + FrameworkCalls + ModelCacheCalls + GridCalls + GeometryWorld + PhysicsCarry
{
}

pub use crate::iface::traits::CollisionState; // interface F6, unchanged

/// `physics::carry_contact` (`func_800EA400`, unit `physics.md`), reached
/// directly (same core, another module: R-reach's service trait,
/// `PhysicsWorld`, gets the method by R-up).
pub trait PhysicsCarry {
    fn carry_contact(&mut self, player: PlayerSlot, carrier: MarkerId, contact: &Vec3, triangle: Option<TriangleHit>);
}

/// F1. The floor's height between `above` and `below` the position (both
/// added to y); 100 when nothing is hit. No caller in the core (wave 5's kinds).
pub fn floor_height_or_default<W: CollisionEnv>(world: &mut W, position: &Vec3, above: f32, below: f32, skip: SurfaceFlags) -> f32 { todo!() }
/// F2. The height of the first hit of the vertical segment.
pub fn floor_height_between<W: CollisionEnv>(world: &mut W, position: &Vec3, above: f32, below: f32, skip: SurfaceFlags) -> Option<f32> { todo!() }
/// F3. Every provider's segment query in the order of registration, each
/// with the `to` the one before left; the last hit; its owner kept.
pub fn segment_hit<W: CollisionEnv>(world: &mut W, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }
/// F4. As F3 with the providers' sweep (`steps` sub-steps of the sphere).
pub fn sweep_hit<W: CollisionEnv>(world: &mut W, from: &Vec3, to: &mut Vec3, radius: f32, normal: &mut Vec3, steps: i32, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }
/// F5. As F3 with the providers' sphere query; the model queries may move
/// the centre (Q-4b2-2).
pub fn sphere_hit<W: CollisionEnv>(world: &mut W, centre: &mut Vec3, radius: f32, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }
/// F6.
fn provider_segment_hit<W: CollisionEnv>(world: &mut W, provider: CollisionProvider, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }
fn provider_sweep_hit<W: CollisionEnv>(world: &mut W, provider: CollisionProvider, from: &Vec3, to: &mut Vec3, radius: f32, normal: &mut Vec3, steps: i32, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }
fn provider_sphere_hit<W: CollisionEnv>(world: &mut W, provider: CollisionProvider, centre: &mut Vec3, radius: f32, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }
/// F6. The map's `map_hit_model`; `None` for the cube props (no getter).
fn provider_owner<W: CollisionEnv>(world: &mut W, provider: CollisionProvider) -> Option<AssetRef> { todo!() }
/// F7. The owner of the last query's last hit.
pub fn hit_owner<W: CollisionEnv>(world: &W) -> Option<AssetRef> { todo!() }
/// F8. Appends a provider; a ninth panics (R-4.11).
pub fn register_provider<W: CollisionEnv>(world: &mut W, provider: CollisionProvider) { todo!() }
/// F9. Does nothing (`gs/worldDll` calls it at set-up).
pub fn init_collision<W: CollisionEnv>(world: &mut W) { todo!() }
/// F10. No providers, no owner.
pub fn reset_providers<W: CollisionEnv>(world: &mut W) { todo!() }
/// F11.
pub fn set_querier<W: CollisionEnv>(world: &mut W, mode: i16, asker: Asker) { todo!() }
/// F12. The mode and the asker.
pub fn querier<W: CollisionEnv>(world: &W) -> CollisionQuerier { todo!() }
/// F13.
pub fn clear_querier<W: CollisionEnv>(world: &mut W) { todo!() }
/// F14. The bit of the querier's mode in an actor's ignored hit sources: the
/// shift is taken modulo 32 as the original's (bit `mode - 1`; 0 for mode 0).
fn source_bit(mode: i16) -> u32 { todo!() }
/// F15.
pub fn set_query_margin<W: CollisionEnv>(world: &mut W, margin: f32) { todo!() }
/// F16. The segment against the props of every cube it reaches (z, y, x
/// outermost first), then the outside cube; the last hit.
pub fn cube_props_segment_hit<W: CollisionEnv>(world: &mut W, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }
/// F17. As F16 for the sweep (x, y, z outermost first; reach plus radius).
pub fn cube_props_sweep_hit<W: CollisionEnv>(world: &mut W, from: &Vec3, to: &mut Vec3, radius: f32, normal: &mut Vec3, steps: i32, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }
/// F18. As F17 for the sphere.
pub fn cube_props_sphere_hit<W: CollisionEnv>(world: &mut W, centre: &mut Vec3, radius: f32, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }
/// F19. The cube range of the query with the margin, its lower y one less.
fn query_cubes<W: CollisionEnv>(world: &mut W, from: &Vec3, to: &Vec3, reach: f32) -> (IntVec3, IntVec3) { todo!() }
/// F20. The segment against one cube's enabled props.
pub fn cube_segment_hit<W: CollisionEnv>(world: &mut W, cube: CubeRef, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }
/// F21. A model prop (`is_model`): its asset (in querier mode 1 also an
/// asset not yet touched this frame), `solid` set when it has collision, the
/// bounding test, the model query, the asset's use ended.
fn static_prop_segment_hit<W: CollisionEnv>(world: &mut W, prop: CubePropRef, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }
/// F21. Without the bounding test and the mode-1 fallback; the hit hook on a hit (G2).
fn static_prop_sweep_hit<W: CollisionEnv>(world: &mut W, prop: CubePropRef, from: &Vec3, to: &mut Vec3, radius: f32, normal: &mut Vec3, steps: i32, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }
/// F21. As the sweep, without the hook and without ending the asset's use.
fn static_prop_sphere_hit<W: CollisionEnv>(world: &mut W, prop: CubePropRef, centre: &mut Vec3, radius: f32, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }
/// F22. A marker's prop (`solid`, the marker has an actor): its custom
/// segment hook if the table has one; else (not `pending_delete`, the
/// bounds met) the model query, the hit hook, in mode 1 the model's hit
/// set-up and the carry contact.
fn marker_segment_hit<W: CollisionEnv>(world: &mut W, marker: MarkerId, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }
/// F22. `pending_delete` first, then the custom hook, else the radius test and the model query.
fn marker_sweep_hit<W: CollisionEnv>(world: &mut W, marker: MarkerId, from: &Vec3, to: &mut Vec3, radius: f32, normal: &mut Vec3, steps: i32, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }
/// F22. As the sweep with the sphere query.
fn marker_sphere_hit<W: CollisionEnv>(world: &mut W, marker: MarkerId, centre: &mut Vec3, radius: f32, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }
/// F23.
pub fn cube_sweep_hit<W: CollisionEnv>(world: &mut W, cube: CubeRef, from: &Vec3, to: &mut Vec3, radius: f32, normal: &mut Vec3, steps: i32, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }
/// F24.
pub fn cube_sphere_hit<W: CollisionEnv>(world: &mut W, cube: CubeRef, centre: &mut Vec3, radius: f32, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }
/// F25. A model prop's position, rotation (0, yaw·2, pitch·2) and scale (percent·0.01).
fn static_prop_pose<W: CollisionEnv>(world: &W, prop: CubePropRef) -> (Vec3, Vec3, f32) { todo!() }
/// F26. Whether the segment misses the actor's bounding sphere (the metric
/// measured first; reach 1.1 times metric times scale).
fn misses_bounds<W: CollisionEnv>(world: &mut W, actor: ActorIndex, from: &Vec3, to: &Vec3) -> bool { todo!() }
/// F27. Whether a sphere moved `count` times by `step` hits the marker: its
/// custom hit test (the answer stored as `struck_part`) or its bounds.
pub fn sphere_path_hits_marker<W: CollisionEnv>(world: &mut W, marker: MarkerId, start: &Vec3, radius: f32, step: &Vec3, count: i32) -> bool { todo!() }
/// F28. The marker nearest the sweep's first sphere among those the sweep
/// of spheres of `radius` hits (the asker excluded).
pub fn first_marker_on_sweep<W: CollisionEnv>(world: &mut W, asker: MarkerId, from: &Vec3, to: &Vec3, radius: f32) -> Option<MarkerId> { todo!() }
/// F29. The number of spheres (stop point C14), the step between them and the first centre.
fn sweep_spheres<W: CollisionEnv>(world: &mut W, asker: MarkerId, from: &Vec3, to: &Vec3, radius: f32) -> (i32, Vec3, Vec3) { todo!() }
/// F30. The prop's marker if it may be hit: an enabled marker prop, a
/// collidable marker with a model and an actor, not the asker, the actor not
/// `pending_delete` and not ignoring the source.
fn marker_candidate<W: CollisionEnv>(world: &mut W, prop: CubePropRef, asker: MarkerId, source: u32) -> Option<(MarkerId, ActorIndex)> { todo!() }
/// F31. The candidate's `accepts_hit` handler, if it has one.
fn handlers_accept<W: CollisionEnv>(world: &mut W, candidate: MarkerId, asker: MarkerId) -> bool { todo!() }
/// F32. Every marker one of the spheres hits, at most one entry per marker
/// (the first sphere that hits it), into `marker_hits`; the number found.
pub fn markers_hit_by_spheres<W: CollisionEnv>(world: &mut W, asker: MarkerId, centres: &[Vec3], radii: &[f32]) -> usize { todo!() }
/// F33. The mean centre and the reach (largest radius plus distance, times the factor).
fn spheres_bound<W: CollisionEnv>(world: &W, centres: &[Vec3], radii: &[f32]) -> (Vec3, f32) { todo!() }
/// F34. The entry `index` of the last search: the marker and its sphere.
pub fn marker_hit<W: CollisionEnv>(world: &W, index: usize) -> (Option<MarkerId>, u8) { todo!() }
/// F35.
pub fn set_marker_hit_hook<W: CollisionEnv>(world: &mut W, hook: Option<MarkerHitHook<W>>, argument: i32) { todo!() }
pub fn clear_marker_hit_hook<W: CollisionEnv>(world: &mut W) { todo!() }
```

`CollisionWorld` (interface F25) is implemented by the world through these
functions; `sweep_hit` is added to it by R-up (`world::spatial` group 1 and
4c call `func_800C6B78`).

## 6. The cut

One file `subsystems/collision.rs` for the registry, the querier and the
hook (F1 to F14, F35); `subsystems/collision/cube_props.rs` for F15 to F34.
Long functions: `func_800EA628` (101 lines), `func_800EAA2C` (86),
`func_800EADFC` (79) become a loop over the cube's props with F21 and F22;
`func_800CD820` (83) and `func_800CDBA8` (85) share F30 and F31 (O7: both
only read). Repeated blocks: the prop pose (F25, three copies, no store);
the cube range (F19, three copies); the source bit (F14, two copies).

## 7. Idioms

- The two sources masks of C14 and C15 are written with different shifts
  in the C (by `mode + 31` and by `mode - 1`); the shift amount is taken
  modulo 32, so they are equal: one helper F14 (Rust's `<<` would panic).
- F16 walks z outermost, F17 and F18 x outermost: the order of the stub
  calls differs and is kept.
- The marker prop's custom hooks are read from the marker's custom-hit
  table, not its handlers (the C names the field "get_handlers").
- F34: the original stores the sphere index as a word through a byte
  pointer (O8: the caller's three bytes after it are zeroed); the caller
  (`core2/1E67DA0.c`) is told by the returned pair and owns its locals.
- F26's [D]: the K&R call passes the segment to `func_80103328`, which
  takes one argument; the port passes the actor only.

## 8. Names (ids N)

| Id | Name | Original |
|---|---|---|
| N1 | provider | an entry of `D_8012AA40` |
| N2 | hit owner | `D_8012AAC4` |
| N3 | querier, asker, mode | `D_8012AE70` |
| N4 | query margin | `D_8012B010` |
| N5 | marker hit hook | `D_80132DD0` first two words |
| N6 | marker hits | `D_8012AF70` |
| N7 | bound factors | `D_801259A0` |
| N8 | `struck_part` | marker +0x18 bits 4..1 (Q-4b2-7) |
| N9 | `hit_test_selector` | marker +0x1A bits 4..1 (Q-4b2-7) |
| N10 | source bit | the attack mask of C14, C15 |

## 9. For the specification and the adapter

- State words: `D_8012AA40` (entries of 16 bytes: the four addresses map to
  `Map` or `CubeProps`), `D_8012AAC4`, `D_8012AE70` (mode s16, asker word),
  `D_80132DD0` (hook address and argument), `D_8012B010`, `D_8012AF70`.
- Thresholds: F26 and F21's bounding test (`sphere_may_touch_segment` at the
  radius: the specification hits the segment tangent to the sphere); F22's
  radius test (`metric·scale <= distance - radius`: equality is a miss);
  F27 and F32 (`distance² < (r1 + r2)²`: equality is a miss); F28's
  `closest < distance` (equal distances keep the first). Specials: radius 0.
- C14's stopping input: `radius` 0 with `from == to` (0/0), or a length
  whose quotient exceeds the integer range.
- Stubs in order (C11, a marker hit in mode 1): the model query, the hit
  hook, `model_of`, `carry_contact`, `end_model_use`.
- Unit tests only: G1 (33 hits) and G3.

## 10. Considered and rejected

- A `Vec<Box<dyn Provider>>`: the interface fixes the enum (T22).
- Returning the hit owner with the hit: the state word is read later by
  `func_800C69FC` (callers outside the query).
- Merging the three per-cube queries into one with a closure: the three
  differ in the order of `pending_delete` and the custom hook, and in the
  hook and the asset's end of use (C11).
- `MarkerHits` as a `Vec`: the original's 32 places and the panic beyond (R-4.11).

## 11. Open questions (group-wide)

- **Q-4b2-1 (against the interface, S6/T4).** The hit hook's target. The
  sweep's static-prop path calls the hook with the model prop's head word
  as if it were a marker (`func_800EAA2C`); the three hooks of the game
  (`func_80109FB8`, `su/eggmove` 0, the player's mover) only store it.
  Options: (a) `fn(&mut W, Option<MarkerId>, i32)` and the head read as a
  marker (as 4a's `set_target_of` takes `Option<MarkerId>`); (b) an enum
  `HitTarget { Marker(MarkerId), PropHead(u32) }`. Recommended (a), G2.
  Assumed (a). Blocks T4, T8, F21, F22.
  **Answered (2026-11-18, P1-23):** (a): the hook takes `Option<MarkerId>`
  and the head read as a marker is reproduced as G2 (defined but wrong
  behaviour of the original).
- **Q-4b2-2 (against the interface, F25).** `sphere_hit`'s centre is
  `&Vec3`, but the cube-props provider passes it to g1's
  `model_sphere_hit`, which writes it (`centre: &mut Vec3`). Options:
  (a) `&mut Vec3` in `sphere_hit` and the providers; (b) a copy per
  provider (changes what the next provider sees). Recommended (a).
  Assumed (a). Blocks F5, F18, F24.
  **Answered (2026-11-18, P2-25):** (a): `centre: &mut Vec3` along the
  chain (`CollisionWorld::sphere_hit` in the interface's F25, the
  providers, F5, F18, F24).
- **Q-4b2-3 (against the interface, T21).** The querier's asker is the
  player's slot in mode 1 and an actor's address in modes 3 to 7 (egg,
  stinger, ping, torpedo, egg splode; read by four kinds). Options: (a)
  `asker: i32`, the kinds store their actor index; (b) an enum `Asker {
  None, Player(PlayerSlot), Actor(ActorIndex) }`. Recommended (b) when wave
  5 plans the kinds. Assumed (a).
  **Answered (2026-11-18, P2-37):** (b) now, against the planner's timing:
  T21's `asker` is `Asker { None, Player(PlayerSlot), Actor(ActorIndex) }`
  (interface T21, §4 above, F11).
- **Q-4b2-4 (demand on 4a group 3).** The custom-hit table's first three
  words are a segment, a sweep and a sphere hook (read by C11); the one
  table of the game holds zeros. `CustomHits<W>` gets the three
  `Option` hooks (standins2 shows the forms). Recommended: add them.
  **Answered (2026-11-18, P4-01):** 4a group 3 adds the three optional
  hooks (segment, sweep, sphere) to `CustomHits<W>` in the forms of
  standins2 (`4a/g3/damage_targets.md`).
- **Q-4b2-5 (against the interface, F25 and R-up).** `sweep_hit`
  (`func_800C6B78`) is called by group 1's units and by 4c; it is not in
  `CollisionWorld`. Recommended: add it by R-up. Assumed.
  **Answered (2026-11-18, P2-26):** added to `CollisionWorld` by R-up
  (the interface's F25).
- **Q-4b2-6 (R-1.10a).** `D_801259A0` is a .rodata object declared as
  data (two factors and padding). Options: (a) ROM content, a field of
  the module (D-18); (b) code constants. Recommended (a). Assumed (a).
  **Settled (2026-11-18, P3-23):** covered by §E's answer to Q-4b1-18: a
  declared data object is ROM content, a field of the module (D-18); (a)
  holds (T7, T10).
- **Q-4b2-7 (names, demand on stage F's owner).** Marker +0x18 bits 4..1
  (`struck_part`: written with the custom hit test's answer) and +0x1A
  bits 4..1 (`hit_test_selector`: handed to the hit test) have no name.
  Recommended: the two views on `Marker::flags` and `Marker::actor_slot`.
  **Answered (2026-11-18, P4-02):** stage F's tail adds the views
  `struck_part` and `hit_test_selector` to `MarkerPacked` (a code item of
  the porting session, `APPLY_A.md` §5.2); this unit uses the two names
  (N8, N9) meanwhile.
- **Q-4b2-8 and Q-4b2-9**: see `physics.md` (the attachment block) and
  `collision_resolve.md` (the mover state's hook argument), which they
  concern beside this unit. **Answered (2026-11-18, P1-22, P2-38):** in
  those plans (G6 panics as a glitch candidate; `hook_argument` holds
  the player's slot).
- **Index of the units' questions.** `collision_resolve.md`: Q-4b2-9 to
  Q-4b2-12; `collision_volumes.md`: Q-4b2-13 to Q-4b2-15; `physics.md`:
  Q-4b2-8, Q-4b2-16, Q-4b2-17; `physics_steps.md`: Q-4b2-18 to
  Q-4b2-23 (18, 19 and 21 against 5b-1); `paths.md`: Q-4b2-24 to
  Q-4b2-28; `timers.md`: Q-4b2-29, Q-4b2-30.

## 12. Checks

- [x] The C of all 27 functions read in full; each appears once in §5.
- [x] Contract complete; stop point C14; wraps none but G1 (checked: no
      other conversion, shift by a variable (F14) or division by an int).
- [x] Thresholds with specials (§9); no random context.
- [x] Pointers into tables: the providers (T22), the custom-hit table (4a's
      `CustomHitsRef`, O14), `D_8012AFF0` named as alias (O8).
- [x] Closed sets and sentinels: T21 mode O2; `hit_owner` O4; marker model
      0/0xFFFF stays stage F's.
- [x] `&mut` outputs: O6's callee rule (C3, C10, C11); no stop-point exception.
- [x] No duplicate type (grepped the interface, g1's crate, 4a's plans).
- [x] One representation per concept.
- [x] Long functions have helpers; at most seven parameters but for the
      sweeps (eight: the interface's sweep form, kept).
- [x] Repeated blocks: F19, F25, F14, F30, F31.
- [x] No placeholder name.
- [x] Initialised data: T7 as ROM content, no values.
- [x] No body, formula or quoted C.
- [x] Ids and fixed/preferred; rejected forms listed.
- [x] Questions have options and a recommendation.
- [x] Declarations compile (`cargo check`, see the final note of the group).
