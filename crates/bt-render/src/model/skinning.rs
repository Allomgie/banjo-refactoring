//! CPU skinning of a model's vertices: the "anim" section holds, for each bone
//! that moves vertices, their positions (and normals) in the bone's space.
//! Posing the model transforms them with the bone's matrix and scatters them
//! into the instance's vertex list.
//!
//! Ported from `overlays/db/anim.c` (decomp `dd255b2`), both functions. The
//! model renderer (`core2/1EB5E70.c`) calls the one with normals when the
//! model has them and the other otherwise; the actor animation code
//! (`core2/1EDB4D0.c`) calls the one without.
//!
//! | Original | Rust |
//! |---|---|
//! | `dbanim_entrypoint_0` | [`SkinningSection::pose_vertices`] |
//! | `dbanim_entrypoint_1` | [`SkinningSection::pose_vertices_with_normals`] |
//!
//! # The data
//!
//! The section ([`SkinningSection`]) is a halfword that says whether the groups
//! carry normals, a halfword that counts the groups, and the groups one after
//! the other. A group ([`SkinGroup`]) is the bone whose matrix moves it, the
//! number of its points and the number of its normals, the points (three
//! halfwords each), the normals (three signed bytes and a pad byte each, if
//! the section has them), and a list of halfword vertex numbers: the
//! vertices that take the first point, `-1`, the vertices of the second point,
//! `-1` and so on, ended by any value below `-1`. The section is ROM content:
//! it is an argument.
//!
//! # What the callees are
//!
//! - `func_800ADE2C`, the matrix of a bone, is [`BoneMatrixList::matrix`].
//! - `func_800B2190` and `func_800B2344`, the vertices of a list and their
//!   number, are [`VertexList`].
//! - `func_80100480`, the scratch buffer of a slot, is [`ScratchBuffers`] and
//!   the request that [`SkinningEnvironment::scratch_requested`] reports.
//! - `func_80116568` and `func_801163B0`, the transforms of a run of points and
//!   of normals (assembly of `core2/1EEFCA0`), are ported in
//!   [`point_transforms`]. The posing reaches them
//!   through [`SkinningEnvironment::transform_points`] and
//!   [`SkinningEnvironment::transform_normals`], whose default methods call
//!   the ports; the oracle's environment replaces them by the stubs of the
//!   specification, so that each call is compared where the original makes
//!   it.
//! - `osWritebackDCache` is [`SkinningEnvironment::write_back_vertices`] and
//!   [`SkinningEnvironment::write_back_normals`].
//!
//! # Equivalence decisions
//!
//! - **The scratch buffers** are kept by the caller as [`ScratchBuffers`]: a
//!   buffer holds what the last use left in it (the original's buffers are heap
//!   blocks that persist, and are grown, never shrunk). The environment is told
//!   of each request, in the original's order, so that the call is compared.
//!   Allocation and the frame stamp of `func_80100480` disappear (D-20).
//! - **A group without points.** The assembly transform is a loop that runs
//!   once before it tests its count, so a group of 0 points would write one
//!   point past its buffer. The port panics (latent: a group has points).
//! - **The vertex numbers** index the model's list; one outside it is written
//!   past the list in the original and panics here (latent).
//! - **The points of a group** are read by the point after each `-1`; with
//!   more separators than points the original reads what the scratch buffer
//!   holds. The port reads the buffer's next entry, as the original does, and
//!   panics at the buffer's end (the buffer is at least as long as the group's
//!   points; latent).
//! - **A section without normals** passed to the entry that transforms them: the
//!   original reads the vertex numbers as normals. The port panics (the callers
//!   choose the entry by whether the model has normals).
//! - **The cache write-back** has no effect on a host; it is reported to the
//!   environment, with its size, where the original makes it.
//! - **Conversions.** The normals are stored as `(int)(normal * 127.0)` and the
//!   low byte, a conversion that stops (a panic) outside the `int` range.

use bt_assets::model::{ModelError, N64Vertex, VertexList};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::matrix::Mat4;
use bt_core::math::vec3::Vec3;

use super::bone_matrices::BoneMatrixList;
use super::point_transforms;
use super::section_bytes::SectionBytes;

