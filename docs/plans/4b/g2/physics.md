# Plan: bt_game::subsystems::physics, carrying and pushing (from core2/1EB2130.c, the carry part of 1EC3810.c, the push-outs of 1EE5DF0.c; decomp FORK HEAD)

Group-wide questions: `collision.md` §11. The move steps of the same
module: `physics_steps.md`.

## 1. Summary

Moving meshes carry players: a collision query that hits an actor's
model for a player records the contact (carry slot per player); before
the actors move, each contact becomes a point held on the touched
triangle (a surface attachment, barycentric weights in a block of four
per actor); after they move, the point is rebuilt from the moved
triangle and the player is moved there. Beside it: the pool of
attachment blocks, and the pushes of the players out of an actor's
cylinder or sphere. Shape: the state struct `Physics` (S7), free
functions generic over the world.

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_800D8870`, `func_800D8898` | w `attachments` | `FreeListPool` | none | – | none | – | the pool from `D_8012C020` | – |
| C2 | `func_800D88F8`, `func_800D8954` [D] | rw `attachments` | – | none | – | none | an id of the pool | – | the records' other fields in a new block |
| C3 | `func_800D8988` [D] | r `attachments` | – | none | – | **a slot of 4 to 7 addresses the next block: panic (G6, glitch candidate)** | slot 0 to 7 (the carry's player index) | – | – |
| C4 | `func_800D89C8` | rw the record (`active` cleared first) ; rw matrix stack | bt_core matrix stack | inside the matrix stack's rotation, after the store of `active` | – | as C3 | the pivot is always null (two callers, a literal) | – | – |
| C5 | `func_800D8B80` | w the record (point, vertices, then weights and `active`); rw matrix stack | as C4 | as C4, after the store of the point and the vertices | – | as C3 | as C4 | – | – |
| C6 | `func_800D8F40` | – | – | none | – | none | – | – | moved (Q-4b2-16) |
| C7 | `func_800EA370`, `func_800EA3A0` | w `carry` (all eight) | – | none | – | none | – | – | – |
| C8 | `func_800EA390`, `func_800EA398` | – | – | none | – | none | – | – | – |
| C9 | `func_800EA400` | w `carry[player]` | – | none | – | **a player beyond 7: panic (G3 of `collision.md`)** | – | – | – |
| C10 | `func_800EA45C` | r `carry`; w attachment records | `actor_of_marker`, 4c `player_position_of` (unused answer), `vertices_of`, C5 | as C5 | – | none | – | – | the unused position |
| C11 | `func_800EA51C` | rw `carry` (carrier cleared) | `actor_of_marker`, `player_position_of`, `vertices_of`, C4, 4c `move_to` | as C4 | – | none | – | – | – |
| C12 | `func_8010C788`, `func_8010C820`, `func_8010C878`, `func_8010C908` [D], `func_8010C93C` | r actor's model bounds, scale, radius | 4c `main_player`, `party_mode`, `slot_of_transformation`, `push_out_of_cylinder`; `collision_scale` | none | – | none | C820's two `int` arguments become floats (no stop) | – | – |
| C13 | `func_8010C964`, `func_8010D690`, `func_8010D6E0` | r actor | 4a `sphere_centre`, `collision_scale`; 4c `push_main_player_out_of_sphere`, `is_present`, `can_be_interrupted`, `push_out_of_sphere`; 4a `ignored_hit_sources_among` | none | – | none | – | – | – |

**Exceptions.** O6: C4 returns the rebuilt point (`Option<Vec3>`); the
record is state and written in place (C4, C5). O7: C5 writes the point,
then the vertex indices, then (after the stop point of the matrix
stack's rotation) the weights and `active`; the porter keeps that order
(O9: the stopping input is a carrier whose rotation is not finite; §9).
O8: C11 hands `func_800D89C8` the same buffer as the player's position
and the output; the port reads the position before it returns the new
one.

**G rows.** G6: a carry slot of 4 to 7 indexes past the block of four
(slot 4 is the next block's slot 0, or beyond the pool): panic
("physics: attachment slot beyond the block of four"), a glitch
candidate (Q-4b2-8, P1-22). The DEVIATIONS row states the traced domain
(`CASE_CHECKS_W4.md` Q-4b2-8): the slot is the player's roster slot
(game state, not ROM), filled from 0 by the roster's allocators; four
players at once occur (multiplayer, slots 0 to 3), five at once are not
shown by the C (reachability unsettled; a runner trace of the highest
occupied slot over the split, Mumbo and Clockwork hand-overs would
settle it). G7: a carrier without a vertex buffer or without
an attachment block reads at address 0 on the console: panic ("physics:
carrier without vertices", "physics: carrier without an attachment
block"), glitch candidates.

## 3. State (ids T)

| Id | Original | Rust | Rule |
|---|---|---|---|
| T1 | `D_80132DD8` (eight of 0x14) | `Physics::carry: [CarrySlot; 8]` | interface S7, T24 |
| T2 | `D_8012C020` | `Physics::attachments: Option<FreeListPool<[SurfaceAttachment; 4]>>` | interface S7, T23 |
| T3 | `D_8012C030` | none here: `combat::hit_table` (Q-4b2-16) | D-18 |
| T6 | the L9 leaves' state (`bounce`, `deflect`) | `Physics::bounce: BounceSpawner`, `Physics::deflect: KeepOut` | R-field (P4-05: Q-4dL9-16, Q-4dL9-19); reached through `PhysicsState` |

```rust
//! `bt_game::subsystems::physics`, carrying and pushing (plan `physics.md`).
use bt_core::collections::FreeListPool;
use bt_core::math::matrix_stack::MatrixStack;
use bt_core::math::vec3::Vec3;

