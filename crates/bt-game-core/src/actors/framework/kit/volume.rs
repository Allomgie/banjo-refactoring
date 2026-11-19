//! `su/baddie/volume.c` (random points on a model's hit volumes): wave 4a,
//! group 1 (`presentation.md`, F67, C43). Step K1-c1b ports
//! `subaddievolume_entrypoint_0` ([`surface_points`]).
//!
//! - **\[E\]** The model's hit volumes (the section [`Section::AtOffset14`])
//!   are ROM content. The section is a header of three counts (boxes,
//!   cylinders, spheres), then the boxes, the cylinders and the spheres back to
//!   back. [`HitVolumes::decode`] reads it; the world's
//!   [`HitVolumeWorld::hit_volumes`] hands out the decoded volumes of a section
//!   handle (the owner is `bt_game`'s model service, which holds the asset's
//!   bytes).
//! - **\[E\]** The original takes the number of points as its fourth
//!   parameter and writes them through a pointer; the port takes the slice
//!   the points go into, and its length is the count (the plan's signature,
//!   F67). The original's `NULL` actor (result 0) is the caller's test: the
//!   port always has an actor.
//! - **\[E\]** The matrix stack is the engine's (`EngineWorld::matrix_stack_mut`):
//!   the function resets its top matrix to the identity, builds the actor's
//!   matrix there and copies it into a local; per point it pushes the product
//!   of that copy and the bone's matrix, places the volume in it, transforms
//!   the point and pops the matrix again. The stack is left one deeper when the
//!   count is reached inside a volume (the original returns before the pop).
//! - **\[E\]** The volumes are visited from the last box to the first, then the
//!   cylinders, then the spheres, each list backwards; `cursor` keeps the next
//!   volume between calls and wraps to 0 at the end of the list. A caller
//!   without a cursor passes a throwaway 0, which is what the original's `NULL`
//!   does.
//! - **\[G\]** A hit-volume section without any volume makes the original
//!   read the sphere list in front of its start (a sphere at index -1). The
//!   port panics ("surface points: the hit-volume section has no volume").
//!   Glitch candidate; no model of the game has such a section (not checked).
//! - **\[G\]** A negative cursor makes the original read the box list in front
//!   of its start; the port panics ("surface points: negative cursor"). The
//!   cursor is the kind's own and only holds what the function stored.
//! - **\[G\]** With a count above 0 and a `per_volume` of 0 or less the original
//!   walks the volumes for ever (no point is ever written, so the count is
//!   never reached); the port panics ("surface points: per_volume must be
//!   positive") instead of hanging. Not narrowed by the plan; the callers pass
//!   constants (not checked).
//! - **\[A\]** A bone outside the model's matrices reads beside the block of
//!   matrices in the original; the port's world answers (or panics) as it
//!   does for any bone.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::metrics::{bone_matrices_of, hit_volumes_of, sphere_centre};
use crate::actors::framework::world::{
    ActorWorld, EngineWorld, ModelRenderWorld, ModelSectionRef, ModelWorld,
};
#[cfg(doc)]
use bt_assets::model::Section;
use bt_core::math::matrix::Mat4;
use bt_core::math::matrix_stack::MatrixStack;
use bt_core::math::rng::Rng;
use bt_core::math::scalar::min_i32;
use bt_core::math::vec3::{
    ShortVec3, Vec3, add_assign, set_direction, set_xz_direction, short_to_float,
};

/// The largest angle the random directions draw (degrees; the original's
/// constant 359, never 360).
const MAX_ANGLE: f32 = 359.0;

/// A box of a model's hit volumes (0x18 bytes in the section).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HitBox {
    /// The smallest corner, in the box's own space.
    pub min: [i16; 3],
    /// The largest corner.
    pub max: [i16; 3],
    /// The box's position in its bone's space.
    pub position: ShortVec3,
    /// The box's rotation, in half degrees.
    pub rotation: [u8; 3],
    /// The bone the box moves with; -1 for the model's base.
    pub bone: i8,
}

/// A cylinder of a model's hit volumes (0x10 bytes in the section).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HitCylinder {
    /// The radius.
    pub radius: i16,
    /// The height (centred on the cylinder's position).
    pub height: i16,
    /// The cylinder's position in its bone's space.
    pub position: ShortVec3,
    /// The cylinder's rotation, in half degrees.
    pub rotation: [u8; 3],
    /// The bone the cylinder moves with; -1 for the model's base.
    pub bone: i8,
}

