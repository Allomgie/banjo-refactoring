//! `subsystems::combat::freeze::chunks_build` (TU `overlays/ch/newfreezy.c`): the chunk ice's
//! set-up from the frozen actor's skeleton, a chain of free functions over the ice and the
//! skeleton ([`spawn_chunk_ice`](super::chunks::spawn_chunk_ice) calls them in this order).
//!
//! | Original | Item |
//! |---|---|
//! | `func_80800824_chnewfreezy` | [`spread_growth`] (recursive, as the original: the visit order decides each piece's start) |
//! | `func_80800974_chnewfreezy` | [`pose_rotations`] |
//! | `func_80800AA4_chnewfreezy` | [`measure_pieces`] |
//! | `func_80800BFC_chnewfreezy` | [`place_pieces`] |
//! | `func_80800D28_chnewfreezy` | [`seed_growth`] |
//! | `func_80800E74_chnewfreezy` | [`apply_rows`] |
//! | `func_808011A8_chnewfreezy` | [`turn_look_joints`] |
//! | `func_808012F8_chnewfreezy` | [`reach`] |
//!
//! **Equivalence decisions.**
//!
//! - The loops run to the ice's stored piece count (the ids word's nine bits), as the originals;
//!   the pieces' `Vec` has that length, an index past it panics like the original's read past
//!   the block.
//! - [`seed_growth`] drops the farthest distance: the original computes it and never reads it.
//! - [`turn_look_joints`] starts from a zero quaternion: the original's initial words are
//!   overwritten before they are read.
//! - A bone without a matrix in the list ([`ChunkIceEnv::bone_matrix`]) panics with "freeze: a
//!   piece's bone has no matrix" (the original hands the null pointer on; a glitch candidate).

use super::chunks::{ChunkIceEnv, ChunkIceLocal, IceChunkRow, IcePiece, PieceState};
use crate::actors::framework::array::ActorIndex;
use bt_assets::model::skeleton::Skeleton;
use bt_core::math::angle::pitch_and_yaw_between_points;
use bt_core::math::matrix::{Mat4, euler_angles_degrees, transform_point_row_vector};
use bt_core::math::quaternion::{self, Quat};
use bt_core::math::vec3::{self, Vec3};

/// The seed's growth end before its spread (a literal of the code).
const SEED_END: f32 = 100.0;

/// The scale of a piece's placement offsets, per unit of its full scale (a literal of the code).
const PLACEMENT: f32 = 25.0;

/// F26. Spreads the growth front from the seed piece along the skeleton: every piece whose bone
/// is the seed's parent or child, and not reached yet (its end is -1), starts where the seed
/// ends, ends that far further on as the pieces are apart, grows from the seed's place and
/// spreads on from there.
///
/// # Panics
///
/// If the seed or a piece is past the skeleton's joints or the pieces.
#[doc(alias = "func_80800824_chnewfreezy")]
pub fn spread_growth(pieces: &mut [IcePiece], skeleton: &Skeleton, count: usize, seed: usize) {
    for i in 0..count {
        let joints = skeleton.joints();
        if i == seed {
            continue;
        }
        if pieces[i].grow_end == -1.0
            && (seed as i32 == i32::from(joints[i].parent)
                || i as i32 == i32::from(joints[seed].parent))
        {
            let start = pieces[seed].grow_end;
            let apart = vec3::distance(&pieces[i].position, &pieces[seed].position);
            let place = pieces[seed].position;
            pieces[i].grow_start = start;
            pieces[i].grow_end = start + apart;
            pieces[i].origin = place;
            spread_growth(pieces, skeleton, count, i);
        }
    }
}

/// The matrix of the bone of the skeleton's joint `joint`.
fn matrix_of<W: ChunkIceEnv>(
    world: &mut W,
    list: super::chunks::BoneListRef,
    skeleton: &Skeleton,
    joint: usize,
) -> Mat4 {
    let bone = i32::from(skeleton.joint_bone_id(joint as i32));
    world
        .bone_matrix(list, skeleton, bone)
        .expect("freeze: a piece's bone has no matrix")
}

/// The bone matrix list handle of the ice's marker.
fn handle_of<W: ChunkIceEnv>(
    world: &W,
    ice: ActorIndex,
) -> crate::actors::framework::components::BoneMatricesId {
    let marker = world
        .actors()
        .get(ice)
        .marker
        .expect("the chunk ice has a marker");
    world
        .markers()
        .get(marker)
        .bone_matrices
        .expect("the chunk ice has a bone matrix list")
}