/// The scratch slot of the points (three halfwords each), the first argument
/// of `func_80100480`.
pub const POINT_SCRATCH_SLOT: u8 = 4;
/// The scratch slot of the transformed normals (three floats each).
pub const NORMAL_SCRATCH_SLOT: u8 = 2;

/// The scale from a unit normal to the signed byte of the vertex list.
const NORMAL_BYTE_SCALE: f32 = 127.0;
/// The size of one entry of the normal buffer in bytes (the write-back's unit).
const NORMAL_ENTRY_BYTES: usize = 4;
/// The separator between the vertices of two points.
const NEXT_POINT: i16 = -1;

/// One group of the section: a bone and the points and normals it moves.
#[derive(Debug, Clone, PartialEq)]
pub struct SkinGroup {
    /// The bone whose matrix moves the group (-1 is the base matrix).
    pub bone: i16,
    /// The points, in the bone's space.
    pub points: Vec<[i16; 3]>,
    /// The normals as signed bytes, in the bone's space (none if the section
    /// has no normals: the counts of the group's header are not in the
    /// stream then).
    pub normals: Vec<[i8; 3]>,
    /// The vertex numbers: those of the first point, `-1`, those of the second
    /// and so on. The terminator is not part of the list.
    pub vertex_numbers: Vec<i16>,
}

/// The buffers of the scratch slots the skinning uses: the points
/// ([`POINT_SCRATCH_SLOT`]) and the normals ([`NORMAL_SCRATCH_SLOT`]). They
/// keep what the last use wrote.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScratchBuffers {
    points: Vec<[i16; 3]>,
    normals: Vec<Vec3>,
}

impl ScratchBuffers {
    /// Buffers that hold these entries.
    pub fn from_parts(points: Vec<[i16; 3]>, normals: Vec<Vec3>) -> ScratchBuffers {
        ScratchBuffers { points, normals }
    }

    /// The points buffer.
    pub fn points(&self) -> &[[i16; 3]] {
        &self.points
    }

    /// The normals buffer.
    pub fn normals(&self) -> &[Vec3] {
        &self.normals
    }

    /// The points buffer, grown to hold `count` points (it never shrinks).
    pub fn points_for(&mut self, count: usize) -> &mut [[i16; 3]] {
        grown(&mut self.points, count, [0; 3])
    }

    /// The normals buffer, grown to hold `count` normals (it never shrinks).
    pub fn normals_for(&mut self, count: usize) -> &mut [Vec3] {
        grown(&mut self.normals, count, Vec3::ZERO)
    }
}

/// What the posing asks of the rest of the game: the scratch requests, the two
/// transforms and the cache write-back. The transforms are ported
/// ([`point_transforms`]) and are the default methods; an environment
/// replaces them only to observe the calls (the oracle). The methods name the
/// originals in their doc and carry no alias (guide §5).
pub trait SkinningEnvironment {
    /// The original's `func_80100480(slot, count)`: the scratch buffer of
    /// `slot` is requested for `count` entries.
    fn scratch_requested(&mut self, slot: u8, count: usize);

    /// The original's `func_80116568`: transforms `points` by `matrix` and
    /// writes them to the start of `dest`, the points scratch buffer (at
    /// least as many entries as there are points).
    fn transform_points(&mut self, matrix: &Mat4, points: &[[i16; 3]], dest: &mut [[i16; 3]]) {
        point_transforms::transform_points(matrix, points, dest, count_word(points.len()));
    }

    /// The original's `func_80116568` called with the same buffer as source
    /// and destination: transforms the first `count` entries of `points`, the
    /// points scratch buffer, by `matrix` in place.
    fn transform_points_in_place(&mut self, matrix: &Mat4, count: usize, points: &mut [[i16; 3]]) {
        point_transforms::transform_points_in_place(matrix, points, count_word(count));
    }

    /// The original's `func_801163B0`: transforms the packed `normals` by the
    /// rotation of `matrix` and writes them, as unit vectors, to the start of
    /// `dest`, the normals scratch buffer (at least as many entries as there
    /// are normals).
    fn transform_normals(&mut self, matrix: &Mat4, normals: &[[i8; 3]], dest: &mut [Vec3]) {
        point_transforms::rotate_packed_normals(normals, matrix, dest, count_word(normals.len()));
    }

