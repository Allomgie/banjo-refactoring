//! Model files: the header with its sections, and the vertex list.
//!
//! Ported from `core2/1E8BFE0.c` (all 17 functions: the accessors of the
//! model header) and from the vertex-list half of `core2/1E8A670.c` (10 of its
//! 22 functions; the rest of that TU is the hitbox tests of
//! `bt_game::subsystems::collision` and the vertex colour tint of
//! `bt_render::model`). The four overlays of the `db` family that read
//! sections of a model are the submodules [`skeleton`], [`vertex_groups`],
//! [`vertex_normals`] and [`vpl`].
//!
//! # What the original does
//!
//! A model is one asset of type 0, inflated by the asset cache. The game keeps
//! a pointer to its first byte and reaches the parts of the file through a
//! header of offsets: at `+0x08` a halfword, at `+0x0C` to `+0x40` one word per
//! section (0 when the model has no such section), at `+0x48` a float. A
//! section pointer is the model's address plus its offset. The accessors of
//! `core2/1E8BFE0.c` do that addition. Most test the offset for 0 and return a
//! null pointer; the vertex list (`+0x10`), the word at `+0x0C` and the halfword at `+0x08` are added
//! without a test, so a model without them gives its own address.
//!
//! The vertex list is the part the rest of the game uses most: a 0x18-byte
//! header (the bounds as halfwords, a centre, two radii, and a count word that
//! holds twice the vertex count), then 16-byte vertices. The functions of
//! `core2/1E8A670.c` read its header, clone it and free the clone.
//!
//! # Shape of the port (R-4.8, D-23)
//!
//! * [`Model`] owns the bytes of one inflated model asset. Its accessors return
//!   offsets into the file, never pointers: `Option<u32>` where the original
//!   returns a pointer or null, a plain `u32` where it adds without a test.
//!   The typed parts of the file are parsed from those offsets:
//!   [`VertexList`] here, [`skeleton::Skeleton`], [`vertex_groups::VertexGroups`]
//!   and [`vertex_normals::VertexNormals`] in the submodules.
//! * The twelve zero-checked accessors of the header are one method,
//!   [`Model::section_offset`], with the section as a parameter ([`Section`]):
//!   they compute the same thing for different offsets (guide §6.7). Each
//!   original stays its own entry of the specification and is compared with
//!   that one method. `func_800B2824` takes a `Actor *` in the C, which is a
//!   model address in the game; it is the section at `+0x14`.
//! * The two unchecked accessors are [`Model::unchecked_section_offset`]; the
//!   halfword offset at `+0x08` is [`Model::texture_section_offset`].
//! * [`VertexList`] is parsed from the bytes of a list. Its methods are the
//!   accessors of `core2/1E8A670.c`. The clone (`func_800B2400`) is
//!   [`VertexList::clone`] and the byte image of the clone is
//!   [`VertexList::to_bytes`]; the free (`func_800B23E0`) is dropping the value.
//!
//! # Equivalence decisions
//!
//! * **Pointers become offsets.** A function that returns `model + offset`
//!   returns `offset`; the adapter of the oracle maps it back to a reference
//!   into the asset. A section whose offset points outside the file is not
//!   checked: the accessors only add. A reader of such a section ([`VertexList::parse`]
//!   and the parsers of the submodules) returns [`ModelError`] where the
//!   original would read whatever follows in memory. The 1145 models of the
//!   ROM have no such section (checked by the acceptance test).
//! * **The null check of `func_800B2720`.** The original tests the model
//!   address for 0 first. A [`Model`] always exists, so the test has no
//!   counterpart; the oracle passes real assets only.
//! * **Heap allocation and free disappear** (D-20, guide §6.6). `func_800B2400`
//!   allocates the clone on one end of the heap, selected by its second
//!   argument (`heap_alloc_sided`), and copies the list; the clone is a
//!   `Vec`-backed [`VertexList`], and the side the allocator takes it from has
//!   no meaning in the port, so the argument is dropped. The oracle serves
//!   `heap_alloc_sided` itself and compares the block, not the side
//!   (category A of the findings report). `func_800B23E0` frees a list: the
//!   value is dropped.
//! * **Integer instead of float where exact.** `func_800B2248` converts four
//!   halfwords to `f32`, takes `mlAbsF` of each, and truncates back to `int`.
//!   A halfword is exactly representable, so the result is the largest
//!   absolute value, which the port computes in integers; no conversion can
//!   trap.
//! * **`func_800B2354` returns a float.** The C declares an `unsigned short`
//!   return; the code converts the halfword to `f32` and returns it in the
//!   float register, and its callers declare `f32`. The port returns `f32`
//!   (category D of the findings report).
//!
//! # Findings
//!
//! See `reports/porting/bt_assets/model.md`.

