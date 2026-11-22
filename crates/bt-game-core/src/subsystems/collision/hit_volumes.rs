//! A model's hit volumes (boxes, cylinders and spheres) and the tests of a
//! sphere against them (`core2/1E8A670.c`, wave 4b's rest of
//! `g2/collision_volumes.md`: F1 to F10).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800B0D80` | [`hit_sphere_place`] (F1) |
//! | `func_800B0ECC` | [`sphere_hits_boxes`] (F2) |
//! | `func_800B1110` | [`sphere_hits_cylinders`] (F3) |
//! | `func_800B1328` | [`sphere_hits_spheres`] (F4) |
//! | `func_800B1508` | [`sphere_hits_bone_boxes`] (F5) with the helper `outside_face` (F9) |
//! | `func_800B196C` | [`sphere_hits_bone_cylinders`] (F6) |
//! | `func_800B1D3C` | [`sphere_hits_bone_spheres`] (F7) |
//! | `func_800B1F8C` | [`sphere_hits_model`] (F8) |
//!
//! The model's hit section is parsed when the model is loaded ([`ModelHitVolumes`],
//! the plan's T3 to T6: ROM asset content, R-4.8); the tests are functions over the
//! parsed volumes, the matrix stack and the bone matrices, so the world is not
//! borrowed while they run. Only [`sphere_hits_model`] takes the world: it
//! reads the volumes and the bones of the model's marker through it, and keeps
//! the index of the sphere hit in [`Collision::last_hit_sphere`](super::Collision::last_hit_sphere).
//!
//! Original globals: `D_80127EE0` is [`Collision::last_hit_sphere`](super::Collision::last_hit_sphere) (written by
//! the sphere tests, read by nobody: kept as history); `D_80127EA0` (the model
//! matrix the bone tests start from) is the `model_matrix` parameter of
//! [`sphere_hits_bone_boxes`] and [`sphere_hits_bone_cylinders`] (O10: the
//! original rewrites it from the matrix stack before each read within one call).
//!
//! Equivalence decisions:
//!
//! - **The volumes' records** are the plan's T3 to T6, declared here (the
//!   plan's home for them is `bt_assets::model`, P3-24, which has no typed view
//!   of the hit section yet). `ModelHitVolumes::boxes`, `cylinders` and
//!   `spheres` are the three runs of the section behind its eight-byte header
//!   (the counts are the lengths). The model's world gives them through
//!   [`ModelWorld::hit_volumes`].
//! - **Three bytes of a box and of a cylinder are a turn, not a scale.** The
//!   plan's N2 names them `half_scale` ("half the scale per axis"); every test
//!   doubles them and hands them to the matrix calls as the rotation of the
//!   volume about its origin, in degrees. They are `half_angles` here: the
//!   volume's turn per axis in units of two degrees (\[D\] in the report).
//! - **The pivot argument** of the original (`func_800B1F8C` and its callees
//!   take one, always NULL: all five callers pass 0) is dropped (Q-4b2-15).
//! - **The mask** is tested with the shift taken modulo 32, as `sllv` does:
//!   the id 0 tests bit 31 (`masked`).
//! - **A hit leaves the stack grown.** The bone tests for boxes and cylinders
//!   push the bone's matrix for each volume and pop it again only when the
//!   volume is missed; a hit returns with the matrix still pushed (G5). The
//!   stack's capacity panic is the console's overflow (bt_core).
//! - **The tests' two spaces.** The model-space tests ([`sphere_hits_boxes`],
//!   [`sphere_hits_cylinders`], [`sphere_hits_spheres`]) take the query sphere
//!   into the volume's frame with the inverse of the model's placement. The bone
//!   box and cylinder tests keep the sphere in world space and put the
//!   volumes there (the model's matrix times the bone's). The bone sphere test
//!   compares the sphere's centre taken through the bone's matrix alone with
//!   the query point taken into model space: two spaces, as the original does.

