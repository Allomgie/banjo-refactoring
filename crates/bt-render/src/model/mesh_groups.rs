//! The vertex groups of a model mesh: the instance that remembers which
//! vertices of the model belong to a group, the iteration over the vertices
//! of one group, and the measurements of a group (bounding box, centre,
//! vertex count).
//!
//! Ported from `overlays/gl/id.c` (the overlay `glid`, 7 functions, five of
//! them K&R definitions) and `overlays/gl/idmake.c` (the overlay `glidmake`,
//! 7 functions, one of them a K&R definition). The callers are the map-mesh
//! animator (`core2/1EC6180.c`), the actor effects (`core2/1EDED00.c`), the
//! map and sky loaders, every `id/*` effect overlay and about 25 actors.
//!
//! # The instance
//!
//! The original builds one heap block per model: a header (the model id, the
//! chunk count, the translation, two vertex-list references) and a chunk per
//! vertex group that the model's id section lists. A chunk holds the group
//! id, the runs of consecutive vertex numbers of the group and a copy of the
//! original vertices, in the order of the runs. [`MeshGroups`] owns the same
//! data (the chunks are [`GroupChunk`]s of [`VertexRun`]s); the byte layout
//! with its self-relative sizes is not kept, since nothing else reads it.
//!
//! | Original | Rust |
//! |---|---|
//! | `glid_entrypoint_0` | [`MeshGroups::for_each_run`] |
//! | `glid_entrypoint_1` | [`MeshGroups::for_each_run_in_both_lists`] |
//! | `glid_entrypoint_2` | [`MeshGroups::for_each_vertex`] |
//! | `glid_entrypoint_3` | [`MeshGroups::for_each_vertex_with_normals`] |
//! | `glid_entrypoint_4` | [`MeshGroups::for_each_vertex_of_all_groups`] |
//! | `glid_entrypoint_5` | [`MeshGroups::set_vertex_list`] |
//! | `glid_entrypoint_6` | [`MeshGroups::set_other_vertex_list`] |
//! | `func_80800000_glidmake` | [`MeshGroups::applied_translation`] |
//! | `glidmake_entrypoint_0` | [`MeshGroups::group_center`] |
//! | `glidmake_entrypoint_1` | [`vertex_group_section_offset`] |
//! | `glidmake_entrypoint_2` | [`MeshGroups::group_bounding_box`] |
//! | `glidmake_entrypoint_3` | [`group_vertex_count`] |
//! | `glidmake_entrypoint_4` | dropping the [`MeshGroups`] |
//! | `glidmake_entrypoint_5` | [`MeshGroups::build`] |
//!
//! # Equivalence decisions
//!
//! * **The vertices are passed in.** The original reaches them through the
//!   vertex list the header refers to (`func_800B2190` adds the list's
//!   header). The list is some other module's data (the model's own, or the
//!   per-actor copy of `vertex_instances`), so the header keeps only an opaque
//!   reference ([`VertexListRef`]) that the caller resolves, and the iteration
//!   functions take the vertices as slices.
//! * **Callbacks are closures.** The callback and its argument of the
//!   original are one closure. The callback of `glid_entrypoint_3` is told the
//!   normal of its vertex only, not the normals behind it.
//! * **The two vertex lists** of [`MeshGroups::for_each_run_in_both_lists`]
//!   are two slices; the original would hand out the same memory twice if
//!   both references were equal, which the callers do not do (assumption
//!   \[A\]).
//! * **The id section is a parameter.** The original asks the overlay `dbid`
//!   (through its loader) for a group by id, the run count of a group and the
//!   total index count; the port takes [`VertexGroups`], which is that
//!   overlay's port. `glidmake_entrypoint_2` and `_3` look the group up by
//!   the id they were given, as the original does.
//! * **The translation** at `+8` of the header is a [`Vec3`] that is added to
//!   a group's bounding box unless it is the zero vector
//!   ([`MeshGroups::applied_translation`] is `func_80800000`); the box is
//!   `s16`, and the sum is truncated like `func_800EF0B4` does.
//! * **The builder reads the model.** It needs the model's vertex-group
//!   section and its vertex list ([`Model`]); a model without the section
//!   gives `None`. A group without vertex indices is not supported (the
//!   original reads the next record's first word as its first vertex, the
//!   port panics; no model of the ROM is known to have one, category A).
//! * **Numbers that are `s16` in the original** stay `u16` or `i16` where
//!   the data is non-negative by construction; a negative vertex number
//!   would address memory before the list, and the port panics.
//! * **`glidmake_entrypoint_0` and `_1`** declare an `int` result but have
//!   no `return`: the first returns nothing (the centre is written through
//!   the pointer), the second leaves the register of its last call, the
//!   section pointer, which is what [`vertex_group_section_offset`] returns.
//!   The prototype of `glidmake_entrypoint_0` has the group id as an `s16`
//!   array, but its callee takes an `int` and the callers pass one (category
//!   D).
//!
//! The findings are in `reports/porting/bt_render/model_zones.md`.