/// F27. Reads each piece's rotation from its bone's matrix turned by the ice's own rotation: the
/// pitch and roll of the matrix's Euler angles go to the roll and the yaw (less 90), the pitch
/// is cleared.
#[doc(alias = "func_80800974_chnewfreezy")]
pub fn pose_rotations<W: ChunkIceEnv>(world: &mut W, ice: ActorIndex, skeleton: &Skeleton) {
    let handle = handle_of(world, ice);
    let variant = world.bone_matrix_variant();
    world.build_bone_matrices(handle, skeleton, variant);
    let list = world.bone_list(handle);
    let rotation = world.actors().get(ice).rotation;
    let count = world.actors().get(ice).ids.piece_count();
    for i in 0..count {
        let matrix = matrix_of(world, list, skeleton, i);
        world.matrix_set(&matrix);
        world.matrix_rotate(rotation.x, rotation.y, rotation.z);
        let turned = world.matrix_get();
        let piece = &mut world.ice_pieces(ice).0[i];
        euler_angles_degrees(&mut piece.rotation, &turned);
        piece.rotation.y -= 90.0;
        piece.rotation.z = -piece.rotation.x;
        piece.rotation.x = 0.0;
    }
}

/// F28. Sets each piece's full scale from its bone's matrix: the length of the data's probe
/// vector transformed by it.
#[doc(alias = "func_80800AA4_chnewfreezy")]
pub fn measure_pieces<W: ChunkIceEnv>(world: &mut W, ice: ActorIndex, skeleton: &Skeleton) {
    let handle = handle_of(world, ice);
    let variant = world.bone_matrix_variant();
    world.build_bone_matrices_scaled(handle, skeleton, variant);
    let list = world.bone_list(handle);
    let count = world.actors().get(ice).ids.piece_count();
    for i in 0..count {
        let probe = world.combat().freeze.chunk_ice.probe;
        let matrix = matrix_of(world, list, skeleton, i);
        world.matrix_set(&matrix);
        let set = world.matrix_get();
        let mut extent = Vec3::ZERO;
        transform_point_row_vector(&mut extent, &set, &probe);
        world.ice_pieces(ice).0[i].full_scale =
            (extent.x * extent.x + extent.y * extent.y + extent.z * extent.z).sqrt();
    }
}

/// F29. Sets each piece's place from its bone's position: scaled by the frozen actor's scale,
/// turned by the ice's rotation, moved to the ice's position; the piece starts at scale 0 and
/// grows from there.
#[doc(alias = "func_80800BFC_chnewfreezy")]
pub fn place_pieces<W: ChunkIceEnv>(world: &mut W, ice: ActorIndex, skeleton: &Skeleton) {
    let handle = handle_of(world, ice);
    let variant = world.bone_matrix_variant();
    world.update_bone_matrices(handle, skeleton, variant);
    let list = world.bone_list(handle);
    let (rotation, ice_position) = {
        let actor = world.actors().get(ice);
        (actor.rotation, actor.position)
    };
    let size = ChunkIceLocal::read(world.actors().get(ice)).size;
    let count = world.actors().get(ice).ids.piece_count();
    for i in 0..count {
        let bone = i32::from(skeleton.joint_bone_id(i as i32));
        let mut position = world.ice_pieces(ice).0[i].position;
        world.bone_position(i, list, skeleton, bone, &mut position);
        let piece = &mut world.ice_pieces(ice).0[i];
        piece.position = position;
        vec3::scale_assign(&mut piece.position, size);
        let at = piece.position;
        vec3::rotate_xyz(&mut piece.position, &rotation, at.x, at.y, at.z);
        vec3::add_assign(&mut piece.position, &ice_position);
        piece.scale = 0.0;
        piece.origin = piece.position;
    }
}

/// F30. Picks the piece nearest the hit point as the seed: every piece's growth end is -1, the
/// seed's is 100 and its start 0, and the growth spreads from it ([`spread_growth`]).
#[doc(alias = "func_80800D28_chnewfreezy")]
pub fn seed_growth<W: ChunkIceEnv>(world: &mut W, ice: ActorIndex, skeleton: &Skeleton) {
    let hit = ChunkIceLocal::read(world.actors().get(ice)).hit_point;
    let count = world.actors().get(ice).ids.piece_count();
    let mut nearest = 0.0;
    let mut seed = None;
    for i in 0..count {
        let piece = &mut world.ice_pieces(ice).0[i];
        let distance = vec3::distance(&hit, &piece.position);
        if i == 0 || distance < nearest {
            nearest = distance;
            seed = Some(i);
        }
        piece.grow_end = -1.0;
    }
    if let Some(seed) = seed {
        let pieces = &mut world.ice_pieces(ice).0;
        pieces[seed].grow_end = SEED_END;
        pieces[seed].grow_start = 0.0;
        spread_growth(pieces, skeleton, count, seed);
    }
}