pub mod skeleton;
pub mod vertex_groups;
pub mod vertex_normals;
pub mod vpl;

/// Why a part of a model could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelError {
    /// The bytes end before the part does.
    TooShort {
        /// Bytes the part needs, counted from its start.
        needed: usize,
        /// Bytes there are from its start to the end of the file.
        available: usize,
    },
    /// The part has a negative count.
    NegativeCount,
    /// The part names a negative index.
    NegativeIndex,
    /// The part steps to an offset before its start.
    OffsetBeforeStart,
    /// The model has no such section.
    MissingSection,
}

impl std::fmt::Display for ModelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModelError::TooShort { needed, available } => {
                write!(f, "needs {needed} bytes, {available} are left")
            }
            ModelError::NegativeCount => write!(f, "negative count"),
            ModelError::NegativeIndex => write!(f, "negative index"),
            ModelError::OffsetBeforeStart => write!(f, "offset before the start"),
            ModelError::MissingSection => write!(f, "the model has no such section"),
        }
    }
}

impl std::error::Error for ModelError {}

/// The big-endian halfword at `offset`.
///
/// # Panics
///
/// If the bytes end before `offset + 2`.
pub(crate) fn be_u16(bytes: &[u8], offset: usize) -> u16 {
    u16::from_be_bytes([bytes[offset], bytes[offset + 1]])
}

/// The big-endian signed halfword at `offset` (see [`be_u16`]).
pub(crate) fn be_i16(bytes: &[u8], offset: usize) -> i16 {
    be_u16(bytes, offset) as i16
}

/// The big-endian word at `offset` (see [`be_u16`]).
pub(crate) fn be_u32(bytes: &[u8], offset: usize) -> u32 {
    u32::from_be_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

/// The big-endian float at `offset` (see [`be_u16`]).
pub(crate) fn be_f32(bytes: &[u8], offset: usize) -> f32 {
    f32::from_bits(be_u32(bytes, offset))
}

/// The sections a model's header points to, by the header offset of their
/// word. The word holds the offset of the section from the start of the file,
/// or 0 when the model has none.
///
/// Where the game's use shows what a section is, the variant has that name.
/// The others are named by their header offset: their use is not visible in
/// the code that was decompiled (category Q of the findings report).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    /// The word at `+0x0C` (`func_800B2714`, no caller).
    AtOffset0C,
    /// The vertex list (`+0x10`): [`VertexList`].
    VertexList,
    /// The word at `+0x14` (`func_800B2824`).
    AtOffset14,
    /// The skeleton (`+0x18`): [`skeleton::Skeleton`].
    Skeleton,
    /// The collision list (`+0x1C`).
    Collision,
    /// The word at `+0x20` (`func_800B284C`).
    AtOffset20,
    /// The vertex groups (`+0x24`): [`vertex_groups::VertexGroups`].
    VertexGroups,
    /// The word at `+0x28` (`func_800B26F0`).
    AtOffset28,
    /// The word at `+0x2C` (`func_800B2808`, no caller).
    AtOffset2C,
    /// The light data of a map (`+0x30`).
    Lights,
    /// The word at `+0x34` (`func_800B2868`).
    AtOffset34,
    /// The vertex normals (`+0x38`): [`vertex_normals::VertexNormals`].
    VertexNormals,
    /// The word at `+0x3C` (`func_800B2784`, no caller).
    AtOffset3C,
    /// The word at `+0x40` (`func_800B2768`).
    AtOffset40,
}