use super::{CollisionState, PosedModel};
use crate::actors::framework::world::{ActorWorld, EngineWorld, ModelRenderWorld, ModelWorld};
use bt_core::math::matrix::Mat4;
use bt_core::math::matrix_stack::MatrixStack;
use bt_core::math::vec3::{
    ShortVec3, Vec3, distance, distance_squared, dot, length, length_squared, normalize, set,
    short_to_float, subtract, subtract_assign,
};
use bt_render::model::bone_matrices::BoneMatrixList;

/// T3. A model's hit volumes: the three runs of its hit section.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModelHitVolumes {
    /// The boxes (0x18 bytes each in the section).
    pub boxes: Vec<ModelHitBox>,
    /// The cylinders (0x10 bytes each).
    pub cylinders: Vec<ModelHitCylinder>,
    /// The spheres (0x0C bytes each).
    pub spheres: Vec<ModelHitSphere>,
}

/// T4 (0x18 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ModelHitBox {
    /// +0x00: the lower corner.
    pub min: ShortVec3,
    /// +0x06: the upper corner.
    pub max: ShortVec3,
    /// +0x0C: the point the box is turned about.
    pub origin: ShortVec3,
    /// +0x12: the box's turn about its origin per axis, in units of two degrees.
    pub half_angles: [u8; 3],
    /// +0x15: the id a hit answers; the mask's bit is id − 1.
    pub id: u8,
    /// +0x16: the bone, −1 for the base matrix.
    pub bone: i8,
    /// +0x17 (padding of the element).
    pub padding: u8,
}

/// T5 (0x10 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ModelHitCylinder {
    /// +0x00.
    pub radius: i16,
    /// +0x02: the height, centred on the cylinder's centre along its z axis.
    pub height: i16,
    /// +0x04: the cylinder's centre.
    pub centre: ShortVec3,
    /// +0x0A: the cylinder's turn about its centre per axis, in units of two degrees.
    pub half_angles: [u8; 3],
    /// +0x0D: the id a hit answers; the mask's bit is id − 1.
    pub id: u8,
    /// +0x0E: the bone, −1 for the base matrix.
    pub bone: i8,
    /// +0x0F (padding of the element).
    pub padding: u8,
}

/// T6 (0x0C bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ModelHitSphere {
    /// +0x00.
    pub radius: i16,
    /// +0x02.
    pub centre: ShortVec3,
    /// +0x08: the id a hit answers; the mask's bit is id − 1.
    pub id: u8,
    /// +0x09: the bone, −1 for the base matrix.
    pub bone: i8,
    /// +0x0A (padding of the element).
    pub padding: [u8; 2],
}

/// T7 \[preferred\]. Where the volumes stand (the arguments the tests share).
#[derive(Clone, Copy, Debug)]
pub struct VolumePose<'a> {
    /// Where the model stands.
    pub position: &'a Vec3,
    /// How it is turned (degrees).
    pub rotation: &'a Vec3,
    /// Its scale.
    pub scale: f32,
}

/// F10 \[preferred\]. Whether the id's bit is set in the mask: the bit is the
/// id minus one, the shift taken modulo 32 (the id 0 tests bit 31).
fn masked(mask: u32, id: u8) -> bool {
    mask & 1u32.wrapping_shl(u32::from(id).wrapping_sub(1)) != 0
}

/// A volume's turn in degrees: its bytes doubled.
fn turn_of(half_angles: [u8; 3]) -> Vec3 {
    Vec3::new(
        f32::from(half_angles[0]) * 2.0,
        f32::from(half_angles[1]) * 2.0,
        f32::from(half_angles[2]) * 2.0,
    )
}

/// A point of the volumes' short coordinates as floats.
fn point_of(short: &ShortVec3) -> Vec3 {
    let mut point = Vec3::ZERO;
    short_to_float(&mut point, short);
    point
}

/// The query point taken through the stack's top matrix.
fn transformed(stack: &MatrixStack, point: &Vec3) -> Vec3 {
    let mut result = Vec3::ZERO;
    stack.transform_point(&mut result, point);
    result
}