use std::ops::Range;

use bt_assets::model::vertex_groups::VertexGroups;
use bt_assets::model::{Model, N64Vertex, Section, VertexList};
use bt_core::math::vec3::{ShortVec3, Vec3, add_assign_float_to_short, is_zero};

/// A reference to a vertex list, the original's address of the list in the
/// header. The caller knows what it stands for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VertexListRef(pub i32);

/// A run of consecutive vertices of the model's list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VertexRun {
    /// The number of the first vertex.
    pub first: u16,
    /// The number of vertices.
    pub count: u16,
}

impl VertexRun {
    /// The part of the vertex list the run covers.
    pub fn range(self) -> Range<usize> {
        let first = usize::from(self.first);
        first..first + usize::from(self.count)
    }
}

/// The vertices of one group: the runs, and a copy of the original vertices
/// in the order of the runs, one for each vertex of the runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupChunk {
    group_id: i16,
    runs: Vec<VertexRun>,
    original: Vec<N64Vertex>,
}

impl GroupChunk {
    /// The chunk of a group: its runs, and the original vertices in the
    /// order of the runs.
    ///
    /// # Panics
    ///
    /// If the runs do not cover as many vertices as `original` holds.
    pub fn new(group_id: i16, runs: Vec<VertexRun>, original: Vec<N64Vertex>) -> GroupChunk {
        let covered: usize = runs.iter().map(|run| usize::from(run.count)).sum();
        assert_eq!(
            covered,
            original.len(),
            "one original vertex for each vertex of the runs"
        );
        GroupChunk {
            group_id,
            runs,
            original,
        }
    }

    /// The id of the group.
    pub fn group_id(&self) -> i16 {
        self.group_id
    }

    /// The runs of the group's vertices.
    pub fn runs(&self) -> &[VertexRun] {
        &self.runs
    }

    /// The vertices as the model had them, in the order of the runs.
    pub fn original(&self) -> &[N64Vertex] {
        &self.original
    }

    /// Each run with its part of the original vertices.
    fn runs_with_originals(&self) -> impl Iterator<Item = (VertexRun, &[N64Vertex])> {
        let mut rest = self.original.as_slice();
        self.runs.iter().map(move |&run| {
            let (original, tail) = rest.split_at(usize::from(run.count));
            rest = tail;
            (run, original)
        })
    }
}

/// The mesh-group instance of a model.
#[derive(Debug, Clone, PartialEq)]
pub struct MeshGroups {
    model_id: i32,
    translation: Vec3,
    vertex_list: VertexListRef,
    other_vertex_list: VertexListRef,
    chunks: Vec<GroupChunk>,
}

/// The offset of the model's vertex-group section, or `None` if it has none.
#[doc(alias = "glidmake_entrypoint_1")]
pub fn vertex_group_section_offset(model: &Model) -> Option<u32> {
    model.section_offset(Section::VertexGroups)
}

