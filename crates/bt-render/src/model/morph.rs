//! Morph targets: a model's morph section holds, for each morph, the
//! vertices it moves and by how much (a weighted blend of targets: position,
//! texture coordinates and colour). The functions find a morph by id, apply
//! the weighted targets to an instance's vertex list, and carry the moved
//! vertices along with a bone.
//!
//! Ported from `overlays/db/morph.c` (decomp `dd255b2`), all 6 functions.
//! The users are the Old King Coal boss, the lake monster, Biggafoot, the
//! pool kids, the fire generator and the facial-expression helper
//! `overlays/su/expressmorph.c`.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_dbmorph` | [`MorphSection::find_record`] |
//! | `dbmorph_entrypoint_0` | [`MorphSection::first_field`] |
//! | `dbmorph_entrypoint_1` | [`MorphSection::record_count`] |
//! | `dbmorph_entrypoint_2` | [`MorphSection::target_count`] |
//! | `dbmorph_entrypoint_3` | [`MorphSection::apply_weights`] |
//! | `dbmorph_entrypoint_4` | [`MorphSection::transform_flagged_vertices`] |
//!
//! # The data
//!
//! The section is a halfword that counts the records, a second halfword
//! ([`MorphSection::first_field`], read by `dbmorph_entrypoint_0`, whose
//! meaning is not known), and then the records. A record ([`MorphRecord`])
//! starts with the bone whose matrix moves its vertices (`+0`), its id (`+2`),
//! its number of targets (`+3`), the first vertex of the model's list it
//! covers (`+4`), the number of its vertices that carry the flag
//! [`MORPH_VERTEX_FLAG`] (`+6`) and the record's size in bytes (`+8`, the step
//! to the next record). The targets follow from `+0xC`.
//!
//! A target ([`MorphTarget`]) is a halfword count of delta vertices, then that
//! many vertices of 16 bytes (the position and texture offsets and the colour
//! to move towards), then a list of halfword vertex numbers: the numbers of
//! the vertices of the first delta, `-1`, the numbers of the second delta, `-1`
//! and so on, ended by `-2`; the next target starts at the next multiple of 4.
//! The section is ROM content: it is an argument.
//!
//! # Equivalence decisions
//!
//! - **Parsed once.** The records and targets are read into [`MorphRecord`]s
//!   and [`MorphTarget`]s. The original walks the bytes at each call; the
//!   walk is the same (records by their size field, targets one after the
//!   other, the id list up to the first value below `-1`). The original's
//!   skip for a target of weight 0 stops at exactly `-2` where the blend
//!   stops at any value below `-1`; the ROM's lists have no other terminator
//!   (assumption A, the oracle runs the models' sections).
//! - **The alignment** after a target is relative to the section's first byte
//!   in the port. The original aligns the address, which is the same when the
//!   section starts at a multiple of 4: the model files are loaded at a
//!   multiple of 16 and the header's offsets are multiples of 4 (assumption A).
//! - **The dirty flag** is the lowest bit of the count word of the instance's
//!   vertex list, which [`VertexList`] keeps as part of its count: the caller
//!   passes it as a `bool` in [`MorphInstance`], and the blend leaves it set
//!   when any target had a weight and clear after a reset without one.
//! - **Reset of the flagged vertices.** When the flag is set the original
//!   copies the flagged vertices of the base list over the instance's, from the
//!   record's first vertex on, until it has copied as many as the record
//!   counts; with fewer flagged vertices it would run on past the list. The
//!   port panics (a bug of the game, latent: the record's count is the number
//!   of its flagged vertices).
//! - **Conversions.** The offsets are `(s16)(vertex value * weight)`: a
//!   conversion with [`truncate_to_i32`] and then the low 16 bits, which stops
//!   (a panic) outside the `int` range. The colour channels are bytes that
//!   have `(target - base) * weight` added in `float` and are converted back
//!   through the `unsigned` sequence ([`truncate_to_u32`], so a negative sum
//!   gives 255), keeping the low byte.
//! - **A morph id that no record has.** The original takes the record
//!   pointer without a test and reads from address 0 on. The port panics
//!   (latent: the callers pass ids the model has).
//! - **`dbmorph_entrypoint_2` has no arguments in the C** (category D): it
//!   calls `func_80800000_dbmorph` with whatever its own `$a0` and `$a1`
//!   hold, which are the section and the id its callers pass. The port takes
//!   both. No caller in the decomp.
//! - **The scratch buffer.** `dbmorph_entrypoint_4` carries the points through
//!   the scratch buffer of slot 4 (`func_80100480`), which the caller keeps as
//!   [`ScratchBuffers`] and the environment is told of, as in the skinning
//!   (`overlays/db/anim.c`, [`super::skinning`]). The transform of the points
//!   is the assembly `func_80116568`, a method of [`SkinningEnvironment`].
//!   A record with no vertices would make the assembly's loop write one point
//!   past the buffer; the port panics (latent).