use crate::iface::types::{CarrySlot, SurfaceAttachment};
use crate::standins2::*;

/// S7 [fixed: the interface's two fields; the move steps' state is in
/// `physics_steps.md`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Physics {
    /// T1: one per player slot.
    pub carry: [CarrySlot; 8],
    /// T2: blocks of four.
    pub attachments: Option<FreeListPool<[SurfaceAttachment; 4]>>,
    /// `physics_steps.md` T1 (`D_80136F20` to `D_80136F4F`).
    pub last_step: crate::physics_steps::LastStep,
    /// T6: L9 `bounce`'s state (its T21).
    pub bounce: BounceSpawner,
    /// T6: L9 `deflect`'s state (its T30).
    pub deflect: KeepOut,
}
```

## 4. Types (ids T)

```rust
/// T4 [preferred]. Where a carrier stands (the arguments the two
/// nine-argument functions share; the pivot is dropped, C4).
#[derive(Clone, Copy, Debug)]
pub struct CarrierPose<'a> {
    pub position: &'a Vec3,
    pub rotation: &'a Vec3,
    pub scale: f32,
}

/// T5 [fixed, R-4.11 / G6]. A record of a block: 0 to 3; the callers pass
/// a player's slot.
pub const ATTACHMENTS_PER_BLOCK: usize = 4;
```

`CarrySlot`, `SurfaceAttachment`, `SurfaceAttachmentId` are the
interface's (T23, T24, 4a); no duplicate.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_800D8870` | `init_surface_attachments` | ported | C1 | fixed |
| F2 | `func_800D8898` | `free_surface_attachments` | ported | C1 | fixed |
| F3 | `func_800D88C0` | – | dropped (defragmentation, D-20) | – | fixed |
| F4 | `func_800D88F8` | `acquire_surface_attachment` (`PhysicsWorld`) | ported | C2 | fixed |
| F5 | `func_800D8954` [D] | `release_surface_attachment` (`PhysicsWorld`) | ported | C2 | fixed |
| F6 | `func_800D8988` [D] | `attachment` | ported (a reference into the pool) | C3 | fixed |
| F7 | `func_800D89C8` | `rebuild_attached_point` | ported, O6 | C4 | fixed |
| F8 | `func_800D8B80` | `attach_point` | ported | C5 | fixed |
| F9 | – | `triangle_corners` | helper: the three vertices of the record's triangle (F7, F8) | C4, C5 | preferred |
| F10 | `func_800D8F40` | `combat::hit_table::kind_cooldowns` | moved (Q-4b2-16) | C6 | fixed |
| F11 | `func_800EA370`, `func_800EA3A0` | `clear_carry_slots` (`PhysicsWorld`) | merged (the first only calls the second) | C7 | fixed |
| F12 | `func_800EA390`, `func_800EA398` | `init_carry`, `free_carry` (`PhysicsWorld`) | ported (do nothing) | C8 | fixed |
| F13 | `func_800EA400` | `carry_contact` (R-up on `PhysicsWorld`) | ported | C9 | fixed |
| F14 | `func_800EA45C` | `record_carried_players` (`PhysicsWorld`) | ported | C10 | fixed |
| F15 | `func_800EA51C` | `move_carried_players` (`PhysicsWorld`) | ported | C11 | fixed |
| F16 | `func_8010C788` | `push_players_out_of_cylinder` | ported | C12 | fixed |
| F17 | `func_8010C820` | `push_players_out_of_actor_column` | ported | C12 | fixed |
| F18 | `func_8010C878`, `func_8010C93C` | `push_players_out_of_actor` | merged (C93C passes its arguments on) | C12 | fixed |
| F19 | `func_8010C908` [D] | `push_players_out_of_actor_scaled` | ported | C12 | fixed |
| F20 | `func_8010C964` | `push_main_player_out_of_actor_sphere` | ported | C13 | fixed |
| F21 | `func_8010D690` | `push_players_out_of_actor_sphere` | ported | C13 | fixed |
| F22 | `func_8010D6E0` | `push_players_out_of_sphere` | ported | C13 | fixed |