/// F31. Applies the rows: the pieces whose bone a row names get its scale, model and parent, are
/// growing and are placed by the parent (a piece of the parent bone: turned towards it; a code
/// from -5 to -2: moved off the ice's own place by a fixed direction); every other piece is
/// unused. The pieces the spread has not reached end at 100, and every piece's scale is the
/// frozen actor's times its own.
#[doc(alias = "func_80800E74_chnewfreezy")]
pub fn apply_rows<W: ChunkIceEnv>(
    world: &mut W,
    ice: ActorIndex,
    skeleton: &Skeleton,
    rows: &[IceChunkRow],
) {
    let count = world.actors().get(ice).ids.piece_count();
    let ice_yaw = world.actors().get(ice).rotation.y;
    let size = ChunkIceLocal::read(world.actors().get(ice)).size;
    for i in 0..count {
        let bone = i32::from(skeleton.joint_bone_id(i as i32));
        {
            let piece = &mut world.ice_pieces(ice).0[i];
            piece.state = PieceState::UNUSED;
            if piece.grow_end == -1.0 {
                piece.grow_end = SEED_END;
            }
        }
        for row in rows {
            if bone != row.bone {
                continue;
            }
            {
                let piece = &mut world.ice_pieces(ice).0[i];
                piece.full_scale *= row.scale;
                piece.state = PieceState::GROWING;
                piece.model = row.model;
                piece.parent = row.parent;
            }
            if row.parent >= 0 {
                for k in 0..count {
                    if i32::from(skeleton.joint_bone_id(k as i32)) == i32::from(row.parent) {
                        let pieces = &mut world.ice_pieces(ice).0;
                        let target = pieces[k].position;
                        let piece = &mut pieces[i];
                        let from = piece.position;
                        pitch_and_yaw_between_points(&from, &target, &mut piece.rotation);
                        piece.rotation.z = piece.rotation.x;
                        piece.rotation.x = 0.0;
                        piece.rotation.y -= 90.0;
                    }
                }
            } else {
                let piece = &mut world.ice_pieces(ice).0[i];
                let length = piece.full_scale * PLACEMENT;
                let (pitch, yaw) = match row.parent {
                    -4 => (piece.rotation.x + 45.0, ice_yaw),
                    -5 => (piece.rotation.x + 45.0, piece.rotation.y + 90.0),
                    -3 => (piece.rotation.x + 90.0, piece.rotation.y + 90.0),
                    -2 => (piece.rotation.x - 90.0, piece.rotation.y + 90.0),
                    _ => continue,
                };
                vec3::add_assign_direction(&mut piece.position, pitch, yaw, length);
            }
        }
        world.ice_pieces(ice).0[i].full_scale *= size;
    }
}

/// F32. Turns the frozen actor's two look joints (0x12, by three quarters of the yaw and nine
/// tenths of the pitch; 1, by a quarter and a tenth) in the current pose.
#[doc(alias = "func_808011A8_chnewfreezy")]
pub fn turn_look_joints<W: ChunkIceEnv>(world: &mut W, yaw: f32, pitch: f32) {
    let roll = world.combat().freeze.chunk_ice.look_roll;
    let variant = world.bone_matrix_variant();
    for (joint, yaw_part, pitch_part) in [(0x12, 0.75, 0.9), (1, 0.25, 0.1)] {
        let original = world.pose_rotation(variant, joint);
        let euler = Vec3::new(-pitch * pitch_part, yaw * yaw_part, roll);
        let mut turn = Quat {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        };
        quaternion::from_euler_degrees_yxz(&mut turn, &euler);
        let mut turned = turn;
        quaternion::multiply(&mut turned, &turn, &original);
        world.set_pose_rotation(variant, joint, &turned);
    }
}

/// F33. The ice's reach: the farthest a piece in use reaches from the frozen actor's centre (its
/// distance plus 25 of its full scale), at least 0.
#[doc(alias = "func_808012F8_chnewfreezy")]
pub fn reach(local: &ChunkIceLocal, pieces: &[IcePiece], count: usize) -> f32 {
    let mut radius = 0.0;
    for piece in &pieces[..count] {
        if piece.state != PieceState::UNUSED {
            let far = vec3::distance(&local.centre, &piece.position) + PLACEMENT * piece.full_scale;
            if radius < far {
                radius = far;
            }
        }
    }
    radius
}