/// The number of vertex indices of the group `group_id`, 0 if there is no
/// such group.
#[doc(alias = "glidmake_entrypoint_3")]
pub fn group_vertex_count(groups: &VertexGroups, group_id: i32) -> i16 {
    groups
        .find_group(group_id)
        .map_or(0, |group| group.indices.len() as i16)
}

impl MeshGroups {
    /// An instance of these parts, as [`MeshGroups::build`] makes one from
    /// a model.
    pub fn new(
        model_id: i32,
        translation: Vec3,
        vertex_list: VertexListRef,
        other_vertex_list: VertexListRef,
        chunks: Vec<GroupChunk>,
    ) -> MeshGroups {
        MeshGroups {
            model_id,
            translation,
            vertex_list,
            other_vertex_list,
            chunks,
        }
    }

    /// The model's asset id (`+0`).
    pub fn model_id(&self) -> i32 {
        self.model_id
    }

    /// The translation (`+8`) that a group's bounding box gets.
    pub fn translation(&self) -> Vec3 {
        self.translation
    }

    /// The vertex list the iteration works on (`+0x14`).
    pub fn vertex_list(&self) -> VertexListRef {
        self.vertex_list
    }

    /// The second vertex list (`+0x18`).
    pub fn other_vertex_list(&self) -> VertexListRef {
        self.other_vertex_list
    }

    /// The chunks, in the order of the id section.
    pub fn chunks(&self) -> &[GroupChunk] {
        &self.chunks
    }

    /// Sets the vertex list the iteration works on (`+0x14`).
    #[doc(alias = "glid_entrypoint_5")]
    pub fn set_vertex_list(&mut self, list: VertexListRef) {
        self.vertex_list = list;
    }

    /// Sets the second vertex list (`+0x18`). The decompilation writes this
    /// setter with extra temporaries to match the build.
    #[doc(alias = "glid_entrypoint_6")]
    pub fn set_other_vertex_list(&mut self, list: VertexListRef) {
        self.other_vertex_list = list;
    }

    /// The first chunk of the group, as the original's search finds it.
    fn chunk(&self, group_id: i32) -> Option<&GroupChunk> {
        self.chunks
            .iter()
            .find(|chunk| i32::from(chunk.group_id) == group_id)
    }

    /// Calls `callback` for each run of the group with the group id, the
    /// original vertices of the run and the run's vertices of `vertices`.
    /// Nothing happens if there is no such group.
    ///
    /// # Panics
    ///
    /// If a run is not inside `vertices`.
    #[doc(alias = "glid_entrypoint_0")]
    pub fn for_each_run(
        &self,
        group_id: i32,
        vertices: &mut [N64Vertex],
        mut callback: impl FnMut(i16, &[N64Vertex], &mut [N64Vertex]),
    ) {
        let Some(chunk) = self.chunk(group_id) else {
            return;
        };
        for (run, original) in chunk.runs_with_originals() {
            callback(chunk.group_id, original, &mut vertices[run.range()]);
        }
    }

    /// Like [`MeshGroups::for_each_run`], but the callback gets the run of
    /// both vertex lists (the original vertices first, no group id).
    ///
    /// # Panics
    ///
    /// If a run is not inside both lists.
    #[doc(alias = "glid_entrypoint_1")]
    pub fn for_each_run_in_both_lists(
        &self,
        group_id: i32,
        vertices: &mut [N64Vertex],
        other_vertices: &mut [N64Vertex],
        mut callback: impl FnMut(&[N64Vertex], &mut [N64Vertex], &mut [N64Vertex]),
    ) {
        let Some(chunk) = self.chunk(group_id) else {
            return;
        };
        for (run, original) in chunk.runs_with_originals() {
            callback(
                original,
                &mut vertices[run.range()],
                &mut other_vertices[run.range()],
            );
        }
    }