Counts: 24 originals; planned 20 (as Rust items), merged 2 (`func_800EA370`,
`func_8010C93C`), split 0, deferred 0, moved 1 (`func_800D8F40`),
dropped 1 (`func_800D88C0`).

```rust
pub use crate::iface::traits::PhysicsState; // interface F7

/// What this unit needs.
pub trait PhysicsEnv: PhysicsState + ActorWorld + FrameworkCalls + PlayerBodyCalls + PartyCalls + EngineWorldAdditions {}

/// F1. A pool of blocks, none to start.
pub fn init_surface_attachments<W: PhysicsEnv>(world: &mut W) { todo!() }
/// F2.
pub fn free_surface_attachments<W: PhysicsEnv>(world: &mut W) { todo!() }
/// F4. A new block, its four records inactive (the rest as the pool leaves them).
pub fn acquire_surface_attachment<W: PhysicsEnv>(world: &mut W) -> Option<SurfaceAttachmentId> { todo!() }
/// F5.
pub fn release_surface_attachment<W: PhysicsEnv>(world: &mut W, attachment: SurfaceAttachmentId) { todo!() }
/// F6. The record `slot` of the block; slots 4 to 7 panic (G6).
pub fn attachment(pool: &mut FreeListPool<[SurfaceAttachment; 4]>, attachment: SurfaceAttachmentId, slot: usize) -> &mut SurfaceAttachment { todo!() }
/// F7. If the record is active: inactive now; if `current` lies within the
/// record's tolerance of the recorded point, the point rebuilt from the
/// triangle's vertices and taken to the world by the carrier's pose.
pub fn rebuild_attached_point(stack: &mut MatrixStack, record: &mut SurfaceAttachment, pose: &CarrierPose<'_>, vertices: &bt_assets::model::VertexList, current: &Vec3) -> Option<Vec3> { todo!() }
/// F8. The point, the triangle's vertices and, unless the triangle is
/// degenerate (then inactive), the weights of the point taken into the
/// carrier's space; active.
pub fn attach_point(stack: &mut MatrixStack, record: &mut SurfaceAttachment, pose: &CarrierPose<'_>, triangle: &TriangleHit, vertices: &bt_assets::model::VertexList, point: &Vec3) { todo!() }
/// F9.
fn triangle_corners(record: &SurfaceAttachment, vertices: &bt_assets::model::VertexList) -> [Vec3; 3] { todo!() }
/// F11. Contact zero, no carrier, no triangle, in all eight slots.
pub fn clear_carry_slots<W: PhysicsEnv>(world: &mut W) { todo!() }
/// F12. Do nothing.
pub fn init_carry<W: PhysicsEnv>(world: &mut W) { todo!() }
pub fn free_carry<W: PhysicsEnv>(world: &mut W) { todo!() }
/// F13. The player's slot: the contact, the carrier and the triangle.
pub fn carry_contact<W: PhysicsEnv>(world: &mut W, player: PlayerSlot, carrier: MarkerId, contact: &Vec3, triangle: Option<TriangleHit>) { todo!() }
/// F14. For each slot with a carrier: its actor's attachment record of the
/// slot holds the contact on the triangle.
pub fn record_carried_players<W: PhysicsEnv>(world: &mut W) { todo!() }
/// F15. For each slot with a carrier: the rebuilt point, if it holds,
/// becomes the player's next position (10 lower); the carrier is cleared.
pub fn move_carried_players<W: PhysicsEnv>(world: &mut W) { todo!() }
/// F16. The main player (and the partner of transformation 0xA in party
/// mode 3, first) out of the cylinder; the radius 30 smaller.
pub fn push_players_out_of_cylinder<W: PhysicsEnv>(world: &mut W, centre: &Vec3, top: f32, bottom: f32, radius: f32) { todo!() }
/// F17. F16 at the actor's position, from `top` to 0, the radius 30 larger.
pub fn push_players_out_of_actor_column<W: PhysicsEnv>(world: &mut W, actor: ActorIndex, top: i32, radius: i32) { todo!() }
/// F18. F16 with the actor's model height and radius, scaled; nothing for a radius of 0.
pub fn push_players_out_of_actor<W: PhysicsEnv>(world: &mut W, actor: ActorIndex, centre: &Vec3, radius_scale: f32) { todo!() }
/// F19. F18 with the actor's collision scale. [D]: the scale's getter is a K&R call without arguments.
pub fn push_players_out_of_actor_scaled<W: PhysicsEnv>(world: &mut W, actor: ActorIndex, centre: &Vec3) { todo!() }
/// F20. The main player out of the actor's sphere (centre and radius, scaled).
pub fn push_main_player_out_of_actor_sphere<W: PhysicsEnv>(world: &mut W, actor: ActorIndex) { todo!() }
/// F21. F22 with the actor's sphere.
pub fn push_players_out_of_actor_sphere<W: PhysicsEnv>(world: &mut W, actor: ActorIndex) { todo!() }
/// F22. Every player in play out of the sphere; one that can be
/// interrupted only if the actor does not ignore source 1.
pub fn push_players_out_of_sphere<W: PhysicsEnv>(world: &mut W, actor: ActorIndex, centre: &Vec3, lift: f32, radius: f32) { todo!() }
```

