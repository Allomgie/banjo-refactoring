//! Carrying on moving platforms: the surface attachments and the carry slots
//! (`core2/1EB2130.c`, the carry part of `core2/1EC3810.c`; plan
//! `g2/physics.md` F1 to F15, step `rest_physics`).
//!
//! A moving mesh carries the players that stand on it. A collision query that
//! hits an actor's model for a player records the contact in the player's
//! carry slot ([`carry_contact`]); before the actors move each contact
//! becomes a point held on the touched triangle ([`record_carried_players`]:
//! the weights of the point on two edges, in the record of the player's slot
//! of the carrier's block of four); after they move the point is rebuilt from
//! the moved triangle and the player is moved there
//! ([`move_carried_players`]). The records of the actors live in a pool of
//! blocks ([`init_surface_attachments`], [`acquire_surface_attachment`] and
//! their neighbours).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800D8870` | [`init_surface_attachments`] (F1) |
//! | `func_800D8898` | [`free_surface_attachments`] (F2) |
//! | `func_800D88C0` | none: the pool's defragmentation, dropped (D-20, F3) |
//! | `func_800D88F8` | [`acquire_surface_attachment`] (F4) |
//! | `func_800D8954` | [`release_surface_attachment`] (F5) |
//! | `func_800D8988` | [`attachment`] (F6) |
//! | `func_800D89C8` | [`rebuild_attached_point`] (F7) |
//! | `func_800D8B80` | [`attach_point`] (F8) with the helper `triangle_corners` (F9) |
//! | `func_800D8F40` | none here: the table it names moved to `combat::hit_table` (F10, Q-4b2-16) |
//! | `func_800EA370`, `func_800EA3A0` | [`clear_carry_slots`] (F11) |
//! | `func_800EA390`, `func_800EA398` | [`init_carry`], [`free_carry`] (F12) |
//! | `func_800EA400` | [`carry_contact`] (F13) |
//! | `func_800EA45C` | [`record_carried_players`] (F14) |
//! | `func_800EA51C` | [`move_carried_players`] (F15) |
//!
//! Original globals: `D_8012C020` is [`Physics::attachments`], `D_80132DD8`
//! (eight slots of 0x14 bytes) is [`Physics::carry`]. The first two words of
//! the block `D_80132DD0` (the collision's hit hook and its argument) are the
//! collision module's: [`clear_carry_slots`] leaves them alone.
//!
//! # Equivalence decisions
//!
//! * The matrix stack is the engine's ([`EngineWorld::matrix_stack_mut`]);
//!   [`rebuild_attached_point`] and [`attach_point`] take it as an argument
//!   and the callers take it from the world. A record of the pool and the
//!   stack are two borrows of the one world, so the callers copy the record
//!   (a `Copy` of 28 bytes) out of the pool, run the function on the copy and
//!   store it back. **A stop in between** (a carrier whose rotation the matrix
//!   stack cannot take) keeps no partial write of the record in the callers:
//!   the game has stopped there, and the entries of the oracle that cover the
//!   functions themselves ([`rebuild_attached_point`], [`attach_point`])
//!   compare the partial writes (the point and, for [`rebuild_attached_point`],
//!   the cleared `active`), the callers' entries use finite rotations.
//! * The original stores the vertex indices of a new attachment after the
//!   inverse placement is built (the stack can stop before): [`attach_point`]
//!   writes the point, runs the stack, then writes the indices. (The plan's
//!   O7 puts the indices before the stack: the C shows otherwise.)
//! * The original passes the pivot of the placement as a literal null; the
//!   port has no pivot ([`CarrierPose`]).
//! * The function `func_800EA45C` asks the player's position and does not
//!   use it (`world.player_position_of`): the call is kept, the oracle sees
//!   the stub.
//! * `func_800D8988` computes the address of a record in a block of four from
//!   a slot of any size; the slot is the player's slot (0 to 7). **G6:** a slot
//!   from 4 to 7 addresses the next block (or beyond the pool); the port
//!   panics ([`attachment`]). **G7:** a carrier without a vertex list, without
//!   an attachment block, or a carry slot without a triangle, makes the
//!   original read through the null pointer or the pool's head; the port
//!   panics (glitch candidates, with their unique messages below).