/// F1 \[fixed, O6\]. The world place and radius of the sphere with `id`: the
/// first sphere of the model with that id, its centre and the point one radius
/// above it taken through the model's placement and then the bone's matrix.
/// `None` without such a sphere. The bone's matrix is left pushed on the
/// stack.
///
/// # Panics
///
/// As the matrix stack (a rotation beyond the sine's range, a full stack) and
/// as [`BoneMatrixList::matrix`] for a bone outside the list.
#[doc(alias = "func_800B0D80")]
pub fn hit_sphere_place(
    stack: &mut MatrixStack,
    volumes: &ModelHitVolumes,
    id: u8,
    pose: &VolumePose<'_>,
    bones: &BoneMatrixList,
) -> Option<(Vec3, f32)> {
    let sphere = volumes.spheres.iter().find(|sphere| sphere.id == id)?;
    let centre = point_of(&sphere.centre);
    let mut top = Vec3::ZERO;
    set(
        &mut top,
        centre.x,
        centre.y + f32::from(sphere.radius),
        centre.z,
    );
    stack.reset_to_identity();
    stack.apply_transform(Some(pose.position), Some(pose.rotation), pose.scale, None);
    let mut model_matrix = Mat4::default();
    stack.get(&mut model_matrix);
    stack.push_product(&model_matrix, bones.matrix(i32::from(sphere.bone)));
    let place = transformed(stack, &centre);
    let top = transformed(stack, &top);
    Some((place, distance(&place, &top)))
}

/// F2 \[fixed\]. The sphere against the boxes in model space; the id of the
/// first box hit, 0 for none. Touching is a miss. The matrix stack is reset
/// for every box that the mask lets through and never popped.
///
/// # Panics
///
/// As the matrix stack.
#[doc(alias = "func_800B0ECC")]
pub fn sphere_hits_boxes(
    stack: &mut MatrixStack,
    volumes: &ModelHitVolumes,
    pose: &VolumePose<'_>,
    centre: &Vec3,
    radius: f32,
    mask: u32,
) -> i32 {
    for hit_box in &volumes.boxes {
        if masked(mask, hit_box.id) {
            continue;
        }
        let local_radius = radius / pose.scale;
        let origin = point_of(&hit_box.origin);
        let low = point_of(&hit_box.min);
        let high = point_of(&hit_box.max);
        let turn = turn_of(hit_box.half_angles);
        stack.reset_to_identity();
        stack.inverse_rotate_about_point(&origin, &turn);
        stack.apply_inverse_transform(Some(pose.position), Some(pose.rotation), pose.scale, None);
        let local = transformed(stack, centre);
        let separated = [
            (local.x, low.x, high.x),
            (local.y, low.y, high.y),
            (local.z, low.z, high.z),
        ]
        .iter()
        .any(|&(at, low, high)| at + local_radius <= low || high <= at - local_radius);
        if !separated {
            return i32::from(hit_box.id);
        }
    }
    0
}

/// F3 \[fixed\]. The sphere against the cylinders in model space; the id of
/// the first cylinder hit, 0 for none. The cylinder stands along its z axis,
/// centred on its centre.
///
/// # Panics
///
/// As the matrix stack.
#[doc(alias = "func_800B1110")]
pub fn sphere_hits_cylinders(
    stack: &mut MatrixStack,
    volumes: &ModelHitVolumes,
    pose: &VolumePose<'_>,
    centre: &Vec3,
    radius: f32,
    mask: u32,
) -> i32 {
    for cylinder in &volumes.cylinders {
        if masked(mask, cylinder.id) {
            continue;
        }
        let local_radius = radius / pose.scale;
        let cylinder_centre = point_of(&cylinder.centre);
        let turn = turn_of(cylinder.half_angles);
        let cylinder_radius = f32::from(cylinder.radius);
        let height = f32::from(cylinder.height);
        stack.reset_to_identity();
        stack.inverse_translate_then_rotate(&cylinder_centre, &turn);
        stack.apply_inverse_transform(Some(pose.position), Some(pose.rotation), pose.scale, None);
        let local = transformed(stack, centre);
        if local.z - local_radius >= height * 0.5 {
            continue;
        }
        if local.z + local_radius <= -(height * 0.5) {
            continue;
        }
        if local.x * local.x + local.y * local.y
            >= (local_radius + cylinder_radius) * (local_radius + cylinder_radius)
        {
            continue;
        }
        return i32::from(cylinder.id);
    }
    0
}