/// A sphere of a model's hit volumes (0xC bytes in the section).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HitSphere {
    /// The radius.
    pub radius: i16,
    /// The sphere's centre in its bone's space.
    pub position: ShortVec3,
    /// The bone the sphere moves with; -1 for the model's base.
    pub bone: i8,
}

/// A model's hit volumes: the section [`Section::AtOffset14`], decoded.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HitVolumes {
    /// The boxes, in the section's order.
    pub boxes: Vec<HitBox>,
    /// The cylinders, in the section's order.
    pub cylinders: Vec<HitCylinder>,
    /// The spheres, in the section's order.
    pub spheres: Vec<HitSphere>,
}

impl HitVolumes {
    /// The size of the section's header (three counts and padding).
    pub const HEADER_SIZE: usize = 8;
    /// The size of a box in the section.
    pub const BOX_SIZE: usize = 0x18;
    /// The size of a cylinder in the section.
    pub const CYLINDER_SIZE: usize = 0x10;
    /// The size of a sphere in the section.
    pub const SPHERE_SIZE: usize = 0xC;

    /// Reads the volumes of a section's bytes (big-endian, as the original's
    /// memory).
    ///
    /// # Panics
    ///
    /// If a count is negative or the bytes are shorter than the counts say.
    pub fn decode(bytes: &[u8]) -> HitVolumes {
        let half = |at: usize| i16::from_be_bytes([bytes[at], bytes[at + 1]]);
        let count = |at: usize| {
            usize::try_from(half(at)).expect("hit volumes: a count of volumes is negative")
        };
        let (boxes, cylinders, spheres) = (count(0), count(2), count(4));
        let position = |at: usize| ShortVec3 {
            x: half(at),
            y: half(at + 2),
            z: half(at + 4),
        };
        let box_at = HitVolumes::HEADER_SIZE;
        let cylinder_at = box_at + boxes * HitVolumes::BOX_SIZE;
        let sphere_at = cylinder_at + cylinders * HitVolumes::CYLINDER_SIZE;
        HitVolumes {
            boxes: (0..boxes)
                .map(|n| {
                    let at = box_at + n * HitVolumes::BOX_SIZE;
                    HitBox {
                        min: [half(at), half(at + 2), half(at + 4)],
                        max: [half(at + 6), half(at + 8), half(at + 0xA)],
                        position: position(at + 0xC),
                        rotation: [bytes[at + 0x12], bytes[at + 0x13], bytes[at + 0x14]],
                        bone: bytes[at + 0x16] as i8,
                    }
                })
                .collect(),
            cylinders: (0..cylinders)
                .map(|n| {
                    let at = cylinder_at + n * HitVolumes::CYLINDER_SIZE;
                    HitCylinder {
                        radius: half(at),
                        height: half(at + 2),
                        position: position(at + 4),
                        rotation: [bytes[at + 0xA], bytes[at + 0xB], bytes[at + 0xC]],
                        bone: bytes[at + 0xE] as i8,
                    }
                })
                .collect(),
            spheres: (0..spheres)
                .map(|n| {
                    let at = sphere_at + n * HitVolumes::SPHERE_SIZE;
                    HitSphere {
                        radius: half(at),
                        position: position(at + 2),
                        bone: bytes[at + 9] as i8,
                    }
                })
                .collect(),
        }
    }

    /// The number of volumes.
    pub fn len(&self) -> usize {
        self.boxes.len() + self.cylinders.len() + self.spheres.len()
    }

    /// Whether there is no volume.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The volume of a cursor: the boxes from the last to the first, then the
    /// cylinders, then the spheres, each list backwards.
    fn visited(&self, index: usize) -> Volume<'_> {
        let (boxes, cylinders) = (self.boxes.len(), self.cylinders.len());
        if index < boxes {
            Volume::Box(&self.boxes[boxes - index - 1])
        } else if index < boxes + cylinders {
            Volume::Cylinder(&self.cylinders[boxes + cylinders - index - 1])
        } else {
            Volume::Sphere(&self.spheres[self.len() - index - 1])
        }
    }
}

/// What the model service adds for the volumes: the decoded hit volumes of a
/// section handle. The owner is `bt_game`'s model service (it holds the model
/// asset's bytes; [`HitVolumes::decode`] reads them).
pub trait HitVolumeWorld {
    /// The hit volumes of a model's section [`Section::AtOffset14`], as
    /// [`hit_volumes_of`] hands it out.
    fn hit_volumes(&mut self, section: ModelSectionRef) -> HitVolumes;
}