use super::{CarrySlot, Physics, PhysicsState, SurfaceAttachment};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::components::SurfaceAttachmentId;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::{
    ActorWorld, EngineWorld, FrameworkWorld, ModelWorld, PlayerWorld,
};
use crate::actors::player::PlayerSlot;
use crate::actors::player::party::PartyWorld;
use crate::world::spatial::TriangleHit;
use bt_assets::model::VertexList;
use bt_core::collections::FreeListPool;
use bt_core::math::matrix_stack::MatrixStack;
use bt_core::math::scalar::abs_f32;
use bt_core::math::vec3::{Vec3, copy, cross, distance, length, subtract};

/// T5 \[fixed, R-4.11 / G6\]. The records of a block of surface attachments:
/// the callers pass a player's slot, 0 to 3.
pub const ATTACHMENTS_PER_BLOCK: usize = 4;

/// What this unit needs of the world: the physics state, the actors and the
/// markers, the engine's matrix stack, the carrier's vertices (the framework's
/// up-call) and the players (4c's service traits).
pub trait PhysicsEnv:
    PhysicsState + ActorWorld + EngineWorld + ModelWorld + FrameworkWorld + PlayerWorld + PartyWorld
{
}

impl<W> PhysicsEnv for W where
    W: PhysicsState
        + ActorWorld
        + EngineWorld
        + ModelWorld
        + FrameworkWorld
        + PlayerWorld
        + PartyWorld
{
}

/// T4 \[preferred\]. Where a carrier stands: the arguments the two
/// nine-argument functions share (the pivot is dropped: both callers pass a
/// literal null).
#[derive(Clone, Copy, Debug)]
pub struct CarrierPose<'a> {
    /// The carrier's position.
    pub position: &'a Vec3,
    /// The carrier's rotation in degrees (pitch, yaw, roll).
    pub rotation: &'a Vec3,
    /// The carrier's scale.
    pub scale: f32,
}

/// The pool of attachment blocks of the physics state.
///
/// # Panics
///
/// Without a pool ([`init_surface_attachments`] has not run): the original
/// reads through the NULL pointer.
fn pool_of(physics: &mut Physics) -> &mut FreeListPool<[SurfaceAttachment; ATTACHMENTS_PER_BLOCK]> {
    physics
        .attachments
        .as_mut()
        .expect("physics: no attachment pool")
}

/// F1. A pool of blocks, none to start (the old pool, if there is one, is
/// not freed: the original overwrites the pointer).
#[doc(alias = "func_800D8870")]
pub fn init_surface_attachments<W: PhysicsEnv>(world: &mut W) {
    world.physics_mut().attachments = Some(FreeListPool::new(0));
}

/// F2. Frees the pool.
#[doc(alias = "func_800D8898")]
pub fn free_surface_attachments<W: PhysicsEnv>(world: &mut W) {
    world.physics_mut().attachments = None;
}

/// F4. A new block, its four records inactive (the rest as the pool leaves
/// them: a block that was released keeps its old records). The id is the low
/// halfword of the slot's index.
///
/// # Panics
///
/// Without a pool.
#[doc(alias = "func_800D88F8")]
pub fn acquire_surface_attachment<W: PhysicsEnv>(world: &mut W) -> Option<SurfaceAttachmentId> {
    let (index, block) = pool_of(world.physics_mut()).take_slot();
    for record in block.iter_mut() {
        record.active = false;
    }
    SurfaceAttachmentId::from_raw(index as u16)
}

/// F5. Releases a block: its slot goes to the front of the chain of free
/// slots.
///
/// # Panics
///
/// Without a pool.
#[doc(alias = "func_800D8954")]
pub fn release_surface_attachment<W: PhysicsEnv>(world: &mut W, attachment: SurfaceAttachmentId) {
    pool_of(world.physics_mut()).erase(i32::from(attachment.0.get() as i16));
}

/// F6. The record `slot` of a block; slots 4 to 7 panic (G6).
///
/// # Panics
///
/// For a slot of 4 or more: "physics: attachment slot beyond the block of
/// four" (the original addresses the next block, or the bytes behind the
/// pool; a glitch candidate, the DEVIATIONS row G6).
#[doc(alias = "func_800D8988")]
pub fn attachment(
    pool: &mut FreeListPool<[SurfaceAttachment; ATTACHMENTS_PER_BLOCK]>,
    attachment: SurfaceAttachmentId,
    slot: usize,
) -> &mut SurfaceAttachment {
    assert!(
        slot < ATTACHMENTS_PER_BLOCK,
        "physics: attachment slot beyond the block of four"
    );
    &mut pool.at_mut(i32::from(attachment.0.get() as i16))[slot]
}