    /// The original's `osWritebackDCache` of the vertex list's vertices.
    fn write_back_vertices(&mut self, bytes: usize);

    /// The original's `osWritebackDCache` of the normals buffer.
    fn write_back_normals(&mut self, bytes: usize);
}

/// A model's skinning section.
#[derive(Debug, Clone, PartialEq)]
pub struct SkinningSection {
    has_normals: bool,
    groups: Vec<SkinGroup>,
}

impl SkinningSection {
    /// Reads the section from the bytes that start at it. The bytes may
    /// continue past the section.
    ///
    /// # Errors
    ///
    /// If a count is negative or the bytes end before a group does.
    pub fn parse(bytes: &[u8]) -> Result<SkinningSection, ModelError> {
        let bytes = SectionBytes(bytes);
        let has_normals = bytes.i16(0)? != 0;
        let group_count = bytes.i16(2)?;
        let mut groups = Vec::new();
        let mut at = 4;
        for _ in 0..group_count.max(0) {
            let point_count =
                usize::try_from(bytes.i16(at + 2)?).map_err(|_| ModelError::NegativeCount)?;
            let normal_count = bytes.i16(at + 4)?;
            let mut cursor = at + 6;
            let points = (0..point_count)
                .map(|i| {
                    let at = cursor + 6 * i;
                    Ok([bytes.i16(at)?, bytes.i16(at + 2)?, bytes.i16(at + 4)?])
                })
                .collect::<Result<_, ModelError>>()?;
            cursor += 6 * point_count;
            let mut normals = Vec::new();
            if has_normals {
                let normal_count =
                    usize::try_from(normal_count).map_err(|_| ModelError::NegativeCount)?;
                for i in 0..normal_count {
                    let at = cursor + 4 * i;
                    normals.push([bytes.i8(at)?, bytes.i8(at + 1)?, bytes.i8(at + 2)?]);
                    bytes.u8(at + 3)?;
                }
                cursor += 4 * normal_count;
            }
            let mut vertex_numbers = Vec::new();
            loop {
                let number = bytes.i16(cursor)?;
                cursor += 2;
                if number < NEXT_POINT {
                    break;
                }
                vertex_numbers.push(number);
            }
            groups.push(SkinGroup {
                bone: bytes.i16(at)?,
                points,
                normals,
                vertex_numbers,
            });
            at = cursor;
        }
        Ok(SkinningSection {
            has_normals,
            groups,
        })
    }

    /// The groups.
    pub fn groups(&self) -> &[SkinGroup] {
        &self.groups
    }

    /// Whether the groups carry normals.
    pub fn has_normals(&self) -> bool {
        self.has_normals
    }

    /// Transforms the points of every group by its bone's matrix and writes
    /// them into the positions of the vertices the group names. Writes the
    /// vertex list back through the cache.
    ///
    /// # Panics
    ///
    /// If a bone is not a matrix of `anim`, a group has no points, a vertex
    /// number is not in the list, or a group names more points than the
    /// scratch buffer holds.
    #[doc(alias = "dbanim_entrypoint_0")]
    pub fn pose_vertices(
        &self,
        vertices: &mut VertexList,
        anim: &BoneMatrixList,
        scratch: &mut ScratchBuffers,
        env: &mut impl SkinningEnvironment,
    ) {
        for group in &self.groups {
            env.scratch_requested(POINT_SCRATCH_SLOT, group.points.len());
            let points = scratch.points_for(group.points.len());
            transform_group_points(anim, group, points, env);
            scatter_positions(group, points, vertices, |_, _| {});
        }
        env.write_back_vertices(vertex_bytes(vertices));
    }