## 6. The cut

File `subsystems/physics/carry.rs` (F1 to F15) and
`subsystems/physics/push_out.rs` (F16 to F22). F7 and F8 share F9 (no
store). The pool's id is the interface's `SurfaceAttachmentId`; the
pool's index 0 is "none" (4a's `Option`).

## 7. Idioms

- `func_800D88F8` reads the new id back from a union the free list writes
  as a word: the id is the low halfword.
- `func_800EA3A0`'s loop walks the slots with two pointers, one of them
  offset by the module's first two words (the hit hook of
  `collision.md`); it clears only the slots.
- F14 asks the player's position and does not use it (a stub call the
  oracle sees: kept).
- F17's arguments are `int`; the call converts them (and the radius plus
  30) to floats.

## 8. Names (ids N)

| Id | Name | Original |
|---|---|---|
| N1 | carry slot, carrier, contact | `D_80132DD8` |
| N2 | surface attachment, block, record, weights | `D_8012C020` |
| N3 | rebuild, attach | `func_800D89C8`, `func_800D8B80` |
| N4 | column (F17) | the cylinder from the actor's feet to `top` |

## 9. For the specification and the adapter

- Thresholds: F7 (distance to the recorded point `> 0.1`: equality
  rebuilds), F8 (each normal component beyond ±100000 scales it down;
  length `< 0.001` is degenerate; specials: exactly 100000, exactly
  0.001), F18 (radius 0), F16 (the partner's slot `>= 0`).
- C5's stopping input (O9): a carrier whose rotation is not finite
  (the matrix stack's rotation stops after the point and the vertices
  are stored).
- G6 and G7: unit tests (slot 4; a carrier without vertices).
- The pool: the adapter maps `D_8012C020`'s blocks (0x70 bytes, four
  records of 0x1C) to the `FreeListPool`.