/// F9. The three vertices of the record's triangle, as floats.
///
/// # Panics
///
/// If an index names a vertex outside the list (the original reads the bytes
/// before or behind it: "physics: a record's triangle names a vertex beyond
/// the vertex list").
fn triangle_corners(record: &SurfaceAttachment, vertices: &VertexList) -> [Vec3; 3] {
    record.vertices.map(|index| {
        let vertex = usize::try_from(index)
            .ok()
            .and_then(|index| vertices.vertices().get(index))
            .expect("physics: a record's triangle names a vertex beyond the vertex list");
        let [x, y, z] = vertex.position;
        Vec3::new(f32::from(x), f32::from(y), f32::from(z))
    })
}

/// F7. If the record is active: inactive now; if `current` lies within the
/// record's tolerance (0.1) of the recorded point, the point rebuilt from the
/// triangle's vertices (the recorded weights on its two edges) and taken to
/// the world by the carrier's pose. `None` for an inactive record or a point
/// further away; the record's `active` is cleared in both cases.
///
/// The matrix stack is reset and left holding the carrier's placement.
///
/// # Panics
///
/// If the pose stops the matrix stack (a rotation it cannot take), after the
/// record's `active` is cleared; if the triangle names a vertex outside the
/// list.
#[doc(alias = "func_800D89C8")]
pub fn rebuild_attached_point(
    stack: &mut MatrixStack,
    record: &mut SurfaceAttachment,
    pose: &CarrierPose<'_>,
    vertices: &VertexList,
    current: &Vec3,
) -> Option<Vec3> {
    if !record.active {
        return None;
    }
    record.active = false;
    if distance(current, &record.point) > 0.1 {
        return None;
    }
    let [corner0, corner1, corner2] = triangle_corners(record, vertices);
    let mut edge1 = Vec3::ZERO;
    let mut edge2 = Vec3::ZERO;
    subtract(&mut edge1, &corner1, &corner0);
    subtract(&mut edge2, &corner2, &corner0);
    let [weight0, weight1] = record.weights;
    let local = Vec3::new(
        corner0.x + weight0 * edge1.x + edge2.x * weight1,
        corner0.y + weight0 * edge1.y + edge2.y * weight1,
        corner0.z + weight0 * edge1.z + edge2.z * weight1,
    );
    stack.reset_to_identity();
    stack.apply_transform(Some(pose.position), Some(pose.rotation), pose.scale, None);
    let mut world_point = Vec3::ZERO;
    stack.transform_point(&mut world_point, &local);
    Some(world_point)
}

/// The size of a normal component beyond which [`attach_point`] scales the
/// normal down.
const NORMAL_LIMIT: f32 = 100_000.0;

/// What the normal is multiplied by when a component passes
/// [`NORMAL_LIMIT`].
const NORMAL_SCALE_DOWN: f32 = 0.00001;

/// The normal's length below which the triangle is degenerate.
const DEGENERATE_LENGTH: f32 = 0.001;