use bt_assets::model::{ModelError, N64Vertex, VertexList};
use bt_core::math::float::{truncate_to_i32, truncate_to_u32};

use super::bone_matrices::BoneMatrixList;
use super::section_bytes::SectionBytes;
use super::skinning::{ScratchBuffers, SkinningEnvironment};

/// The flag of a vertex (in its flags word) that marks it as moved by a morph.
pub const MORPH_VERTEX_FLAG: u16 = 0x4000;

/// The separator in a target's vertex numbers: the next delta follows.
const NEXT_DELTA: i16 = -1;

/// One target of a morph: delta vertices and the vertices each applies to.
#[derive(Debug, Clone, PartialEq)]
pub struct MorphTarget {
    /// The deltas: the position and texture offset, and the colour target.
    pub deltas: Vec<N64Vertex>,
    /// The vertex numbers: those of the first delta, then `-1`, those of the
    /// second, and so on. The terminator is not part of the list.
    pub vertex_numbers: Vec<i16>,
}

/// One record of the section: a morph, by id.
#[derive(Debug, Clone, PartialEq)]
pub struct MorphRecord {
    /// The bone whose matrix moves the record's vertices.
    pub bone: i16,
    /// The id the callers look the record up by.
    pub id: u8,
    /// The index in the model's list of the first vertex the record covers.
    pub first_vertex: i16,
    /// How many of the vertices from there on carry [`MORPH_VERTEX_FLAG`].
    pub vertex_count: i16,
    /// The targets, one weight each.
    pub targets: Vec<MorphTarget>,
    /// Where the record starts in the section, in bytes.
    pub offset: u32,
    /// Where the last target of the record ends, after the padding, in bytes.
    /// For the sections of the game this is `offset` plus the size the record
    /// states.
    pub targets_end: u32,
}

/// The vertices a morph works on: the instance's list, which it changes, the
/// model's base list, and the instance's dirty flag.
#[derive(Debug)]
pub struct MorphInstance<'a> {
    /// The instance's vertex list.
    pub vertices: &'a mut VertexList,
    /// The flag in the lowest bit of the list's count word: the list holds
    /// morphed vertices that must be reset before the next blend.
    pub dirty: bool,
    /// The model's list, the unmorphed vertices.
    pub base: &'a VertexList,
}

/// A model's morph section.
#[derive(Debug, Clone, PartialEq)]
pub struct MorphSection {
    record_count: i16,
    first_field: i16,
    records: Vec<MorphRecord>,
}