/// F4 \[fixed\]. The sphere against the spheres in model space; the id of the
/// first sphere hit, 0 for none. The query point is taken into model space
/// once, before the first sphere (the stack is reset even without spheres). A
/// hit stores the sphere's index among the model's spheres in
/// `last_hit_sphere`.
///
/// # Panics
///
/// As the matrix stack.
#[doc(alias = "func_800B1328")]
pub fn sphere_hits_spheres(
    stack: &mut MatrixStack,
    last_hit_sphere: &mut i16,
    volumes: &ModelHitVolumes,
    pose: &VolumePose<'_>,
    centre: &Vec3,
    radius: f32,
    mask: u32,
) -> i32 {
    stack.reset_to_identity();
    stack.apply_inverse_transform(Some(pose.position), Some(pose.rotation), pose.scale, None);
    let local = transformed(stack, centre);
    for (index, sphere) in volumes.spheres.iter().enumerate() {
        if masked(mask, sphere.id) {
            continue;
        }
        let local_radius = radius / pose.scale;
        let sphere_centre = point_of(&sphere.centre);
        let sphere_radius = f32::from(sphere.radius);
        if distance(&sphere_centre, &local) >= local_radius + sphere_radius {
            continue;
        }
        *last_hit_sphere = index as i16;
        return i32::from(sphere.id);
    }
    0
}

/// F9 \[preferred\]. Whether the sphere lies beyond one of the two faces of a
/// pair: the faces stand at `corner` and at `other`, both with the unit
/// normal from `other` to `corner`; the sphere is beyond the first when its
/// centre is a radius or more in front of it, beyond the second when it is a
/// radius or more behind it.
fn outside_face(centre: &Vec3, radius: f32, corner: &Vec3, other: &Vec3) -> bool {
    let mut normal = Vec3::ZERO;
    subtract(&mut normal, corner, other);
    normalize(&mut normal);
    let mut from_corner = Vec3::ZERO;
    subtract(&mut from_corner, centre, corner);
    if radius <= dot(&from_corner, &normal) {
        return true;
    }
    let mut from_other = Vec3::ZERO;
    subtract(&mut from_other, centre, other);
    radius <= -dot(&from_other, &normal)
}

/// F5 \[fixed\]. The sphere against the boxes in their bones' space (the model
/// matrix times the bone's); the id of the first box hit, 0 for none. The
/// box's six faces are tested as three pairs. **A hit leaves the bone's
/// matrix pushed** (G5); a miss pops it.
///
/// # Panics
///
/// As the matrix stack (a full stack), and as [`BoneMatrixList::matrix`].
#[doc(alias = "func_800B1508")]
pub fn sphere_hits_bone_boxes(
    stack: &mut MatrixStack,
    volumes: &ModelHitVolumes,
    model_matrix: &Mat4,
    bones: &BoneMatrixList,
    centre: &Vec3,
    radius: f32,
    mask: u32,
) -> i32 {
    for hit_box in &volumes.boxes {
        if masked(mask, hit_box.id) {
            continue;
        }
        let origin = point_of(&hit_box.origin);
        let low = point_of(&hit_box.min);
        let high = point_of(&hit_box.max);
        let turn = turn_of(hit_box.half_angles);
        stack.push_product(model_matrix, bones.matrix(i32::from(hit_box.bone)));
        stack.rotate_about_point(&origin, &turn);
        let corner_low = transformed(stack, &low);
        let corner_z = transformed(stack, &Vec3::new(low.x, low.y, high.z));
        let missed = outside_face(centre, radius, &corner_low, &corner_z) || {
            let corner_x = transformed(stack, &Vec3::new(high.x, low.y, low.z));
            outside_face(centre, radius, &corner_low, &corner_x) || {
                let corner_y = transformed(stack, &Vec3::new(low.x, high.y, low.z));
                outside_face(centre, radius, &corner_low, &corner_y)
            }
        };
        if !missed {
            return i32::from(hit_box.id);
        }
        stack.pop();
    }
    0
}