/// F8. Holds `point` on the triangle of a hit: the point, the triangle's
/// vertices and, unless the triangle is degenerate (then inactive), the
/// weights of the point taken into the carrier's space on the triangle's two
/// edges; active. The weights are solved in the two axes other than the
/// normal's largest.
///
/// The matrix stack is reset and left holding the inverse of the carrier's
/// placement.
///
/// # Panics
///
/// If the pose stops the matrix stack, after the point is stored and before
/// the vertex indices are; if the triangle names a vertex outside the list.
#[doc(alias = "func_800D8B80")]
pub fn attach_point(
    stack: &mut MatrixStack,
    record: &mut SurfaceAttachment,
    pose: &CarrierPose<'_>,
    triangle: &TriangleHit,
    vertices: &VertexList,
    point: &Vec3,
) {
    copy(&mut record.point, point);
    stack.reset_to_identity();
    stack.apply_inverse_transform(Some(pose.position), Some(pose.rotation), pose.scale, None);
    let mut local_point = Vec3::ZERO;
    stack.transform_point(&mut local_point, point);
    record.vertices = triangle.triangle.vertices.map(|index| index as i16);
    let [corner0, corner1, corner2] = triangle_corners(record, vertices);
    let mut edge1 = Vec3::ZERO;
    let mut edge2 = Vec3::ZERO;
    subtract(&mut edge1, &corner1, &corner0);
    subtract(&mut edge2, &corner2, &corner0);
    let mut normal = Vec3::ZERO;
    cross(&mut normal, &edge1, &edge2);
    if NORMAL_LIMIT < normal.x
        || NORMAL_LIMIT < normal.y
        || NORMAL_LIMIT < normal.z
        || normal.x < -NORMAL_LIMIT
        || normal.y < -NORMAL_LIMIT
        || normal.z < -NORMAL_LIMIT
    {
        normal.x *= NORMAL_SCALE_DOWN;
        normal.y *= NORMAL_SCALE_DOWN;
        normal.z *= NORMAL_SCALE_DOWN;
    }
    if length(&normal) < DEGENERATE_LENGTH {
        record.active = false;
        return;
    }
    // The axis of the normal's largest component (the first one on a tie).
    let normal = axes(&normal);
    let mut axis = if abs_f32(normal[1]) < abs_f32(normal[0]) {
        0
    } else {
        1
    };
    if abs_f32(normal[axis]) < abs_f32(normal[2]) {
        axis = 2;
    }
    let (local_point, corner0, edge1, edge2) = (
        axes(&local_point),
        axes(&corner0),
        axes(&edge1),
        axes(&edge2),
    );
    let axis_u = (axis + 1) % 3;
    let row_u = [
        local_point[axis_u] - corner0[axis_u],
        edge1[axis_u],
        edge2[axis_u],
    ];
    let axis_v = (axis + 2) % 3;
    let row_v = [
        local_point[axis_v] - corner0[axis_v],
        edge1[axis_v],
        edge2[axis_v],
    ];
    let determinant = row_u[1] * row_v[2] - row_v[1] * row_u[2];
    record.weights[0] = (row_u[0] * row_v[2] - row_v[0] * row_u[2]) / determinant;
    record.weights[1] = (row_u[1] * row_v[0] - row_v[1] * row_u[0]) / determinant;
    record.active = true;
}

/// A vector's components as an array, to index them by axis.
fn axes(vector: &Vec3) -> [f32; 3] {
    [vector.x, vector.y, vector.z]
}

/// F11. Contact zero, no carrier, no triangle, in all eight slots (the hit
/// hook of the collision, kept in the first two words of the same block, is
/// left alone).
#[doc(alias = "func_800EA370")]
#[doc(alias = "func_800EA3A0")]
pub fn clear_carry_slots<W: PhysicsEnv>(world: &mut W) {
    world.physics_mut().carry = [CarrySlot::default(); 8];
}

/// F12. Makes the carry state, which is empty: the original calls an empty
/// function, so the call log has it.
#[doc(alias = "func_800EA390")]
pub fn init_carry<W: PhysicsEnv>(_world: &mut W) {}

/// F12. Frees the carry state, which is empty.
#[doc(alias = "func_800EA398")]
pub fn free_carry<W: PhysicsEnv>(_world: &mut W) {}

/// The carry slot of a player.
///
/// # Panics
///
/// For a player beyond the eight slots ("physics: carry slot beyond the
/// eight").
fn carry_slot(carry: &mut [CarrySlot; 8], player: PlayerSlot) -> &mut CarrySlot {
    usize::try_from(player.0)
        .ok()
        .and_then(|slot| carry.get_mut(slot))
        .expect("physics: carry slot beyond the eight")
}

/// What the carry functions read of a carrier and cannot do without: the
/// carrier's vertex list and attachment block, and a slot's triangle (G7).
/// Each is a null pointer or a zero id in the original, which reads through
/// it (the vertex list, the triangle) or the pool's head (the block).
fn carrier_vertices(vertices: Option<VertexList>) -> VertexList {
    vertices.expect("physics: carrier without vertices")
}

/// See [`carrier_vertices`].
fn carrier_block(block: Option<SurfaceAttachmentId>) -> SurfaceAttachmentId {
    block.expect("physics: carrier without an attachment block")
}

/// See [`carrier_vertices`].
fn carried_triangle(triangle: Option<TriangleHit>) -> TriangleHit {
    triangle.expect("physics: carry slot without a triangle")
}