impl Section {
    /// Where the section's offset word lies in the header.
    pub const fn header_offset(self) -> usize {
        match self {
            Section::AtOffset0C => 0x0C,
            Section::VertexList => 0x10,
            Section::AtOffset14 => 0x14,
            Section::Skeleton => 0x18,
            Section::Collision => 0x1C,
            Section::AtOffset20 => 0x20,
            Section::VertexGroups => 0x24,
            Section::AtOffset28 => 0x28,
            Section::AtOffset2C => 0x2C,
            Section::Lights => 0x30,
            Section::AtOffset34 => 0x34,
            Section::VertexNormals => 0x38,
            Section::AtOffset3C => 0x3C,
            Section::AtOffset40 => 0x40,
        }
    }
}

/// The bytes of one inflated model asset (asset type 0).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model {
    bytes: Vec<u8>,
}

impl Model {
    /// A model from the inflated bytes of its asset.
    pub fn new(bytes: Vec<u8>) -> Model {
        Model { bytes }
    }

    /// The bytes of the file.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The offset of a section from the start of the file, or `None` when the
    /// header holds 0 for it.
    ///
    /// This is the pattern `if (offset == 0) return 0; return model + offset`
    /// of twelve functions of `core2/1E8BFE0.c`, one per section:
    /// `func_800B26F0` ([`Section::AtOffset28`]), `func_800B2720`
    /// ([`Section::Collision`]), `func_800B274C` ([`Section::VertexGroups`]),
    /// `func_800B2768` ([`Section::AtOffset40`]), `func_800B2784`
    /// ([`Section::AtOffset3C`], no caller in the game), `func_800B27A0`
    /// ([`Section::VertexNormals`]), `func_800B27BC` ([`Section::Lights`]),
    /// `func_800B27E0` ([`Section::Skeleton`]), `func_800B2808`
    /// ([`Section::AtOffset2C`], no caller in the game), `func_800B2824`
    /// ([`Section::AtOffset14`]), `func_800B284C` ([`Section::AtOffset20`])
    /// and `func_800B2868` ([`Section::AtOffset34`]). No caller in the game
    /// means decomp `dd255b2`.
    ///
    /// # Panics
    ///
    /// If the file is shorter than the header word.
    #[doc(alias = "func_800B26F0")]
    #[doc(alias = "func_800B2720")]
    #[doc(alias = "func_800B274C")]
    #[doc(alias = "func_800B2768")]
    #[doc(alias = "func_800B2784")]
    #[doc(alias = "func_800B27A0")]
    #[doc(alias = "func_800B27BC")]
    #[doc(alias = "func_800B27E0")]
    #[doc(alias = "func_800B2808")]
    #[doc(alias = "func_800B2824")]
    #[doc(alias = "func_800B284C")]
    #[doc(alias = "func_800B2868")]
    pub fn section_offset(&self, section: Section) -> Option<u32> {
        match be_u32(&self.bytes, section.header_offset()) {
            0 => None,
            offset => Some(offset),
        }
    }

    /// The offset of a section from the start of the file, without the test
    /// for 0: a model without the section gives 0, the file itself.
    ///
    /// `func_800B2840` adds the word at `+0x10` ([`Section::VertexList`]);
    /// `func_800B2714` the word at `+0x0C` ([`Section::AtOffset0C`], no caller
    /// in the game, decomp `dd255b2`).
    ///
    /// # Panics
    ///
    /// If the file is shorter than the header word.
    #[doc(alias = "func_800B2714")]
    #[doc(alias = "func_800B2840")]
    pub fn unchecked_section_offset(&self, section: Section) -> u32 {
        be_u32(&self.bytes, section.header_offset())
    }

    /// The offset of the section the halfword at `+0x08` points to (added
    /// without a test; the halfword is signed). The game passes it to the
    /// `dbtex` overlay, so it is the texture section.
    ///
    /// # Panics
    ///
    /// If the file is shorter than 10 bytes.
    #[doc(alias = "func_800B27FC")]
    pub fn texture_section_offset(&self) -> i32 {
        i32::from(be_i16(&self.bytes, 0x08))
    }

    /// The signed halfword at `+0x0A` of the header (`func_800B270C`, no caller
    /// in the game, decomp `dd255b2`). Its meaning is not known.
    ///
    /// # Panics
    ///
    /// If the file is shorter than 12 bytes.
    #[doc(alias = "func_800B270C")]
    pub fn header_halfword_0a(&self) -> i16 {
        be_i16(&self.bytes, 0x0A)
    }