    /// Calls `callback` for each vertex of the group with the group id, the
    /// original vertex and the vertex.
    ///
    /// # Panics
    ///
    /// If a run is not inside `vertices`.
    #[doc(alias = "glid_entrypoint_2")]
    pub fn for_each_vertex(
        &self,
        group_id: i32,
        vertices: &mut [N64Vertex],
        mut callback: impl FnMut(i16, &N64Vertex, &mut N64Vertex),
    ) {
        self.for_each_run(group_id, vertices, |id, original, run| {
            for (original, vertex) in original.iter().zip(run) {
                callback(id, original, vertex);
            }
        });
    }

    /// Calls `callback` for each vertex of the group with the original
    /// vertex, the vertex and its normal. `normals_from` gives the normals
    /// that start at a vertex number (the original asks the overlay
    /// `dbvtxnormal`).
    ///
    /// # Panics
    ///
    /// If a run is not inside `vertices`, or `normals_from` gives fewer
    /// normals than the run has vertices.
    #[doc(alias = "glid_entrypoint_3")]
    pub fn for_each_vertex_with_normals<'n>(
        &self,
        group_id: i32,
        vertices: &mut [N64Vertex],
        mut normals_from: impl FnMut(u16) -> &'n [[u8; 4]],
        mut callback: impl FnMut(&N64Vertex, &mut N64Vertex, &[u8; 4]),
    ) {
        let Some(chunk) = self.chunk(group_id) else {
            return;
        };
        for (run, original) in chunk.runs_with_originals() {
            let normals = &normals_from(run.first)[..usize::from(run.count)];
            for ((original, vertex), normal) in
                original.iter().zip(&mut vertices[run.range()]).zip(normals)
            {
                callback(original, vertex, normal);
            }
        }
    }

    /// Calls `callback` for each vertex of every group, in the order of the
    /// chunks, with the group id, the original vertex and the vertex.
    ///
    /// # Panics
    ///
    /// If a run is not inside `vertices`.
    #[doc(alias = "glid_entrypoint_4")]
    pub fn for_each_vertex_of_all_groups(
        &self,
        vertices: &mut [N64Vertex],
        mut callback: impl FnMut(i16, &N64Vertex, &mut N64Vertex),
    ) {
        for chunk in &self.chunks {
            for (run, original) in chunk.runs_with_originals() {
                for (original, vertex) in original.iter().zip(&mut vertices[run.range()]) {
                    callback(chunk.group_id, original, vertex);
                }
            }
        }
    }

    /// The translation if the box of a group is to be moved by it: `None`
    /// for the zero vector.
    #[doc(alias = "func_80800000_glidmake")]
    pub fn applied_translation(&self) -> Option<&Vec3> {
        if is_zero(&self.translation) {
            None
        } else {
            Some(&self.translation)
        }
    }

    /// The bounding box of the vertices of a group (the minimum corner, then
    /// the maximum), moved by the translation unless that is zero. Both
    /// corners are zero if the id section has no such group; a group without
    /// vertices has the translation as its box (a zero box that is moved).
    ///
    /// # Panics
    ///
    /// If an index of the group is negative or not inside `vertices`, or
    /// when the translation does not fit an `i32` after the sum.
    #[doc(alias = "glidmake_entrypoint_2")]
    pub fn group_bounding_box(
        &self,
        groups: &VertexGroups,
        vertices: &[N64Vertex],
        group_id: i32,
    ) -> (ShortVec3, ShortVec3) {
        let Some(group) = groups.find_group(group_id) else {
            return (ShortVec3::default(), ShortVec3::default());
        };
        let mut positions = group.indices.iter().map(|&index| {
            vertices[usize::try_from(index).expect("a vertex number is not negative")].position
        });
        let first = positions.next().unwrap_or([0; 3]);
        let (lo, hi) = positions.fold((first, first), |(lo, hi), point| {
            (
                std::array::from_fn(|axis| lo[axis].min(point[axis])),
                std::array::from_fn(|axis| hi[axis].max(point[axis])),
            )
        });
        let mut min = ShortVec3::new(lo[0], lo[1], lo[2]);
        let mut max = ShortVec3::new(hi[0], hi[1], hi[2]);
        if let Some(translation) = self.applied_translation() {
            add_assign_float_to_short(&mut min, translation);
            add_assign_float_to_short(&mut max, translation);
        }
        (min, max)
    }

    /// The centre of the bounding box of a group: the sum of the corners
    /// halved, rounded towards zero, per axis.
    ///
    /// # Panics
    ///
    /// As [`MeshGroups::group_bounding_box`].
    #[doc(alias = "glidmake_entrypoint_0")]
    pub fn group_center(
        &self,
        groups: &VertexGroups,
        vertices: &[N64Vertex],
        group_id: i32,
    ) -> ShortVec3 {
        let (min, max) = self.group_bounding_box(groups, vertices, group_id);
        let half = |lo: i16, hi: i16| ((i32::from(lo) + i32::from(hi)) / 2) as i16;
        ShortVec3::new(half(min.x, max.x), half(min.y, max.y), half(min.z, max.z))
    }

    /// Builds the instance of a model from its vertex-group section: a chunk
    /// per group, with the runs of consecutive vertex numbers and a copy of
    /// the vertices from the model's own vertex list. The first vertex list
    /// is the model's, the second one is unset. `translation` is the
    /// instance's translation (zero if `None`). `None` if the model has no
    /// vertex-group section.
    ///
    /// # Panics
    ///
    /// If the section or the vertex list does not fit the model, a group has
    /// no vertex, or a vertex number is negative or not in the list.
    #[doc(alias = "glidmake_entrypoint_5")]
    pub fn build(model_id: i32, model: &Model, translation: Option<&Vec3>) -> Option<MeshGroups> {
        let section = vertex_group_section_offset(model)? as usize;
        let list_start = model.unchecked_section_offset(Section::VertexList) as usize;
        let groups = VertexGroups::parse(&model.as_bytes()[section..])
            .expect("the vertex-group section fits the model");
        // The vertices are read where the list's records lie, as the original
        // reads them, not through the list's count word: whether a group of
        // the game names a vertex past the count is not known.
        let vertex_at = |index: i16| {
            let index = usize::try_from(index).expect("a vertex number is not negative");
            let at = list_start + VertexList::VERTICES_OFFSET as usize + index * N64Vertex::SIZE;
            N64Vertex::from_bytes(&model.as_bytes()[at..])
        };
        let chunks = groups
            .groups()
            .iter()
            .map(|group| {
                let mut indices = group.indices.iter().copied();
                let first = indices.next().expect("a group has a vertex");
                let mut runs = Vec::new();
                let mut original = vec![vertex_at(first)];
                let (mut run_start, mut run_len, mut previous) = (first, 1u16, first);
                for index in indices {
                    if i32::from(index) != i32::from(previous) + 1 {
                        runs.push(VertexRun {
                            first: run_start as u16,
                            count: run_len,
                        });
                        run_len = 0;
                        run_start = index;
                    }
                    original.push(vertex_at(index));
                    run_len += 1;
                    previous = index;
                }
                runs.push(VertexRun {
                    first: run_start as u16,
                    count: run_len,
                });
                GroupChunk {
                    group_id: group.id,
                    runs,
                    original,
                }
            })
            .collect();
        Some(MeshGroups {
            model_id,
            translation: translation.copied().unwrap_or(Vec3::ZERO),
            vertex_list: VertexListRef(list_start as i32),
            other_vertex_list: VertexListRef(0),
            chunks,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A model with a vertex list at 0x60 (five vertices whose first position
    /// component is the vertex number times ten) and an id section at 0x48
    /// with the groups 5 (vertices 1, 2, 4) and 7 (vertex 0).
    fn model() -> Model {
        let mut bytes = vec![0u8; 0x60 + 0x18 + 5 * 16];
        bytes[0x10..0x14].copy_from_slice(&0x60u32.to_be_bytes());
        bytes[0x24..0x28].copy_from_slice(&0x48u32.to_be_bytes());
        bytes[0x76..0x78].copy_from_slice(&10u16.to_be_bytes());
        let words: Vec<i16> = vec![2, 5, 3, 1, 2, 4, 7, 1, 0];
        for (i, word) in words.iter().enumerate() {
            bytes[0x48 + 2 * i..0x4A + 2 * i].copy_from_slice(&word.to_be_bytes());
        }
        for v in 0..5usize {
            let at = 0x60 + 0x18 + v * 16;
            bytes[at..at + 2].copy_from_slice(&((v as i16) * 10).to_be_bytes());
            bytes[at + 12] = v as u8;
        }
        Model::new(bytes)
    }

    fn built() -> MeshGroups {
        MeshGroups::build(0x700, &model(), Some(&Vec3::new(1.0, 2.0, 3.0))).unwrap()
    }

    fn vertices() -> Vec<N64Vertex> {
        VertexList::parse(&model().as_bytes()[0x60..])
            .unwrap()
            .vertices()
            .to_vec()
    }

    #[test]
    fn builds_runs_and_copies() {
        let groups = built();
        assert_eq!(groups.model_id(), 0x700);
        assert_eq!(groups.vertex_list(), VertexListRef(0x60));
        assert_eq!(groups.chunks().len(), 2);
        assert_eq!(groups.chunks()[0].group_id(), 5);
        assert_eq!(
            groups.chunks()[0].runs(),
            [
                VertexRun { first: 1, count: 2 },
                VertexRun { first: 4, count: 1 }
            ]
        );
        let originals: Vec<u8> = groups.chunks()[0]
            .original()
            .iter()
            .map(|v| v.color[0])
            .collect();
        assert_eq!(originals, vec![1, 2, 4]);
        assert_eq!(
            groups.chunks()[1].runs(),
            [VertexRun { first: 0, count: 1 }]
        );
    }

    #[test]
    fn a_model_without_the_section_has_no_instance() {
        let mut bytes = model().as_bytes().to_vec();
        bytes[0x24..0x28].fill(0);
        assert_eq!(MeshGroups::build(1, &Model::new(bytes), None), None);
    }

    #[test]
    fn iterates_the_runs_of_a_group() {
        let groups = built();
        let mut vertices = vertices();
        let mut seen = Vec::new();
        groups.for_each_run(5, &mut vertices, |id, original, run| {
            seen.push((id, original.len(), run.len(), run[0].position[0]));
        });
        assert_eq!(seen, vec![(5, 2, 2, 10), (5, 1, 1, 40)]);
        groups.for_each_run(6, &mut vertices, |_, _, _| panic!("no such group"));
        let mut ids = Vec::new();
        groups.for_each_vertex_of_all_groups(&mut vertices, |id, original, vertex| {
            ids.push((id, original.color[0], vertex.color[0]));
        });
        assert_eq!(ids, vec![(5, 1, 1), (5, 2, 2), (5, 4, 4), (7, 0, 0)]);
    }

    #[test]
    fn the_box_follows_the_group_and_the_translation() {
        let groups = built();
        let model = model();
        let section = VertexGroups::parse(&model.as_bytes()[0x48..]).unwrap();
        let (min, max) = groups.group_bounding_box(&section, &vertices(), 5);
        assert_eq!((min.x, max.x), (11, 41));
        assert_eq!((min.y, max.y), (2, 2));
        assert_eq!(groups.group_center(&section, &vertices(), 5).x, 26);
        let (min, max) = groups.group_bounding_box(&section, &vertices(), 9);
        assert_eq!((min, max), (ShortVec3::default(), ShortVec3::default()));
        assert_eq!(group_vertex_count(&section, 5), 3);
        assert_eq!(group_vertex_count(&section, 9), 0);
    }
}