/// F13. The player's slot: where the player touched the carrier, the carrier
/// and the triangle of its model.
///
/// # Panics
///
/// For a player beyond the eight slots ("physics: carry slot beyond the
/// eight"; the original writes beside the block, `collision.md` G3, a glitch
/// candidate).
#[doc(alias = "func_800EA400")]
pub fn carry_contact<W: PhysicsEnv>(
    world: &mut W,
    player: PlayerSlot,
    carrier: MarkerId,
    contact: &Vec3,
    triangle: Option<TriangleHit>,
) {
    let slot = carry_slot(&mut world.physics_mut().carry, player);
    copy(&mut slot.contact, contact);
    slot.carrier = Some(carrier);
    slot.triangle = triangle;
}

/// The pose of an actor and its attachment block, copied out of the actor.
fn pose_of<W: ActorWorld>(
    world: &W,
    actor: ActorIndex,
) -> (Vec3, Vec3, f32, Option<SurfaceAttachmentId>) {
    let actor = world.actors().get(actor);
    (
        actor.position,
        actor.rotation,
        actor.scale,
        actor.surface_attachment,
    )
}

/// F14. For each slot with a carrier: its actor's attachment record of the
/// slot holds the contact on the triangle.
///
/// # Panics
///
/// For a carrier without an attachment block, a carrier without a vertex
/// list, or a slot without a triangle (each the original reads through a
/// null pointer or the pool's head; glitch candidates, G7): "physics: carrier
/// without an attachment block", "physics: carrier without vertices",
/// "physics: carry slot without a triangle". Without a pool.
#[doc(alias = "func_800EA45C")]
pub fn record_carried_players<W: PhysicsEnv>(world: &mut W) {
    for index in 0..world.physics().carry.len() {
        let carry = world.physics().carry[index];
        let Some(carrier) = carry.carrier else {
            continue;
        };
        let actor = world.actors().of_marker(world.markers(), carrier);
        // The original asks where the player is and does not use the answer.
        let _ = world.player_position_of(PlayerSlot(index as i32));
        let (position, rotation, scale, block) = pose_of(world, actor);
        let triangle = carried_triangle(carry.triangle);
        let vertices = carrier_vertices(world.vertex_list_of(actor));
        let block = carrier_block(block);
        let pose = CarrierPose {
            position: &position,
            rotation: &rotation,
            scale,
        };
        let mut record = *attachment(pool_of(world.physics_mut()), block, index);
        attach_point(
            world.matrix_stack_mut(),
            &mut record,
            &pose,
            &triangle,
            &vertices,
            &carry.contact,
        );
        *attachment(pool_of(world.physics_mut()), block, index) = record;
    }
}

/// How far below the rebuilt point the player is put.
const CARRIED_DROP: f32 = 10.0;