    /// The float at `+0x48` of the header (`func_800B27D8`, no caller in the
    /// game, decomp `dd255b2`). Its meaning is not known.
    ///
    /// # Panics
    ///
    /// If the file is shorter than 0x4C bytes.
    #[doc(alias = "func_800B27D8")]
    pub fn header_float_48(&self) -> f32 {
        be_f32(&self.bytes, 0x48)
    }

    /// The vertex count of the model's vertex list: the count word at `+0x16`
    /// of the list, halved. This is `func_800B2344` applied to the list that
    /// `func_800B2840` finds, as the overlay `dbvtxnormal` composes them.
    ///
    /// # Panics
    ///
    /// If the file ends before the count word.
    pub fn vertex_count(&self) -> i32 {
        let list = self.unchecked_section_offset(Section::VertexList) as usize;
        i32::from(be_u16(&self.bytes, list + VertexList::COUNT_WORD_OFFSET) >> 1)
    }

    /// The vertex list of the model.
    ///
    /// # Errors
    ///
    /// If the list does not fit in the file.
    pub fn vertex_list(&self) -> Result<VertexList, ModelError> {
        let start = self.unchecked_section_offset(Section::VertexList) as usize;
        VertexList::parse(self.bytes.get(start..).unwrap_or(&[]))
    }
}

/// One vertex of a vertex list: 16 bytes, three positions, a word that holds
/// a 15-bit vertex index and a flag, two texture coordinates and a colour.
///
/// The catalogue entry is `N64Vertex` (the vertex lists are asset content, so the type lives here).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct N64Vertex {
    /// X, Y and Z.
    pub position: [i16; 3],
    /// The low 15 bits are a vertex index (the map vertex buffer slot of the
    /// `vpl` copier); the top bit is a flag.
    pub flags: u16,
    /// S and T texture coordinates.
    pub texture: [i16; 2],
    /// Red, green, blue and alpha (or a normal, in the lists that use the
    /// vertex normals instead).
    pub color: [u8; 4],
}

impl N64Vertex {
    /// The size of a vertex in the file.
    pub const SIZE: usize = 16;

    /// Reads the vertex at the start of `bytes`.
    ///
    /// # Panics
    ///
    /// If `bytes` is shorter than [`N64Vertex::SIZE`].
    pub fn from_bytes(bytes: &[u8]) -> N64Vertex {
        N64Vertex {
            position: [be_i16(bytes, 0), be_i16(bytes, 2), be_i16(bytes, 4)],
            flags: be_u16(bytes, 6),
            texture: [be_i16(bytes, 8), be_i16(bytes, 10)],
            color: [bytes[12], bytes[13], bytes[14], bytes[15]],
        }
    }

    /// Writes the vertex to the start of `bytes`.
    ///
    /// # Panics
    ///
    /// If `bytes` is shorter than [`N64Vertex::SIZE`].
    pub fn write_to(&self, bytes: &mut [u8]) {
        for (i, v) in self.position.iter().enumerate() {
            bytes[i * 2..i * 2 + 2].copy_from_slice(&v.to_be_bytes());
        }
        bytes[6..8].copy_from_slice(&self.flags.to_be_bytes());
        bytes[8..10].copy_from_slice(&self.texture[0].to_be_bytes());
        bytes[10..12].copy_from_slice(&self.texture[1].to_be_bytes());
        bytes[12..16].copy_from_slice(&self.color);
    }
}

/// A model's vertex list: the header and the vertices, parsed from the file.
///
/// Dropping a list is `func_800B23E0` (the free of a clone); cloning it is
/// `func_800B2400`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[doc(alias = "func_800B23E0")]
#[doc(alias = "func_800B2400")]
pub struct VertexList {
    bounds_min: [i16; 3],
    bounds_max: [i16; 3],
    center: [i16; 3],
    radius: u16,
    draw_radius: u16,
    count_word: u16,
    vertices: Vec<N64Vertex>,
}

impl VertexList {
    /// The size of the header; the vertices follow it (`func_800B2190` returns
    /// the address of the first one).
    #[doc(alias = "func_800B2190")]
    pub const VERTICES_OFFSET: u32 = 0x18;

    /// Where the count word lies in the header.
    const COUNT_WORD_OFFSET: usize = 0x16;