## 10. Considered and rejected

- A slice of eight attachments per block (so that slots 4 to 7 work):
  the original has four; R-4.11 and the glitch rule.
- Returning a new record from F8: the early return leaves the old
  weights in place.

## 11. Open questions

- **Q-4b2-8 (group-wide: `collision.md` C11 and this unit).** The carry
  slots are indexed by the player's slot (0 to 7), the attachment
  records by the same index within a block of four. Options: (a) panic
  for 4 to 7 (G6, glitch candidate); (b) blocks of eight (changes the
  pool's layout). Recommended (a); whether a player slot above 3 can
  stand on a moving mesh is for the author.
  **Answered (2026-11-18, P1-22):** (a): panic with the unique message of
  G6 and a DEVIATIONS row marked as a glitch candidate, stating the
  traced domain (§2's G rows).
- **Q-4b2-16 (D-18).** `func_800D8F40` returns the address of a table
  (one halfword per marker kind) that only `gl/hittableDll` reads and
  writes. Recommended: the table and the function move to
  `subsystems::combat::hit_table` (L9). Assumed.
  **Settled (2026-11-18, P3-13):** L9 takes the table and its getter into
  `subsystems::combat`'s hit table (combat C11; the root's state
  `Combat { hit_table: HitTable }`, P4-01).
- **Q-4b2-17 (demand on 4c).** `push_main_player_out_of_sphere`
  (`func_8008FB58`) and `push_out_of_cylinder` (`func_800F4EC8`) are 4c's
  methods; this unit calls them through `PlayerWorld`.
  **Answered (2026-11-18, P4-08):** 4c adds them to `PlayerWorld` under
  the proposed names (4c §5.1); this unit calls them so.

## 12. Checks

- [x] The C of all 24 functions read in full; each appears once in §5.
- [x] Contract complete; stop points (C4, C5 in the matrix stack) and
      wraps (G6, C9) named.
- [x] Thresholds with specials.
- [x] Pointers into tables: the pool's id (O14 through 4a's
      `SurfaceAttachmentId`), the triangle (`TriangleHit`, O14).
- [x] Closed sets: the slot (T5).
- [x] `&mut` outputs: the records (state); O9's stopping input for C5.
- [x] No duplicate type.
- [x] One representation per concept.
- [x] No function over 80 lines; F7/F8 take five parameters.
- [x] Repeated blocks: F9.
- [x] No placeholder name.
- [x] No initialised data.
- [x] No body, formula or quoted C.
- [x] Ids, fixed/preferred, rejected forms.
- [x] Questions have options and a recommendation.
- [x] Declarations compile (scratch crate).