/// F15. For each slot with a carrier: the rebuilt point, if it holds, becomes
/// the player's next position (10 lower); the carrier is cleared (the contact
/// and the triangle stay).
///
/// # Panics
///
/// As [`record_carried_players`], without the one for the triangle.
#[doc(alias = "func_800EA51C")]
pub fn move_carried_players<W: PhysicsEnv>(world: &mut W) {
    for index in 0..world.physics().carry.len() {
        let Some(carrier) = world.physics().carry[index].carrier else {
            continue;
        };
        let actor = world.actors().of_marker(world.markers(), carrier);
        let slot = PlayerSlot(index as i32);
        let player_position = world.player_position_of(slot);
        let (position, rotation, scale, block) = pose_of(world, actor);
        let vertices = carrier_vertices(world.vertex_list_of(actor));
        let block = carrier_block(block);
        let pose = CarrierPose {
            position: &position,
            rotation: &rotation,
            scale,
        };
        let mut record = *attachment(pool_of(world.physics_mut()), block, index);
        let rebuilt = rebuild_attached_point(
            world.matrix_stack_mut(),
            &mut record,
            &pose,
            &vertices,
            &player_position,
        );
        *attachment(pool_of(world.physics_mut()), block, index) = record;
        if let Some(mut point) = rebuilt {
            point.y -= CARRIED_DROP;
            world.move_to(slot, &point);
        }
        world.physics_mut().carry[index].carrier = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bt_assets::model::VertexList;

    /// A vertex list of the given positions (the header is zero but the
    /// count word).
    fn vertex_list(positions: &[[i16; 3]]) -> VertexList {
        let mut bytes = vec![0u8; VertexList::VERTICES_OFFSET as usize + 16 * positions.len()];
        bytes[0x16..0x18].copy_from_slice(&((positions.len() as u16) << 1).to_be_bytes());
        for (k, position) in positions.iter().enumerate() {
            let at = VertexList::VERTICES_OFFSET as usize + 16 * k;
            for (axis, value) in position.iter().enumerate() {
                bytes[at + 2 * axis..at + 2 * axis + 2].copy_from_slice(&value.to_be_bytes());
            }
        }
        VertexList::parse(&bytes).unwrap()
    }

    fn triangle_hit(vertices: [u16; 3]) -> TriangleHit {
        let mut hit = TriangleHit::default();
        hit.triangle.vertices = vertices;
        hit
    }

    fn id(raw: u16) -> SurfaceAttachmentId {
        SurfaceAttachmentId::from_raw(raw).unwrap()
    }

    fn pose<'a>(position: &'a Vec3, rotation: &'a Vec3, scale: f32) -> CarrierPose<'a> {
        CarrierPose {
            position,
            rotation,
            scale,
        }
    }

    #[test]
    fn a_record_of_the_block_is_reached_by_its_slot() {
        let mut pool: FreeListPool<[SurfaceAttachment; ATTACHMENTS_PER_BLOCK]> =
            FreeListPool::new(2);
        attachment(&mut pool, id(2), 3).weights[0] = 5.0;
        assert_eq!(pool.at(2)[3].weights[0], 5.0);
        assert_eq!(pool.at(1)[3].weights[0], 0.0);
    }

    #[test]
    #[should_panic(expected = "physics: attachment slot beyond the block of four")]
    fn a_slot_beyond_the_block_of_four_panics() {
        let mut pool: FreeListPool<[SurfaceAttachment; ATTACHMENTS_PER_BLOCK]> =
            FreeListPool::new(2);
        attachment(&mut pool, id(1), 4);
    }

    #[test]
    fn a_point_on_a_triangle_comes_back_after_the_carrier_moved() {
        let vertices = vertex_list(&[[0, 0, 0], [10, 0, 0], [0, 0, 10]]);
        let mut stack = MatrixStack::new();
        let mut record = SurfaceAttachment::default();
        let (position, rotation) = (Vec3::new(100.0, 5.0, -20.0), Vec3::ZERO);
        let point = Vec3::new(102.5, 5.0, -17.5);
        attach_point(
            &mut stack,
            &mut record,
            &pose(&position, &rotation, 1.0),
            &triangle_hit([0, 1, 2]),
            &vertices,
            &point,
        );
        assert!(record.active);
        assert_eq!(record.vertices, [0, 1, 2]);
        assert_eq!(record.weights, [0.25, 0.25]);
        let moved = Vec3::new(0.0, 0.0, 40.0);
        let rebuilt = rebuild_attached_point(
            &mut stack,
            &mut record,
            &pose(&moved, &rotation, 1.0),
            &vertices,
            &point,
        );
        assert_eq!(rebuilt, Some(Vec3::new(2.5, 0.0, 42.5)));
        assert!(!record.active);
    }

    #[test]
    fn the_point_is_rebuilt_at_exactly_the_tolerance_and_not_beyond() {
        let vertices = vertex_list(&[[0, 0, 0], [10, 0, 0], [0, 0, 10]]);
        let mut stack = MatrixStack::new();
        let origin = Vec3::ZERO;
        let at = |x: f32| SurfaceAttachment {
            weights: [0.0, 0.0],
            point: Vec3::new(x, 0.0, 0.0),
            vertices: [0, 1, 2],
            active: true,
        };
        // 0.1 in `f32` from a recorded 0.0: equal, so it holds.
        let mut record = at(0.0);
        let held = rebuild_attached_point(
            &mut stack,
            &mut record,
            &pose(&origin, &origin, 1.0),
            &vertices,
            &Vec3::new(0.1, 0.0, 0.0),
        );
        assert_eq!(held, Some(Vec3::ZERO));
        let mut record = at(0.0);
        let lost = rebuild_attached_point(
            &mut stack,
            &mut record,
            &pose(&origin, &origin, 1.0),
            &vertices,
            &Vec3::new(0.100_000_01, 0.0, 0.0),
        );
        assert_eq!(lost, None);
        assert!(!record.active, "the record is inactive whatever the answer");
    }

    #[test]
    fn an_inactive_record_answers_nothing_and_stays_inactive() {
        let vertices = vertex_list(&[[0, 0, 0], [10, 0, 0], [0, 0, 10]]);
        let mut stack = MatrixStack::new();
        let origin = Vec3::ZERO;
        let mut record = SurfaceAttachment::default();
        assert_eq!(
            rebuild_attached_point(
                &mut stack,
                &mut record,
                &pose(&origin, &origin, 1.0),
                &vertices,
                &origin
            ),
            None
        );
    }

    #[test]
    fn a_degenerate_triangle_stores_the_point_and_the_vertices_but_no_weights() {
        let vertices = vertex_list(&[[0, 0, 0], [0, 0, 0], [0, 0, 0]]);
        let mut stack = MatrixStack::new();
        let origin = Vec3::ZERO;
        let mut record = SurfaceAttachment {
            weights: [3.0, 4.0],
            active: true,
            ..SurfaceAttachment::default()
        };
        attach_point(
            &mut stack,
            &mut record,
            &pose(&origin, &origin, 1.0),
            &triangle_hit([2, 1, 0]),
            &vertices,
            &Vec3::new(1.0, 2.0, 3.0),
        );
        assert!(!record.active);
        assert_eq!(record.point, Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(record.vertices, [2, 1, 0]);
        assert_eq!(record.weights, [3.0, 4.0], "the old weights stay");
    }

    #[test]
    fn a_normal_of_exactly_the_limit_is_not_scaled_down() {
        // Edges (1000, 0, 0) and (0, 100, 0) make a normal (0, 0, 100000):
        // not beyond the limit, so the triangle is not scaled down and the
        // weights are the plain ones.
        let vertices = vertex_list(&[[0, 0, 0], [1000, 0, 0], [0, 100, 0]]);
        let mut stack = MatrixStack::new();
        let origin = Vec3::ZERO;
        let mut record = SurfaceAttachment::default();
        attach_point(
            &mut stack,
            &mut record,
            &pose(&origin, &origin, 1.0),
            &triangle_hit([0, 1, 2]),
            &vertices,
            &Vec3::new(500.0, 25.0, 0.0),
        );
        assert!(record.active);
        assert_eq!(record.weights, [0.5, 0.25]);
    }

    #[test]
    #[should_panic(expected = "physics: a record's triangle names a vertex beyond the vertex list")]
    fn a_vertex_beyond_the_list_panics() {
        let vertices = vertex_list(&[[0, 0, 0], [10, 0, 0]]);
        let mut stack = MatrixStack::new();
        let origin = Vec3::ZERO;
        let mut record = SurfaceAttachment::default();
        attach_point(
            &mut stack,
            &mut record,
            &pose(&origin, &origin, 1.0),
            &triangle_hit([0, 1, 2]),
            &vertices,
            &origin,
        );
    }

    #[test]
    fn a_carry_slot_is_one_of_the_eight() {
        let mut carry = [CarrySlot::default(); 8];
        carry_slot(&mut carry, PlayerSlot(7)).carrier = Some(MarkerId(3));
        assert_eq!(carry[7].carrier, Some(MarkerId(3)));
        assert_eq!(carry[6].carrier, None);
    }

    #[test]
    #[should_panic(expected = "physics: carry slot beyond the eight")]
    fn a_player_beyond_the_eight_slots_panics() {
        carry_slot(&mut [CarrySlot::default(); 8], PlayerSlot(8));
    }

    #[test]
    #[should_panic(expected = "physics: carry slot beyond the eight")]
    fn a_negative_player_panics() {
        carry_slot(&mut [CarrySlot::default(); 8], PlayerSlot::NONE);
    }

    #[test]
    #[should_panic(expected = "physics: carrier without vertices")]
    fn a_carrier_without_vertices_panics() {
        carrier_vertices(None);
    }

    #[test]
    #[should_panic(expected = "physics: carrier without an attachment block")]
    fn a_carrier_without_an_attachment_block_panics() {
        carrier_block(None);
    }

    #[test]
    #[should_panic(expected = "physics: carry slot without a triangle")]
    fn a_carry_slot_without_a_triangle_panics() {
        carried_triangle(None);
    }

    #[test]
    fn what_the_carrier_has_is_handed_on() {
        let vertices = vertex_list(&[[1, 2, 3]]);
        assert_eq!(carrier_vertices(Some(vertices.clone())), vertices);
        assert_eq!(carrier_block(Some(id(4))), id(4));
        let hit = triangle_hit([1, 2, 3]);
        assert_eq!(carried_triangle(Some(hit)), hit);
    }
}