    /// Reads a list from the bytes that start at its header. The bytes may
    /// continue past the list.
    ///
    /// # Errors
    ///
    /// If the bytes end before the header or the vertices do.
    pub fn parse(bytes: &[u8]) -> Result<VertexList, ModelError> {
        let header = Self::VERTICES_OFFSET as usize;
        if bytes.len() < header {
            return Err(ModelError::TooShort {
                needed: header,
                available: bytes.len(),
            });
        }
        let count_word = be_u16(bytes, Self::COUNT_WORD_OFFSET);
        let count = usize::from(count_word >> 1);
        let needed = header + count * N64Vertex::SIZE;
        if bytes.len() < needed {
            return Err(ModelError::TooShort {
                needed,
                available: bytes.len(),
            });
        }
        let vertices = (0..count)
            .map(|i| N64Vertex::from_bytes(&bytes[header + i * N64Vertex::SIZE..]))
            .collect();
        let triple = |at: usize| {
            [
                be_i16(bytes, at),
                be_i16(bytes, at + 2),
                be_i16(bytes, at + 4),
            ]
        };
        Ok(VertexList {
            bounds_min: triple(0),
            bounds_max: triple(6),
            center: triple(0x0C),
            radius: be_u16(bytes, 0x12),
            draw_radius: be_u16(bytes, 0x14),
            count_word,
            vertices,
        })
    }

    /// The byte image of the list: the header and the vertices, as the file
    /// and the clone of `func_800B2400` hold them.
    pub fn to_bytes(&self) -> Vec<u8> {
        let header = Self::VERTICES_OFFSET as usize;
        let mut bytes = vec![0; header + self.vertices.len() * N64Vertex::SIZE];
        for (i, v) in self.bounds_min.iter().enumerate() {
            bytes[i * 2..i * 2 + 2].copy_from_slice(&v.to_be_bytes());
        }
        for (i, v) in self.bounds_max.iter().enumerate() {
            bytes[6 + i * 2..8 + i * 2].copy_from_slice(&v.to_be_bytes());
        }
        for (i, v) in self.center.iter().enumerate() {
            bytes[0x0C + i * 2..0x0E + i * 2].copy_from_slice(&v.to_be_bytes());
        }
        bytes[0x12..0x14].copy_from_slice(&self.radius.to_be_bytes());
        bytes[0x14..0x16].copy_from_slice(&self.draw_radius.to_be_bytes());
        bytes[0x16..0x18].copy_from_slice(&self.count_word.to_be_bytes());
        for (i, v) in self.vertices.iter().enumerate() {
            v.write_to(&mut bytes[header + i * N64Vertex::SIZE..]);
        }
        bytes
    }

    /// The private copy of the list that `func_80100D24` keeps for an
    /// instance: the clone of `func_800B2400` with the low bit of the count
    /// word set (the one-bit field at the end of the word).
    pub fn with_copy_flag(&self) -> VertexList {
        let mut copy = self.clone();
        copy.count_word |= 1;
        copy
    }

    /// The vertices.
    pub fn vertices(&self) -> &[N64Vertex] {
        &self.vertices
    }

    /// The vertices, for the colour tint and the copy of the `vpl` overlay.
    pub fn vertices_mut(&mut self) -> &mut [N64Vertex] {
        &mut self.vertices
    }

    /// The smallest and the largest corner of the bounds, as the `int` triples
    /// `func_800B2198` writes.
    #[doc(alias = "func_800B2198")]
    pub fn bounds_as_i32(&self) -> ([i32; 3], [i32; 3]) {
        (
            self.bounds_min.map(i32::from),
            self.bounds_max.map(i32::from),
        )
    }

    /// The same corners as the `f32` triples `func_800B21CC` writes.
    #[doc(alias = "func_800B21CC")]
    pub fn bounds_as_f32(&self) -> ([f32; 3], [f32; 3]) {
        (
            self.bounds_min.map(f32::from),
            self.bounds_max.map(f32::from),
        )
    }

    /// The largest absolute value among the horizontal bounds: the X and Z of
    /// the smallest corner and of the largest corner (`func_800B2248`).
    #[doc(alias = "func_800B2248")]
    pub fn max_horizontal_extent(&self) -> i32 {
        [
            self.bounds_min[0],
            self.bounds_min[2],
            self.bounds_max[0],
            self.bounds_max[2],
        ]
        .into_iter()
        .map(|v| i32::from(v).abs())
        .max()
        .unwrap_or(0)
    }