    /// As [`pose_vertices`](Self::pose_vertices), and also transforms the
    /// group's normals and writes them, as signed bytes, into the four-byte
    /// entries of `normals` of the vertices the group names. Writes the vertex
    /// list and the normals back through the cache.
    ///
    /// # Panics
    ///
    /// As [`pose_vertices`](Self::pose_vertices); also if the section has no
    /// normals, `normals` is shorter than the list needs, or a normal cannot
    /// be converted (see the module documentation).
    #[doc(alias = "dbanim_entrypoint_1")]
    pub fn pose_vertices_with_normals(
        &self,
        vertices: &mut VertexList,
        anim: &BoneMatrixList,
        normals: &mut [u8],
        scratch: &mut ScratchBuffers,
        env: &mut impl SkinningEnvironment,
    ) {
        assert!(
            self.has_normals,
            "the original reads the vertex numbers as normals"
        );
        let ScratchBuffers {
            points: point_buffer,
            normals: normal_buffer,
        } = scratch;
        for group in &self.groups {
            env.scratch_requested(POINT_SCRATCH_SLOT, group.points.len());
            let points = grown(point_buffer, group.points.len(), [0; 3]);
            transform_group_points(anim, group, points, env);
            env.scratch_requested(NORMAL_SCRATCH_SLOT, group.normals.len());
            let unit_normals = grown(normal_buffer, group.normals.len(), Vec3::ZERO);
            let matrix = anim.matrix(i32::from(group.bone));
            env.transform_normals(matrix, &group.normals, unit_normals);
            let unit_normals: &[Vec3] = unit_normals;
            scatter_positions(group, points, vertices, |vertex_number, k| {
                let normal = unit_normals[k];
                for (byte, component) in normals[vertex_number * NORMAL_ENTRY_BYTES..]
                    .iter_mut()
                    .zip([normal.x, normal.y, normal.z])
                {
                    *byte = truncate_to_i32(component * NORMAL_BYTE_SCALE) as u8;
                }
            });
        }
        env.write_back_vertices(vertex_bytes(vertices));
        env.write_back_normals(vertices.vertices().len() * NORMAL_ENTRY_BYTES);
    }
}

/// The buffer, grown with `fill` to hold `count` entries (it never shrinks).
fn grown<T: Copy>(buffer: &mut Vec<T>, count: usize, fill: T) -> &mut [T] {
    if buffer.len() < count {
        buffer.resize(count, fill);
    }
    buffer
}

fn vertex_bytes(vertices: &VertexList) -> usize {
    vertices.vertices().len() * N64Vertex::SIZE
}

/// A count as the transforms take it (an `int`).
fn count_word(count: usize) -> i32 {
    i32::try_from(count).expect("a count of the section fits an int")
}

/// Asks for the group's points scratch, transforms the group's points with its
/// bone's matrix into it.
fn transform_group_points(
    anim: &BoneMatrixList,
    group: &SkinGroup,
    points: &mut [[i16; 3]],
    env: &mut impl SkinningEnvironment,
) {
    assert!(
        !group.points.is_empty(),
        "the original's transform loop would write one point"
    );
    let matrix = anim.matrix(i32::from(group.bone));
    env.transform_points(matrix, &group.points, points);
}