impl MorphSection {
    /// Reads the section from the bytes that start at it. The bytes may
    /// continue past the section.
    ///
    /// # Errors
    ///
    /// If a count is negative or the bytes end before a record does.
    pub fn parse(bytes: &[u8]) -> Result<MorphSection, ModelError> {
        let bytes = SectionBytes(bytes);
        let record_count = bytes.i16(0)?;
        let first_field = bytes.i16(2)?;
        let mut records = Vec::new();
        let mut at = 4;
        for _ in 0..record_count.max(0) {
            let target_count = bytes.u8(at + 3)?;
            let vertex_count = bytes.i16(at + 6)?;
            if vertex_count < 0 {
                return Err(ModelError::NegativeCount);
            }
            let mut target_at = at + 0xC;
            let mut targets = Vec::new();
            for _ in 0..target_count {
                let delta_count = usize::try_from(bytes.i16(target_at)?)
                    .map_err(|_| ModelError::NegativeCount)?;
                let deltas = (0..delta_count)
                    .map(|i| {
                        let at = target_at + 4 + i * N64Vertex::SIZE;
                        Ok(N64Vertex {
                            position: [bytes.i16(at)?, bytes.i16(at + 2)?, bytes.i16(at + 4)?],
                            flags: bytes.u16(at + 6)?,
                            texture: [bytes.i16(at + 8)?, bytes.i16(at + 10)?],
                            color: [
                                bytes.u8(at + 12)?,
                                bytes.u8(at + 13)?,
                                bytes.u8(at + 14)?,
                                bytes.u8(at + 15)?,
                            ],
                        })
                    })
                    .collect::<Result<_, ModelError>>()?;
                let mut list_at = target_at + 4 + delta_count * N64Vertex::SIZE;
                let mut vertex_numbers = Vec::new();
                loop {
                    let number = bytes.i16(list_at)?;
                    list_at += 2;
                    if number < NEXT_DELTA {
                        break;
                    }
                    vertex_numbers.push(number);
                }
                targets.push(MorphTarget {
                    deltas,
                    vertex_numbers,
                });
                // The next target starts at a multiple of four.
                target_at = (list_at + 3) & !3;
            }
            records.push(MorphRecord {
                bone: bytes.i16(at)?,
                id: bytes.u8(at + 2)?,
                first_vertex: bytes.i16(at + 4)?,
                vertex_count,
                targets,
                offset: at as u32,
                targets_end: target_at as u32,
            });
            let size = bytes.i32(at + 8)?;
            at = usize::try_from(i64::try_from(at).expect("an offset") + i64::from(size))
                .map_err(|_| ModelError::NegativeCount)?;
        }
        Ok(MorphSection {
            record_count,
            first_field,
            records,
        })
    }

    /// The records.
    pub fn records(&self) -> &[MorphRecord] {
        &self.records
    }

    /// The first record with the id, or `None`.
    #[doc(alias = "func_80800000_dbmorph")]
    pub fn find_record(&self, id: i32) -> Option<&MorphRecord> {
        self.records
            .iter()
            .find(|record| i32::from(record.id) == id)
    }

    /// The halfword at `+2` of the section.
    #[doc(alias = "dbmorph_entrypoint_0")]
    pub fn first_field(&self) -> i32 {
        i32::from(self.first_field)
    }

    /// The number of records, as the section's first halfword holds it.
    #[doc(alias = "dbmorph_entrypoint_1")]
    pub fn record_count(&self) -> i32 {
        i32::from(self.record_count)
    }

    /// The number of targets of the record with the id.
    ///
    /// # Panics
    ///
    /// If no record has the id.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "dbmorph_entrypoint_2")]
    pub fn target_count(&self, id: i32) -> u8 {
        self.record(id).targets.len() as u8
    }

    fn record(&self, id: i32) -> &MorphRecord {
        self.find_record(id)
            .expect("the morph section has a record with the id")
    }