/// F6 \[fixed\]. The sphere against the cylinders in their bones' space; the
/// id of the first cylinder hit, 0 for none. A hit leaves the bone's matrix
/// pushed (G5); a miss pops it.
///
/// # Panics
///
/// As [`sphere_hits_bone_boxes`].
#[doc(alias = "func_800B196C")]
pub fn sphere_hits_bone_cylinders(
    stack: &mut MatrixStack,
    volumes: &ModelHitVolumes,
    model_matrix: &Mat4,
    bones: &BoneMatrixList,
    centre: &Vec3,
    radius: f32,
    mask: u32,
) -> i32 {
    for cylinder in &volumes.cylinders {
        if masked(mask, cylinder.id) {
            continue;
        }
        let cylinder_centre = point_of(&cylinder.centre);
        let turn = turn_of(cylinder.half_angles);
        stack.push_product(model_matrix, bones.matrix(i32::from(cylinder.bone)));
        stack.translate_then_rotate(&cylinder_centre, &turn);
        // The original negates the height as an integer before it converts it:
        // a height of 0 gives +0.0 below.
        let below = -i32::from(cylinder.height) as f32 * 0.5;
        let above = f32::from(cylinder.height) * 0.5;
        let bottom = transformed(stack, &Vec3::new(0.0, 0.0, below));
        let top = transformed(stack, &Vec3::new(0.0, 0.0, above));
        let mut radius_vector =
            transformed(stack, &Vec3::new(f32::from(cylinder.radius), 0.0, below));
        subtract_assign(&mut radius_vector, &bottom);
        let mut axis = Vec3::ZERO;
        subtract(&mut axis, &bottom, &top);
        normalize(&mut axis);
        let mut relative = Vec3::ZERO;
        subtract(&mut relative, centre, &bottom);
        let along = dot(&axis, &relative);
        let missed = radius < along
            || {
                subtract(&mut relative, centre, &top);
                radius < -dot(&axis, &relative)
            }
            || {
                let relative = Vec3::new(
                    centre.x - (bottom.x + axis.x * along),
                    centre.y - (bottom.y + axis.y * along),
                    centre.z - (bottom.z + axis.z * along),
                );
                let away = length(&relative);
                length(&radius_vector) < away - radius
            };
        if !missed {
            return i32::from(cylinder.id);
        }
        stack.pop();
    }
    0
}

/// F7 \[fixed\]. The sphere against the spheres in their bones' space; the id
/// of the first sphere hit, 0 for none. The query point is taken into model
/// space once; each sphere's centre and a point one radius to its side go
/// through the bone's matrix alone (which replaces the stack), and the sphere
/// hits when the squared distance is at most `r² + R² + 2Rr` (touching is a
/// hit). A hit stores the sphere's index in `last_hit_sphere`.
///
/// # Panics
///
/// As the matrix stack, and as [`BoneMatrixList::matrix`].
#[doc(alias = "func_800B1D3C")]
#[allow(clippy::too_many_arguments)]
pub fn sphere_hits_bone_spheres(
    stack: &mut MatrixStack,
    last_hit_sphere: &mut i16,
    volumes: &ModelHitVolumes,
    pose: &VolumePose<'_>,
    bones: &BoneMatrixList,
    centre: &Vec3,
    radius: f32,
    mask: u32,
) -> i32 {
    stack.reset_to_identity();
    stack.apply_inverse_transform(Some(pose.position), Some(pose.rotation), pose.scale, None);
    let local = transformed(stack, centre);
    let radius = radius / pose.scale;
    for (index, sphere) in volumes.spheres.iter().enumerate() {
        if masked(mask, sphere.id) {
            continue;
        }
        let radius_squared = radius * radius;
        let sphere_centre = point_of(&sphere.centre);
        let sphere_edge = Vec3::new(
            sphere_centre.x + f32::from(sphere.radius),
            sphere_centre.y,
            sphere_centre.z,
        );
        stack.reset_to(bones.matrix(i32::from(sphere.bone)));
        let place = transformed(stack, &sphere_centre);
        let edge = transformed(stack, &sphere_edge);
        let mut radius_vector = Vec3::ZERO;
        subtract(&mut radius_vector, &edge, &place);
        let sphere_radius_squared = length_squared(&radius_vector);
        let sphere_radius = sphere_radius_squared.sqrt();
        if distance_squared(&place, &local)
            <= radius_squared + sphere_radius_squared + (sphere_radius + sphere_radius) * radius
        {
            *last_hit_sphere = index as i16;
            return i32::from(sphere.id);
        }
    }
    0
}