/// Writes the points into the vertices of the group's numbers; `normal` is
/// called for each vertex with its number and the index of its normal.
fn scatter_positions(
    group: &SkinGroup,
    points: &[[i16; 3]],
    vertices: &mut VertexList,
    mut normal: impl FnMut(usize, usize),
) {
    let (mut point, mut normal_index) = (0, 0);
    for &number in &group.vertex_numbers {
        if number == NEXT_POINT {
            point += 1;
        } else {
            let number = usize::try_from(number).expect("a vertex number");
            vertices.vertices_mut()[number].position = points[point];
            normal(number, normal_index);
            normal_index += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Env {
        scratch: Vec<(u8, usize)>,
        points_written_back: Vec<usize>,
        normals_written_back: Vec<usize>,
    }

    impl SkinningEnvironment for Env {
        fn scratch_requested(&mut self, slot: u8, count: usize) {
            self.scratch.push((slot, count));
        }

        fn transform_points(&mut self, matrix: &Mat4, points: &[[i16; 3]], dest: &mut [[i16; 3]]) {
            // Translates by the X translation of the matrix.
            let shift = matrix.rows[3][0] as i16;
            for (out, point) in dest.iter_mut().zip(points) {
                *out = point.map(|v| v + shift);
            }
        }

        fn transform_normals(&mut self, _: &Mat4, normals: &[[i8; 3]], dest: &mut [Vec3]) {
            for (out, normal) in dest.iter_mut().zip(normals) {
                let [x, y, z] = normal.map(|v| f32::from(v) / 127.0);
                *out = Vec3::new(x, y, z);
            }
        }

        fn write_back_vertices(&mut self, bytes: usize) {
            self.points_written_back.push(bytes);
        }

        fn write_back_normals(&mut self, bytes: usize) {
            self.normals_written_back.push(bytes);
        }
    }

    fn halfwords(values: &[i16]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_be_bytes()).collect()
    }

    fn list(count: usize) -> VertexList {
        let mut bytes = vec![0; 0x18 + 16 * count];
        bytes[0x16..0x18].copy_from_slice(&((2 * count) as u16).to_be_bytes());
        VertexList::parse(&bytes).unwrap()
    }

    fn matrices() -> BoneMatrixList {
        let mut moved = Mat4::default();
        moved.rows[3][0] = 10.0;
        BoneMatrixList::from_parts(Mat4::default(), vec![moved], 1, None)
    }

    /// Bone 0, two points, vertex 3 for the first and 1 and 2 for the second.
    fn plain_section() -> Vec<u8> {
        halfwords(&[0, 1, 0, 2, 0, 1, 2, 3, 4, 5, 6, 3, -1, 1, 2, -2]) // lint: allow(data-literal) bytes of a made-up section
    }

    #[test]
    fn the_points_land_in_the_vertices_their_group_names() {
        let section = SkinningSection::parse(&plain_section()).unwrap();
        let mut vertices = list(4);
        let mut scratch = ScratchBuffers::default();
        let mut env = Env::default();
        section.pose_vertices(&mut vertices, &matrices(), &mut scratch, &mut env);
        let positions: Vec<[i16; 3]> = vertices.vertices().iter().map(|v| v.position).collect();
        assert_eq!(positions[0], [0, 0, 0]);
        assert_eq!(positions[1], [14, 15, 16]);
        assert_eq!(positions[2], [14, 15, 16]);
        assert_eq!(positions[3], [11, 12, 13]);
        assert_eq!(env.scratch, [(4, 2)]);
        assert_eq!(env.points_written_back, [64]);
        assert_eq!(&scratch.points()[..2], [[11, 12, 13], [14, 15, 16]]);
    }

    #[test]
    fn the_normals_follow_the_vertices_one_each() {
        let mut bytes = halfwords(&[1, 1, 0, 2, 3]);
        bytes.extend(halfwords(&[0, 0, 0, 0, 0, 0]));
        bytes.extend([127, 0, 0, 9, 0, 0x81, 0, 9, 0, 0, 127, 9]); // lint: allow(data-literal) made-up normals
        bytes.extend(halfwords(&[0, -1, 1, 2, -2]));
        let section = SkinningSection::parse(&bytes).unwrap();
        assert!(section.has_normals());
        let mut vertices = list(3);
        let mut normals = [0u8; 12];
        let mut scratch = ScratchBuffers::default();
        let mut env = Env::default();
        section.pose_vertices_with_normals(
            &mut vertices,
            &matrices(),
            &mut normals,
            &mut scratch,
            &mut env,
        );
        assert_eq!(normals, [127, 0, 0, 0, 0, 0x81, 0, 0, 0, 0, 127, 0]); // lint: allow(data-literal) expected bytes
        assert_eq!(env.scratch, [(4, 2), (2, 3)]);
        assert_eq!(env.points_written_back, [48]);
        assert_eq!(env.normals_written_back, [12]);
    }

    #[test]
    fn a_section_without_normals_has_none_in_the_stream() {
        // The flag is 0: the normal count in the header of the group is not in the stream.
        let section = SkinningSection::parse(&halfwords(&[0, 1, 0, 1, 5, 1, 2, 3, 0, -2])).unwrap();
        assert!(section.groups()[0].normals.is_empty());
        assert_eq!(section.groups()[0].vertex_numbers, [0]);
    }

    #[test]
    fn a_group_without_points_stops() {
        let section = SkinningSection::parse(&halfwords(&[0, 1, 0, 0, 0, -2])).unwrap();
        let result = std::panic::catch_unwind(|| {
            section.pose_vertices(
                &mut list(1),
                &matrices(),
                &mut ScratchBuffers::default(),
                &mut Env::default(),
            );
        });
        assert!(result.is_err());
    }

    #[test]
    fn a_negative_point_count_is_refused() {
        assert_eq!(
            SkinningSection::parse(&halfwords(&[0, 1, 0, -1, 0, -2])),
            Err(ModelError::NegativeCount)
        );
    }
}