/// One volume of a model.
#[derive(Clone, Copy)]
enum Volume<'a> {
    Box(&'a HitBox),
    Cylinder(&'a HitCylinder),
    Sphere(&'a HitSphere),
}

impl Volume<'_> {
    /// The bone the volume moves with.
    fn bone(&self) -> i8 {
        match self {
            Volume::Box(volume) => volume.bone,
            Volume::Cylinder(volume) => volume.bone,
            Volume::Sphere(volume) => volume.bone,
        }
    }

    /// A random point on the volume, in its own space.
    fn point(&self, rng: &mut Rng) -> Vec3 {
        match self {
            Volume::Box(volume) => box_point(rng, volume),
            Volume::Cylinder(volume) => cylinder_point(rng, volume),
            Volume::Sphere(volume) => sphere_point(rng, volume),
        }
    }
}

/// A volume's rotation in degrees from its half degrees.
fn rotation_of(rotation: [u8; 3]) -> Vec3 {
    Vec3 {
        x: f32::from(rotation[0]) * 2.0,
        y: f32::from(rotation[1]) * 2.0,
        z: f32::from(rotation[2]) * 2.0,
    }
}

/// A volume's position as floats.
fn position_of(position: &ShortVec3) -> Vec3 {
    let mut out = Vec3::default();
    short_to_float(&mut out, position);
    out
}

/// Places the volume in the bone's space on the stack's top matrix: a box
/// turns about its position, a cylinder is moved to it and turned (its pitch
/// 90 degrees more, so that its axis is the height), a sphere is moved to its
/// centre.
fn place_volume(stack: &mut MatrixStack, volume: &Volume<'_>) {
    match volume {
        Volume::Box(volume) => {
            let position = position_of(&volume.position);
            stack.rotate_about_point(&position, &rotation_of(volume.rotation));
        }
        Volume::Cylinder(volume) => {
            let position = position_of(&volume.position);
            let mut rotation = rotation_of(volume.rotation);
            rotation.x += 90.0;
            stack.translate_then_rotate(&position, &rotation);
        }
        Volume::Sphere(volume) => {
            let position = position_of(&volume.position);
            stack.translate(position.x, position.y, position.z);
        }
    }
}

/// Writes up to `points.len()` random points on the surfaces of the actor's
/// hit volumes, `per_volume` points on each volume in turn, and returns how
/// many it wrote; the points are in the world. The volumes come from the
/// actor's model (boxes, cylinders and spheres, visited from the last of each
/// list on); `cursor` keeps the next volume between calls. An actor that is
/// not drawn in this frame gets -1 and no point. An actor without bone
/// matrices or without hit volumes gets `min(3 * per_volume, count)` points on
/// its bounding sphere instead.
///
/// The matrix stack is used and, when the count is reached inside a volume,
/// left one matrix deeper (see the module's documentation).
///
/// # Panics
///
/// For a section without any volume, a negative cursor, or a `per_volume` of
/// 0 or less with points to write (all three: see the module's documentation),
/// and as the matrix stack and the random numbers do for their traps.
#[doc(alias = "subaddievolume_entrypoint_0")]
pub fn surface_points<W>(
    world: &mut W,
    actor: ActorIndex,
    points: &mut [Vec3],
    per_volume: i32,
    cursor: &mut i32,
) -> i32
where
    W: ActorWorld + EngineWorld + ModelWorld + ModelRenderWorld + HitVolumeWorld,
{
    if !world.actors().get(actor).activity.drawn_this_frame() {
        return -1;
    }
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker");
    let section = hit_volumes_of(world, marker);
    let matrices = bone_matrices_of(world.framework(), actor);
    let (Some(section), Some(matrices)) = (section, matrices) else {
        return sphere_fallback_points(world, actor, points, per_volume);
    };
    let volumes = world.hit_volumes(section);
    let mut index = first_volume(&volumes, *cursor, per_volume, points.len());
    let (position, scale, rotation) = {
        let this = world.actors().get(actor);
        (this.position, this.scale, this.drawn_rotation())
    };
    let mut pose = Mat4::default();
    {
        let stack = world.matrix_stack_mut();
        stack.reset_to_identity();
        stack.apply_transform(Some(&position), Some(&rotation), scale, None);
        stack.get(&mut pose);
    }
    let mut written = 0;
    while written < points.len() {
        *cursor = index as i32 + 1;
        let volume = volumes.visited(index);
        for _ in 0..per_volume {
            let bone = world.bone_matrix(Some(matrices), i32::from(volume.bone()));
            let stack = world.matrix_stack_mut();
            stack.push_product(&pose, &bone);
            place_volume(stack, &volume);
            let drawn = volume.point(world.rng_mut());
            world
                .matrix_stack_mut()
                .transform_point(&mut points[written], &drawn);
            written += 1;
            if written >= points.len() {
                return written as i32;
            }
            world.matrix_stack_mut().pop();
        }
        index += 1;
        if index >= volumes.len() {
            index = 0;
        }
    }
    written as i32
}

/// The volume the walk starts at: the cursor, or the first volume when the
/// cursor is at the end of the list.
///
/// # Panics
///
/// For a section without any volume, a negative cursor, or a `per_volume` of 0
/// or less with points to write (the three glitch candidates of the module's
/// documentation).
fn first_volume(volumes: &HitVolumes, cursor: i32, per_volume: i32, count: usize) -> usize {
    assert!(
        !volumes.is_empty(),
        "surface points: the hit-volume section has no volume"
    );
    assert!(
        per_volume > 0 || count == 0,
        "surface points: per_volume must be positive"
    );
    let index = usize::try_from(cursor).expect("surface points: negative cursor");
    if index >= volumes.len() { 0 } else { index }
}

/// The points on the actor's bounding sphere, for an actor without volumes:
/// `min(3 * per_volume, count)` random directions at the sphere's radius,
/// moved to its centre.
fn sphere_fallback_points<W>(
    world: &mut W,
    actor: ActorIndex,
    points: &mut [Vec3],
    per_volume: i32,
) -> i32
where
    W: ActorWorld + EngineWorld + ModelWorld,
{
    let count = min_i32(per_volume.wrapping_mul(3), points.len() as i32);
    let mut centre = Vec3::default();
    let radius = sphere_centre(world, actor, Some(&mut centre));
    for point in points.iter_mut().take(usize::try_from(count).unwrap_or(0)) {
        let rng = world.rng_mut();
        let pitch = rng.next_float_in(0.0, MAX_ANGLE);
        let yaw = rng.next_float_in(0.0, MAX_ANGLE);
        set_direction(point, pitch, yaw, radius);
        add_assign(point, &centre);
    }
    count
}

/// A random point on the surface of a box, in the box's own space: each
/// coordinate drawn between the corners, then one axis (drawn) pinned to its
/// smaller or larger corner (a coin).
fn box_point(rng: &mut Rng, volume: &HitBox) -> Vec3 {
    let mut point = [0.0f32; 3];
    for (k, coordinate) in point.iter_mut().enumerate() {
        *coordinate = rng.next_float_in(f32::from(volume.min[k]), f32::from(volume.max[k]));
    }
    let axis = rng.next_int_in(0, 3) as usize;
    point[axis] = if rng.chance(0.5) {
        f32::from(volume.min[axis])
    } else {
        f32::from(volume.max[axis])
    };
    Vec3 {
        x: point[0],
        y: point[1],
        z: point[2],
    }
}

/// A random point on the side of a cylinder, in the cylinder's own space: a
/// random direction in the horizontal plane at the radius, at a random height.
fn cylinder_point(rng: &mut Rng, volume: &HitCylinder) -> Vec3 {
    let mut point = Vec3::default();
    let angle = rng.next_float_in(0.0, MAX_ANGLE);
    set_xz_direction(&mut point, angle, f32::from(volume.radius));
    let height = f32::from(volume.height);
    point.y = rng.next_float_in(height * -0.5, height * 0.5);
    point
}

/// A random point on a sphere, relative to its centre: a random direction at
/// the radius.
fn sphere_point(rng: &mut Rng, volume: &HitSphere) -> Vec3 {
    let mut point = Vec3::default();
    let pitch = rng.next_float_in(0.0, MAX_ANGLE);
    let yaw = rng.next_float_in(0.0, MAX_ANGLE);
    set_direction(&mut point, pitch, yaw, f32::from(volume.radius));
    point
}

#[cfg(test)]
mod tests {
    use super::*;

    fn volumes(boxes: usize, cylinders: usize, spheres: usize) -> HitVolumes {
        HitVolumes {
            boxes: (0..boxes)
                .map(|n| HitBox {
                    bone: n as i8,
                    ..HitBox::default()
                })
                .collect(),
            cylinders: (0..cylinders)
                .map(|n| HitCylinder {
                    bone: n as i8,
                    ..HitCylinder::default()
                })
                .collect(),
            spheres: (0..spheres)
                .map(|n| HitSphere {
                    bone: n as i8,
                    ..HitSphere::default()
                })
                .collect(),
        }
    }

    #[test]
    fn the_section_is_decoded_from_its_header_and_the_three_lists() {
        let mut bytes = vec![0u8; 8 + 0x18 + 2 * 0x10 + 0xC];
        bytes[0..6].copy_from_slice(&[0, 1, 0, 2, 0, 1]);
        let put = |bytes: &mut Vec<u8>, at: usize, values: &[i16]| {
            for (i, v) in values.iter().enumerate() {
                bytes[at + 2 * i..at + 2 * i + 2].copy_from_slice(&v.to_be_bytes());
            }
        };
        // The box: min, max, position, rotation, bone.
        put(&mut bytes, 8, &[-1, -2, -3, 4, 5, 6, 7, 8, 9]);
        bytes[8 + 0x12..8 + 0x15].copy_from_slice(&[10, 11, 12]);
        bytes[8 + 0x16] = 0xFF;
        // The cylinders: radius, height, position, rotation, bone.
        for (n, base) in [(0, 8 + 0x18), (1, 8 + 0x18 + 0x10)] {
            put(&mut bytes, base, &[100 + n, 200 + n, 1, 2, 3]);
            bytes[base + 0xA..base + 0xD].copy_from_slice(&[13, 14, 15]);
            bytes[base + 0xE] = 2 + n as u8;
        }
        // The sphere: radius, position, bone.
        let sphere = 8 + 0x18 + 0x20;
        put(&mut bytes, sphere, &[300, -4, -5, -6]);
        bytes[sphere + 9] = 5;
        let decoded = HitVolumes::decode(&bytes);
        assert_eq!(
            decoded.boxes,
            [HitBox {
                min: [-1, -2, -3],
                max: [4, 5, 6],
                position: ShortVec3 { x: 7, y: 8, z: 9 },
                rotation: [10, 11, 12],
                bone: -1,
            }]
        );
        assert_eq!(decoded.cylinders.len(), 2);
        assert_eq!(
            decoded.cylinders[1],
            HitCylinder {
                radius: 101,
                height: 201,
                position: ShortVec3 { x: 1, y: 2, z: 3 },
                rotation: [13, 14, 15],
                bone: 3,
            }
        );
        assert_eq!(
            decoded.spheres,
            [HitSphere {
                radius: 300,
                position: ShortVec3 {
                    x: -4,
                    y: -5,
                    z: -6
                },
                bone: 5,
            }]
        );
    }

    #[test]
    fn the_volumes_are_visited_backwards_boxes_then_cylinders_then_spheres() {
        let all = volumes(2, 2, 2);
        let visited: Vec<(char, i8)> = (0..6)
            .map(|index| match all.visited(index) {
                Volume::Box(volume) => ('b', volume.bone),
                Volume::Cylinder(volume) => ('c', volume.bone),
                Volume::Sphere(volume) => ('s', volume.bone),
            })
            .collect();
        assert_eq!(
            visited,
            [('b', 1), ('b', 0), ('c', 1), ('c', 0), ('s', 1), ('s', 0)]
        );
    }

    #[test]
    fn the_walk_starts_at_the_cursor_and_wraps_at_the_end_of_the_list() {
        let all = volumes(1, 1, 1);
        assert_eq!(first_volume(&all, 0, 1, 5), 0);
        assert_eq!(first_volume(&all, 2, 1, 5), 2);
        assert_eq!(first_volume(&all, 3, 1, 5), 0);
        assert_eq!(first_volume(&all, i32::MAX, 1, 5), 0);
        // Without points to write a per_volume of 0 is no stop.
        assert_eq!(first_volume(&all, 1, 0, 0), 1);
    }

    #[test]
    #[should_panic(expected = "surface points: the hit-volume section has no volume")]
    fn a_section_without_a_volume_stops() {
        first_volume(&volumes(0, 0, 0), 0, 1, 1);
    }

    #[test]
    #[should_panic(expected = "surface points: negative cursor")]
    fn a_negative_cursor_stops() {
        first_volume(&volumes(1, 0, 0), -1, 1, 1);
    }

    #[test]
    #[should_panic(expected = "surface points: per_volume must be positive")]
    fn a_walk_that_never_ends_stops() {
        first_volume(&volumes(1, 0, 0), 0, 0, 1);
    }
}