    /// Where the vertices start and end, as offsets from the start of the list
    /// (`func_800B2324`).
    #[doc(alias = "func_800B2324")]
    pub fn vertex_range(&self) -> (u32, u32) {
        let start = Self::VERTICES_OFFSET;
        let count = u32::from(self.count_word) >> 1;
        (start, start + count * 16)
    }

    /// The number of vertices: the count word halved (`func_800B2344`).
    #[doc(alias = "func_800B2344")]
    pub fn vertex_count(&self) -> i32 {
        i32::from(self.count_word >> 1)
    }

    /// The halfword at `+0x14` as a float, the radius the game uses to cull
    /// the model and to test a sphere against it (`func_800B2354`). The C
    /// declares an `unsigned short` return; the code returns a float.
    #[doc(alias = "func_800B2354")]
    pub fn draw_radius(&self) -> f32 {
        f32::from(self.draw_radius)
    }

    /// The centre of the bounds and the radius around it, as floats
    /// (`func_800B237C`).
    #[doc(alias = "func_800B237C")]
    pub fn center_and_radius(&self) -> ([f32; 3], f32) {
        (self.center.map(f32::from), f32::from(self.radius))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_list(count: u16) -> Vec<u8> {
        let mut bytes = vec![0u8; 0x18 + usize::from(count) * 16];
        let words: [i16; 9] = [-5, 6, -7, 8, 9, -10, 11, -12, 13];
        for (i, w) in words.iter().enumerate() {
            bytes[i * 2..i * 2 + 2].copy_from_slice(&w.to_be_bytes());
        }
        bytes[0x12..0x14].copy_from_slice(&300u16.to_be_bytes());
        bytes[0x14..0x16].copy_from_slice(&40_000u16.to_be_bytes());
        bytes[0x16..0x18].copy_from_slice(&(count * 2 + 1).to_be_bytes());
        for i in 0..usize::from(count) {
            for k in 0..16 {
                bytes[0x18 + i * 16 + k] = (i * 16 + k) as u8;
            }
        }
        bytes
    }

    #[test]
    fn vertex_list_round_trips() {
        let bytes = sample_list(3);
        let list = VertexList::parse(&bytes).unwrap();
        assert_eq!(list.to_bytes(), bytes);
        assert_eq!(list.vertex_count(), 3);
        assert_eq!(list.vertices().len(), 3);
        assert_eq!(list.vertex_range(), (0x18, 0x18 + 48));
    }

    #[test]
    fn vertex_list_accessors() {
        let list = VertexList::parse(&sample_list(2)).unwrap();
        assert_eq!(list.bounds_as_i32(), ([-5, 6, -7], [8, 9, -10]));
        assert_eq!(list.bounds_as_f32(), ([-5.0, 6.0, -7.0], [8.0, 9.0, -10.0]));
        assert_eq!(list.max_horizontal_extent(), 10);
        assert_eq!(list.center_and_radius(), ([11.0, -12.0, 13.0], 300.0));
        assert_eq!(list.draw_radius(), 40_000.0);
    }

    #[test]
    fn short_lists_are_refused() {
        assert!(VertexList::parse(&[0; 8]).is_err());
        let mut bytes = sample_list(3);
        bytes.truncate(bytes.len() - 1);
        assert!(matches!(
            VertexList::parse(&bytes),
            Err(ModelError::TooShort { .. })
        ));
    }

    #[test]
    fn sections_are_offsets_or_none() {
        let mut bytes = vec![0u8; 0x4C];
        bytes[0x1C..0x20].copy_from_slice(&0x40u32.to_be_bytes());
        bytes[0x10..0x14].copy_from_slice(&0x4Cu32.to_be_bytes());
        bytes[8..10].copy_from_slice(&(-4i16).to_be_bytes());
        let model = Model::new(bytes);
        assert_eq!(model.section_offset(Section::Collision), Some(0x40));
        assert_eq!(model.section_offset(Section::Skeleton), None);
        assert_eq!(model.unchecked_section_offset(Section::VertexList), 0x4C);
        assert_eq!(model.unchecked_section_offset(Section::AtOffset0C), 0);
        assert_eq!(model.texture_section_offset(), -4);
    }
}