    /// Applies the weighted targets of the morph to the flagged vertices of
    /// the instance's list. If the instance's dirty flag is set the flagged
    /// vertices are first reset from the base list and the flag is cleared;
    /// the flag is set when any weight is not zero. For each target with a weight, every vertex
    /// number of each delta moves by the delta times the weight (position and
    /// texture coordinates) and its colour towards the delta's colour.
    ///
    /// # Panics
    ///
    /// If no record has the id, a vertex number is not a vertex of the lists,
    /// the weights are fewer than the targets, or a conversion cannot be done
    /// (see the module documentation).
    #[doc(alias = "dbmorph_entrypoint_3")]
    pub fn apply_weights(&self, morph_id: i32, instance: &mut MorphInstance, weights: &[f32]) {
        let MorphInstance {
            vertices,
            dirty,
            base,
        } = instance;
        let record = self.record(morph_id);
        assert!(
            weights.len() >= record.targets.len(),
            "a weight for each target"
        );
        let mut is_dirty = *dirty;
        let first = usize::try_from(record.first_vertex).expect("a vertex of the list");
        if is_dirty {
            let mut remaining = record.vertex_count;
            let mut index = first;
            while remaining != 0 {
                if base.vertices()[index].flags & MORPH_VERTEX_FLAG != 0 {
                    vertices.vertices_mut()[index] = base.vertices()[index];
                    remaining -= 1;
                }
                index += 1;
            }
            is_dirty = false;
        }
        for (target, &weight) in record.targets.iter().zip(weights) {
            if weight == 0.0 {
                continue;
            }
            is_dirty = true;
            let mut deltas = target.deltas.iter();
            let mut delta = Delta::of(deltas.next().expect("a delta"), weight);
            for &number in &target.vertex_numbers {
                if number == NEXT_DELTA {
                    delta = Delta::of(deltas.next().expect("a delta for the next numbers"), weight);
                    continue;
                }
                let index = usize::try_from(number).expect("a vertex number");
                let base_color = base.vertices()[index].color;
                let vertex = &mut vertices.vertices_mut()[index];
                for (position, offset) in vertex.position.iter_mut().zip(delta.position) {
                    *position = position.wrapping_add(offset);
                }
                for (texture, offset) in vertex.texture.iter_mut().zip(delta.texture) {
                    *texture = texture.wrapping_add(offset);
                }
                for (channel, (current, base_channel)) in
                    vertex.color.iter_mut().zip(base_color).enumerate()
                {
                    let step = (delta.color[channel] - i32::from(base_channel)) as f32 * weight;
                    let channel_value = truncate_to_u32(f32::from(*current) + step);
                    *current = channel_value as u8;
                }
            }
        }
        *dirty = is_dirty;
    }

    /// Moves the flagged vertices of the morph's record with the matrix of its
    /// bone: their positions are read from the instance's list if its dirty
    /// flag is set and from the base list otherwise, transformed and written to the
    /// instance's list.
    ///
    /// # Panics
    ///
    /// If no record has the id, the record counts no vertices, fewer vertices
    /// carry the flag than the record counts, or the bone is not a matrix of
    /// `anim`.
    #[doc(alias = "dbmorph_entrypoint_4")]
    pub fn transform_flagged_vertices(
        &self,
        morph_id: u32,
        instance: &mut MorphInstance,
        anim: &BoneMatrixList,
        scratch: &mut ScratchBuffers,
        env: &mut impl SkinningEnvironment,
    ) {
        let MorphInstance {
            vertices,
            dirty,
            base,
        } = instance;
        let dirty = *dirty;
        let record = self.record(morph_id as i32);
        let count = usize::try_from(record.vertex_count).expect("a vertex count");
        let first = usize::try_from(record.first_vertex).expect("a vertex of the list");
        let source: &[N64Vertex] = if dirty {
            vertices.vertices()
        } else {
            base.vertices()
        };
        let flagged_positions = || {
            source[first..]
                .iter()
                .filter(|vertex| vertex.flags & MORPH_VERTEX_FLAG != 0)
                .map(|vertex| vertex.position)
                .take(count)
        };
        env.scratch_requested(4, count);
        assert!(
            count > 0,
            "the original's transform loop would write one point"
        );
        let points = scratch.points_for(count);
        let mut found = 0;
        for (slot, position) in points.iter_mut().zip(flagged_positions()) {
            *slot = position;
            found += 1;
        }
        assert_eq!(found, count, "the record's flagged vertices");
        let matrix = anim.matrix(i32::from(record.bone));
        env.transform_points_in_place(matrix, count, points);
        let points = points[..count].to_vec();
        let mut points = points.into_iter();
        let mut remaining = count;
        let mut index = first;
        while remaining != 0 {
            let vertex = &mut vertices.vertices_mut()[index];
            if vertex.flags & MORPH_VERTEX_FLAG != 0 {
                vertex.position = points.next().expect("a transformed point");
                remaining -= 1;
            }
            index += 1;
        }
    }
}