/// F8 \[fixed\]. The sphere against the model's hit volumes: the spheres, then
/// the boxes, then the cylinders, each per bone when the model's marker has a
/// skeleton and in model space when it has none. A hit answers the volume's id
/// and writes the up vector into `normal`. The answer 0 is a miss.
///
/// With a skeleton the matrix stack is set to the model's placement first and
/// the model matrix taken from it (the bone box and cylinder tests start from
/// it). `last_hit_sphere` of [`Collision`](super::Collision) is written by the sphere tests.
///
/// # Panics
///
/// If the model has no hit volumes (the original reads through its NULL
/// section: [`ModelWorld::hit_volumes`]), if the marker's bone list has no
/// matrix for a volume's bone, and as the matrix stack.
#[doc(alias = "func_800B1F8C")]
pub fn sphere_hits_model<W>(
    world: &mut W,
    model: &PosedModel<'_>,
    centre: &Vec3,
    radius: f32,
    normal: &mut Vec3,
    mask: u32,
) -> i32
where
    W: ActorWorld + CollisionState + EngineWorld + ModelWorld + ModelRenderWorld,
{
    let volumes = world.hit_volumes(model.model);
    let skeleton = model
        .actor
        .and_then(|marker| world.markers().get(marker).bone_matrices);
    let pose = VolumePose {
        position: model.position,
        rotation: model.rotation,
        scale: model.scale,
    };
    let bones = skeleton.map(|matrices| world.bone_matrix_list(matrices));
    let mut last_hit_sphere = world.collision().last_hit_sphere;
    let hit = {
        let stack = world.matrix_stack_mut();
        match &bones {
            Some(bones) => {
                stack.reset_to_identity();
                stack.apply_transform(Some(pose.position), Some(pose.rotation), pose.scale, None);
                let mut model_matrix = Mat4::default();
                stack.get(&mut model_matrix);
                let mut hit = sphere_hits_bone_spheres(
                    stack,
                    &mut last_hit_sphere,
                    &volumes,
                    &pose,
                    bones,
                    centre,
                    radius,
                    mask,
                );
                if hit == 0 {
                    hit = sphere_hits_bone_boxes(
                        stack,
                        &volumes,
                        &model_matrix,
                        bones,
                        centre,
                        radius,
                        mask,
                    );
                }
                if hit == 0 {
                    hit = sphere_hits_bone_cylinders(
                        stack,
                        &volumes,
                        &model_matrix,
                        bones,
                        centre,
                        radius,
                        mask,
                    );
                }
                hit
            }
            None => {
                let mut hit = sphere_hits_spheres(
                    stack,
                    &mut last_hit_sphere,
                    &volumes,
                    &pose,
                    centre,
                    radius,
                    mask,
                );
                if hit == 0 {
                    hit = sphere_hits_boxes(stack, &volumes, &pose, centre, radius, mask);
                }
                if hit == 0 {
                    hit = sphere_hits_cylinders(stack, &volumes, &pose, centre, radius, mask);
                }
                hit
            }
        }
    };
    world.collision_mut().last_hit_sphere = last_hit_sphere;
    if hit != 0 {
        set(normal, 0.0, 1.0, 0.0);
    }
    hit
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity_pose<'a>(origin: &'a Vec3, turn: &'a Vec3) -> VolumePose<'a> {
        VolumePose {
            position: origin,
            rotation: turn,
            scale: 1.0,
        }
    }

    fn bones_of(count: usize) -> BoneMatrixList {
        let mut identity = Mat4::default();
        for i in 0..4 {
            identity.rows[i][i] = 1.0;
        }
        BoneMatrixList::from_parts(identity, vec![identity; count], count, None)
    }

    #[test]
    fn the_id_zero_tests_bit_31_of_the_mask() {
        assert!(masked(1 << 31, 0));
        assert!(!masked(!(1 << 31), 0));
        assert!(masked(1, 1));
        assert!(masked(1 << 7, 8));
        assert!(!masked(1 << 7, 9));
        // The shift is modulo 32: id 33 is bit 0 again.
        assert!(masked(1, 33));
    }

    #[test]
    fn a_sphere_touching_a_box_misses_it() {
        let volumes = ModelHitVolumes {
            boxes: vec![ModelHitBox {
                min: ShortVec3::new(-10, -10, -10),
                max: ShortVec3::new(10, 10, 10),
                id: 3,
                ..ModelHitBox::default()
            }],
            ..ModelHitVolumes::default()
        };
        let (origin, turn) = (Vec3::ZERO, Vec3::ZERO);
        let pose = identity_pose(&origin, &turn);
        let mut stack = MatrixStack::new();
        // The sphere's lower edge is at the box's upper face.
        let touching = Vec3::new(0.0, 15.0, 0.0);
        assert_eq!(
            sphere_hits_boxes(&mut stack, &volumes, &pose, &touching, 5.0, 0),
            0
        );
        let overlapping = Vec3::new(0.0, 14.0, 0.0);
        assert_eq!(
            sphere_hits_boxes(&mut stack, &volumes, &pose, &overlapping, 5.0, 0),
            3
        );
        // The mask skips the box (id 3 is bit 2).
        assert_eq!(
            sphere_hits_boxes(&mut stack, &volumes, &pose, &overlapping, 5.0, 1 << 2),
            0
        );
    }

    #[test]
    fn a_bone_hit_leaves_the_bones_matrix_pushed_and_a_miss_pops_it() {
        let volumes = ModelHitVolumes {
            boxes: vec![ModelHitBox {
                min: ShortVec3::new(-10, -10, -10),
                max: ShortVec3::new(10, 10, 10),
                id: 1,
                bone: 0,
                ..ModelHitBox::default()
            }],
            ..ModelHitVolumes::default()
        };
        let bones = bones_of(1);
        let mut model_matrix = Mat4::default();
        for i in 0..4 {
            model_matrix.rows[i][i] = 1.0;
        }
        let mut stack = MatrixStack::new();
        stack.reset_to_identity();
        let before = stack.top_index();
        let miss = sphere_hits_bone_boxes(
            &mut stack,
            &volumes,
            &model_matrix,
            &bones,
            &Vec3::new(100.0, 0.0, 0.0),
            1.0,
            0,
        );
        assert_eq!((miss, stack.top_index()), (0, before));
        let hit = sphere_hits_bone_boxes(
            &mut stack,
            &volumes,
            &model_matrix,
            &bones,
            &Vec3::ZERO,
            1.0,
            0,
        );
        assert_eq!((hit, stack.top_index()), (1, before + 1));
        // Every further hit grows the stack by one more.
        sphere_hits_bone_boxes(
            &mut stack,
            &volumes,
            &model_matrix,
            &bones,
            &Vec3::ZERO,
            1.0,
            0,
        );
        assert_eq!(stack.top_index(), before + 2);
    }

    #[test]
    fn the_sphere_test_stores_the_index_of_the_sphere_hit() {
        let sphere = |x: i16, id: u8| ModelHitSphere {
            radius: 5,
            centre: ShortVec3::new(x, 0, 0),
            id,
            ..ModelHitSphere::default()
        };
        let volumes = ModelHitVolumes {
            spheres: vec![sphere(100, 1), sphere(0, 2), sphere(0, 3)],
            ..ModelHitVolumes::default()
        };
        let (origin, turn) = (Vec3::ZERO, Vec3::ZERO);
        let pose = identity_pose(&origin, &turn);
        let mut stack = MatrixStack::new();
        let mut last = -1;
        assert_eq!(
            sphere_hits_spheres(&mut stack, &mut last, &volumes, &pose, &Vec3::ZERO, 1.0, 0),
            2
        );
        assert_eq!(last, 1);
        // Touching is a miss for the model-space sphere test.
        let mut last = -1;
        assert_eq!(
            sphere_hits_spheres(
                &mut stack,
                &mut last,
                &volumes,
                &pose,
                &Vec3::new(6.0, 0.0, 0.0),
                1.0,
                0
            ),
            0
        );
        assert_eq!(last, -1);
    }

    #[test]
    fn a_bone_cylinder_hit_leaves_the_matrix_pushed_and_a_miss_pops_it() {
        let volumes = ModelHitVolumes {
            cylinders: vec![ModelHitCylinder {
                radius: 5,
                height: 10,
                id: 2,
                bone: 0,
                ..ModelHitCylinder::default()
            }],
            ..ModelHitVolumes::default()
        };
        let bones = bones_of(1);
        let mut identity = Mat4::default();
        for i in 0..4 {
            identity.rows[i][i] = 1.0;
        }
        let mut stack = MatrixStack::new();
        stack.reset_to_identity();
        let miss = sphere_hits_bone_cylinders(
            &mut stack,
            &volumes,
            &identity,
            &bones,
            &Vec3::new(50.0, 0.0, 0.0),
            1.0,
            0,
        );
        assert_eq!((miss, stack.top_index()), (0, 0));
        let hit = sphere_hits_bone_cylinders(
            &mut stack,
            &volumes,
            &identity,
            &bones,
            &Vec3::new(1.0, 0.0, 0.0),
            1.0,
            0,
        );
        assert_eq!((hit, stack.top_index()), (2, 1));
    }

    #[test]
    fn a_face_pair_misses_on_either_side_and_touching_is_outside() {
        let (corner, other) = (Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -4.0));
        // The normal points from `other` to `corner` (up the z axis).
        assert!(outside_face(
            &Vec3::new(0.0, 0.0, 3.0),
            3.0,
            &corner,
            &other
        ));
        assert!(!outside_face(
            &Vec3::new(0.0, 0.0, 2.5),
            3.0,
            &corner,
            &other
        ));
        // Behind the face at `other`: a radius or more below it.
        assert!(outside_face(
            &Vec3::new(0.0, 0.0, -7.0),
            3.0,
            &corner,
            &other
        ));
        assert!(!outside_face(
            &Vec3::new(0.0, 0.0, -6.5),
            3.0,
            &corner,
            &other
        ));
    }

    #[test]
    fn the_bone_sphere_test_hits_at_equality_and_replaces_the_stack() {
        let sphere = |id: u8| ModelHitSphere {
            radius: 3,
            id,
            bone: 0,
            ..ModelHitSphere::default()
        };
        let volumes = ModelHitVolumes {
            spheres: vec![sphere(4)],
            ..ModelHitVolumes::default()
        };
        let bones = bones_of(1);
        let (origin, turn) = (Vec3::ZERO, Vec3::ZERO);
        let pose = identity_pose(&origin, &turn);
        let mut stack = MatrixStack::new();
        stack.reset_to_identity();
        stack.push_product(&Mat4::default(), &Mat4::default());
        let mut last = -1;
        // The distance 5 equals r + R (2 + 3): a hit.
        let hit = sphere_hits_bone_spheres(
            &mut stack,
            &mut last,
            &volumes,
            &pose,
            &bones,
            &Vec3::new(3.0, 4.0, 0.0),
            2.0,
            0,
        );
        assert_eq!((hit, last, stack.top_index()), (4, 0, 0));
        // Just beyond: a miss.
        let miss = sphere_hits_bone_spheres(
            &mut stack,
            &mut last,
            &volumes,
            &pose,
            &bones,
            &Vec3::new(3.0, 4.0, 1.0),
            2.0,
            0,
        );
        assert_eq!(miss, 0);
    }

    #[test]
    fn the_place_of_a_sphere_is_none_without_the_id() {
        let volumes = ModelHitVolumes::default();
        let (origin, turn) = (Vec3::ZERO, Vec3::ZERO);
        let pose = identity_pose(&origin, &turn);
        let mut stack = MatrixStack::new();
        assert!(hit_sphere_place(&mut stack, &volumes, 1, &pose, &bones_of(1)).is_none());
    }
}