/// What one delta contributes: the offsets already multiplied by the weight.
struct Delta {
    position: [i16; 3],
    texture: [i16; 2],
    color: [i32; 4],
}

impl Delta {
    fn of(delta: &N64Vertex, weight: f32) -> Delta {
        let scaled = |value: i16| {
            let product = truncate_to_i32(f32::from(value) * weight);
            product as i16
        };
        Delta {
            position: delta.position.map(scaled),
            texture: delta.texture.map(scaled),
            color: delta.color.map(i32::from),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::skinning::SkinGroup;
    use super::*;
    use bt_core::math::matrix::Mat4;

    #[derive(Default)]
    struct Env {
        scratch: Vec<(u8, usize)>,
    }

    impl SkinningEnvironment for Env {
        fn scratch_requested(&mut self, slot: u8, count: usize) {
            self.scratch.push((slot, count));
        }

        fn transform_points(&mut self, _: &Mat4, _: &SkinGroup, _: &mut [[i16; 3]]) {
            unreachable!("not used by the morph");
        }

        fn transform_points_in_place(
            &mut self,
            matrix: &Mat4,
            count: usize,
            points: &mut [[i16; 3]],
        ) {
            let shift = matrix.rows[3][0] as i16;
            for point in &mut points[..count] {
                *point = point.map(|v| v + shift);
            }
        }

        fn transform_normals(&mut self, _: &Mat4, _: &SkinGroup, _: &mut [[f32; 3]]) {
            unreachable!("not used by the morph");
        }

        fn write_back_vertices(&mut self, _: usize) {}

        fn write_back_normals(&mut self, _: usize) {}
    }

    fn halfwords(values: &[i16]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_be_bytes()).collect()
    }

    /// Two records. The first has the bone 0, the id 7, one target and one flagged
    /// vertex from vertex 0; the target has one delta (position 10, 20, 30, texture
    /// 4, 8, colour 200, 100, 0, 50) for the vertices 1 and 2. The second has the id 9
    /// and no targets.
    fn section() -> Vec<u8> {
        let mut bytes = halfwords(&[2, 5]);
        bytes.extend(halfwords(&[0]));
        bytes.extend([7, 1]);
        bytes.extend(halfwords(&[0, 1]));
        bytes.extend(40i32.to_be_bytes());
        bytes.extend(halfwords(&[1, 0, 10, 20, 30, 0, 4, 8]));
        bytes.extend([200, 100, 0, 50]);
        bytes.extend(halfwords(&[1, 2, -2, 0]));
        bytes.extend(halfwords(&[0]));
        bytes.extend([9, 0]);
        bytes.extend(halfwords(&[0, 0]));
        bytes.extend(12i32.to_be_bytes());
        bytes
    }

    fn list(count: usize, flagged: &[usize]) -> VertexList {
        let mut bytes = vec![0; 0x18 + 16 * count];
        bytes[0x16..0x18].copy_from_slice(&((2 * count) as u16).to_be_bytes());
        for &vertex in flagged {
            bytes[0x18 + 16 * vertex + 6] = 0x40;
        }
        VertexList::parse(&bytes).unwrap()
    }

    #[test]
    fn the_records_are_found_by_id_and_counted() {
        let section = MorphSection::parse(&section()).unwrap();
        assert_eq!(section.record_count(), 2);
        assert_eq!(section.first_field(), 5);
        assert_eq!(section.find_record(7).unwrap().offset, 4);
        assert_eq!(section.find_record(9).unwrap().offset, 44);
        assert!(section.find_record(8).is_none());
        assert_eq!(section.target_count(7), 1);
        assert_eq!(section.target_count(9), 0);
        assert_eq!(section.records()[0].targets_end, 44);
    }

    #[test]
    fn a_weight_moves_the_vertices_towards_the_delta() {
        let section = MorphSection::parse(&section()).unwrap();
        let base = list(3, &[0]);
        let mut vertices = list(3, &[0]);
        let mut instance = MorphInstance {
            vertices: &mut vertices,
            dirty: false,
            base: &base,
        };
        section.apply_weights(7, &mut instance, &[0.5]);
        assert!(instance.dirty);
        // Vertices 1 and 2: the position and the texture move by half the delta and
        // the colour half way to the delta's colour from the base colour (0).
        for vertex in [1, 2] {
            let v = &vertices.vertices()[vertex];
            assert_eq!(v.position, [5, 10, 15]);
            assert_eq!(v.texture, [2, 4]);
            assert_eq!(v.color, [100, 50, 0, 25]);
        }
        assert_eq!(vertices.vertices()[0].position, [0, 0, 0]);
    }

    #[test]
    fn a_dirty_instance_is_reset_from_the_base_first() {
        let section = MorphSection::parse(&section()).unwrap();
        let mut base = list(3, &[0]);
        base.vertices_mut()[0].position = [7, 7, 7];
        let mut vertices = list(3, &[0]);
        vertices.vertices_mut()[0].position = [1, 2, 3];
        vertices.vertices_mut()[1].position = [9, 9, 9];
        let mut instance = MorphInstance {
            vertices: &mut vertices,
            dirty: true,
            base: &base,
        };
        section.apply_weights(7, &mut instance, &[0.0]);
        assert!(!instance.dirty, "no weight: clean after the reset");
        assert_eq!(vertices.vertices()[0].position, [7, 7, 7]);
        assert_eq!(
            vertices.vertices()[1].position,
            [9, 9, 9],
            "not flagged: kept"
        );
    }

    #[test]
    fn a_colour_below_zero_is_255() {
        let section = MorphSection::parse(&section()).unwrap();
        let base = list(3, &[0]);
        let mut vertices = list(3, &[0]);
        let mut instance = MorphInstance {
            vertices: &mut vertices,
            dirty: false,
            base: &base,
        };
        // Weight -1: the colour moves from 0 towards -200, through the unsigned conversion.
        section.apply_weights(7, &mut instance, &[-1.0]);
        assert_eq!(vertices.vertices()[1].color[0], 255);
    }

    #[test]
    fn the_flagged_vertices_are_carried_by_the_bone_matrix() {
        let section = MorphSection::parse(&section()).unwrap();
        let base = list(3, &[0]);
        let mut vertices = list(3, &[0]);
        vertices.vertices_mut()[0].position = [1, 2, 3];
        let mut moved = Mat4::default();
        moved.rows[3][0] = 10.0;
        let anim = BoneMatrixList::from_parts(Mat4::default(), vec![moved], 1, None);
        let mut instance = MorphInstance {
            vertices: &mut vertices,
            dirty: true,
            base: &base,
        };
        let mut scratch = ScratchBuffers::default();
        let mut env = Env::default();
        section.transform_flagged_vertices(7, &mut instance, &anim, &mut scratch, &mut env);
        assert_eq!(vertices.vertices()[0].position, [11, 12, 13]);
        assert_eq!(env.scratch, [(4, 1)]);
    }
}
