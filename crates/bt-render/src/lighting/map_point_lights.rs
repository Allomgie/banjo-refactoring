//! The cell grid of the map's point lights and the per-frame recolouring of
//! the map's vertices.
//!
//! Ported from `overlays/rt/light.c` (decomp `dd255b2`, overlay `rtlight`),
//! seven functions. The callers are `overlays/gc/mapDll.c` (builds and frees
//! the grid of each of the map's two model layers) and `core2/1E97EF0.c` (the
//! map model's draw, which updates the grid every frame).
//!
//! # What the original does
//!
//! At map load, `rtlight_entrypoint_1` builds one block in the heap over the
//! map's light section ([`LightSection`]): a header (the section, the cell
//! size and its inverse, the number of cells), then one 32-byte cell for each
//! cell of the section's grid, then one 12-byte record for each vertex index
//! of the section. A cell that holds no vertex is marked `dirty = -1`. Any
//! other cell gets a bounding box (the cell's box, 20 units larger on every
//! side), the range of its records (`first`, `count`), `dirty = 0` and room
//! for 15 light ids (the slots, 0 for free). A record holds a vertex index and
//! the vertex's colour at load (the *baked* colour, after the pre-lighting of
//! [`super::vertex_prelight`]), plus three `s16` for the sum of one frame.
//!
//! Each frame `rtlight_entrypoint_2` walks the point lights of the light list
//! that changed this frame and have bit 1 set (`func_800C8760(2, 2)` and
//! `func_800C878C`): it removes the light from every cell that holds it, and
//! puts it into the first free slot of every cell its sphere overlaps
//! (`func_8080036C_rtlight` collects those cells in a scratch list of at most
//! 150). Every cell it touches gets `dirty = flag`. Then each cell with
//! `dirty > 0` that is visible (`func_800E3DC0` on its box) is recoloured:
//! with no light in a slot the vertices get their baked colour back; with
//! lights, each record starts from its baked colour and every light adds its
//! colour scaled by a fixed-point falloff (`func_80800544_rtlight` and
//! `func_808005AC_rtlight` convert the light's position and radii to
//! integers). The sums are clamped to 255 and written to the vertex colours.
//! The cell's `dirty` is decremented, so a cell is recoloured `flag` times
//! after the last change.
//!
//! # Rust shape
//!
//! [`PointLightGrid`] owns the block: the header's fields, a `Vec` of
//! [`LightCell`] and a `Vec` of [`VertexRecord`]. The section stays outside:
//! the grid keeps a copy of the few header fields that `func_8080036C_rtlight`
//! and `func_80800000_rtlight` read ([`GridBounds`]), as the original keeps a
//! pointer to the section for them. The vertices are the map model's vertex
//! slice ([`N64Vertex`]); the lights are the [`LightList`]. The scratch list
//! `D_80135550` is a [`CellScratch`] that the caller owns and passes in (it
//! holds the cells as indices); its capacity (150) is a constant. The
//! visibility test of `func_800E3DC0` is a closure over the cell's index and box
//! ([`bt_core::math::vec3::ShortVec3`] corners): the game passes
//! `bt_render::camera::current::short_box_is_visible` with the current view.
//! `rtlight_entrypoint_0` frees the block: [`PointLightGrid::release`].
//!
//! # Equivalence decisions
//!
//! - **The unused arguments.** `rtlight_entrypoint_1` and
//!   `rtlight_entrypoint_2` have a third argument that nothing reads; the
//!   port leaves it out. `model` is the vertex slice.
//! - **Memory the original leaves unwritten.** The block comes from
//!   `heap_alloc`, whose memory is not cleared on the console. A cell that
//!   holds no vertices keeps all but its `dirty` byte, and the `sum` of every
//!   record, unwritten until the first frame. The port starts them from zero.
//!   \[A\]: nothing reads them before they are written (the functions skip a
//!   cell with `dirty < 0`, and a record's sum is written before it is read);
//!   the oracle serves zeroed memory, so it cannot see a difference.
//! - **Widths of the cell fields.** `first` and `count` are `u16` in the
//!   builder and `s16` in the per-frame update, as the C declares them (two
//!   views of one struct). A map has at most 32767 vertices (the count word of
//!   a vertex list is 16 bits and holds twice the number), so the two
//!   readings agree \[A\]; the port keeps the stored `u16` and reads the
//!   signed value in the update, and panics on a negative start. The cell
//!   count is `u16` in the builder and `s16` in the update too; the port
//!   does not read it signed, and a map has far fewer than 32768 cells \[A\].
//! - **The grid's consistency.** `func_8080036C_rtlight` computes a cell
//!   index from the section's strides and reads the cell's `dirty` byte
//!   wherever that index lands. For a section whose strides and last cell fit
//!   its cell count the index is in range; for any other it would read
//!   outside the block. The port panics on an index outside the cells
//!   \[A\].
//! - **Light ids in the slots** are bytes. The original stores an id
//!   truncated to 8 bits and compares a slot with the full id, so a light
//!   with an id above 255 is stored as another id and never found again;
//!   the port does the same. The lights of a map are far fewer \[A\].
//!   A slot that names a light that is not in the list reads beyond the list
//!   in the original; the port panics \[A\].
//! - **The scratch list is dead between calls.** The original keeps it in a
//!   global that all grids share; nothing reads it except the caller of the
//!   call that wrote it. The port passes it in so that its leftover entries
//!   (past the live ones) are what the original's are.
//! - **Division by zero.** `func_80800000_rtlight` divides by the section's
//!   strides; a stride of 0 stops the original, and the port panics. A cell
//!   size of 0 does not stop the builder (`1 / 0` is infinity on both
//!   sides); the collection then converts the infinity and stops.
//! - **Integer widths** follow the C: positions and radii of lights are
//!   converted to `s32`, the squared distance is a wrapping `s32` sum, the
//!   falloff products wrap, the colour sums are `s16` (stored truncated) and
//!   a written colour is the low byte of the sum clamped from above at 255.
//!
//! # Findings
//!
//! See `reports/porting/bt_render/lighting.md`, part 4.

use super::light_list::{LightId, LightList, PointLight};
use super::light_section::LightSection;
use bt_assets::model::N64Vertex;
use bt_core::math::color::IntRgb;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{ShortVec3, Vec3};

/// The number of light slots in a cell.
pub const LIGHT_SLOTS: usize = 15;

/// The capacity of the scratch list of overlapping cells (`D_80135550`).
pub const CELL_LIST_CAPACITY: usize = 150;

/// How far a cell's box is padded, in world units.
const CELL_PADDING: i32 = 20;

/// The flag mask the lights are searched with in the per-frame update
/// (`func_800C8760(2, 2)`).
pub const UPDATED_LIGHT_FLAG: i32 = 2;

/// The `dirty` value of a cell without vertices.
const EMPTY_CELL: i8 = -1;

/// The factor from the light's inner radius to its fixed-point form.
const RADIUS_SCALE: f32 = 256.0;

/// The factor from a light's inverse range to its fixed-point form.
const INVERSE_RANGE_SCALE: f32 = 16384.0;

/// Full strength in the fixed-point scale of the update (`1.0` in 16.16).
const FULL_SCALE: i32 = 0x10000;

/// The falloff at the inner radius (`1.0` in 2.14).
const FALLOFF_ONE: i32 = 0x4000;

/// The fields of a light section that locate its cells in space.
///
/// Catalogue view: `RtLightGrid32_80800000_rtlight` and
/// `RtLightGrid32_8080036C_rtlight`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GridBounds {
    /// The first cell of the grid, per axis.
    pub origin: [i16; 3],
    /// The last cell of the grid, per axis.
    pub last_cell: [i16; 3],
    /// Cells per row.
    pub stride_y: u16,
    /// Cells per layer.
    pub stride_z: u16,
}

impl GridBounds {
    /// The bounds the section holds.
    pub fn of_section(section: &LightSection) -> GridBounds {
        GridBounds {
            origin: section.origin(),
            last_cell: section.last_cell(),
            stride_y: section.stride_y(),
            stride_z: section.stride_z(),
        }
    }

    /// The grid coordinates of a cell, from its index: the remainders of the
    /// index by the strides, plus the grid's origin.
    ///
    /// # Panics
    ///
    /// If a stride is 0 (the original divides by it and stops).
    #[doc(alias = "func_80800000_rtlight")]
    pub fn cell_coordinates(&self, cell_index: i32) -> [i32; 3] {
        let stride_z = i32::from(self.stride_z);
        let stride_y = i32::from(self.stride_y);
        let z = cell_index / stride_z;
        let y = (cell_index % stride_z) / stride_y;
        let x = (cell_index % stride_z) % stride_y;
        [
            x.wrapping_add(i32::from(self.origin[0])),
            y.wrapping_add(i32::from(self.origin[1])),
            z.wrapping_add(i32::from(self.origin[2])),
        ]
    }
}

/// One cell of the grid: 32 bytes in the original (catalogue views
/// `RtCell_rtlight_entrypoint_1`, `RtCell_8080036C_rtlight` and
/// `RtCell_rtlight_entrypoint_2`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LightCell {
    /// The ids of the lights that touch the cell; 0 is a free slot.
    pub slots: [u8; LIGHT_SLOTS],
    /// -1: no vertices. Otherwise the number of frames the vertex colours
    /// still have to be rewritten.
    pub dirty: i8,
    /// The lower corner of the cell's box.
    pub min: [i16; 3],
    /// The upper corner of the cell's box.
    pub max: [i16; 3],
    /// The first record of the cell (as stored; the update reads it signed).
    pub first: u16,
    /// The number of records of the cell (as stored; the update reads it
    /// signed).
    pub count: u16,
}

/// One vertex of a cell: 12 bytes in the original (catalogue views
/// `RtLight_rtlight_entrypoint_1` and `RtLight_rtlight_entrypoint_2`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VertexRecord {
    /// The colour sum of the frame being computed.
    pub sum: [i16; 3],
    /// The index of the vertex in the model's vertex list.
    pub vertex_index: i16,
    /// The vertex colour at load.
    pub baked_color: [u8; 3],
}

/// The scratch list of cells that a light's sphere overlaps (`D_80135550`):
/// at most [`CELL_LIST_CAPACITY`] entries, each the index of a cell.
///
/// The entries past the live ones are what earlier calls left. Until the first
/// collection the original's end pointer is NULL ([`CellScratch::has_run`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellScratch {
    entries: [Option<usize>; CELL_LIST_CAPACITY],
    len: usize,
    has_run: bool,
}

impl CellScratch {
    /// An empty list whose entries have never been written.
    pub fn new() -> CellScratch {
        CellScratch {
            entries: [None; CELL_LIST_CAPACITY],
            len: 0,
            has_run: false,
        }
    }

    /// The number of live entries.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether a collection has run: before it the original's end pointer is
    /// NULL, after it the end of the live entries.
    pub fn has_run(&self) -> bool {
        self.has_run
    }

    /// Whether no entry is live.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The cell index in entry `slot`: live below [`CellScratch::len`], a
    /// leftover of an earlier call (or never written, `None`) from there on.
    ///
    /// # Panics
    ///
    /// If `slot` is not below [`CELL_LIST_CAPACITY`].
    pub fn entry(&self, slot: usize) -> Option<usize> {
        self.entries[slot]
    }

    fn push(&mut self, cell: usize) {
        if self.len < CELL_LIST_CAPACITY {
            self.entries[self.len] = Some(cell);
            self.len += 1;
        }
    }
}

impl Default for CellScratch {
    fn default() -> CellScratch {
        CellScratch::new()
    }
}

/// The grid of the map's point lights over one model layer.
///
/// The catalogue entry is `PointLightGrid`; the decomp's views of the block
/// are `RtOut_rtlight_entrypoint_1`, `RtOut_8080036C_rtlight` and
/// `RtOut_rtlight_entrypoint_2`. Dropping the value frees the block
/// (`rtlight_entrypoint_0`, [`PointLightGrid::release`]).
#[derive(Debug, Clone, PartialEq)]
#[doc(alias = "RtOut_rtlight_entrypoint_1")]
pub struct PointLightGrid {
    /// The part of the section that places the cells.
    pub bounds: GridBounds,
    /// The edge of a cell in world units.
    pub cell_size: i16,
    /// `1 / cell_size`, computed in single precision.
    pub inverse_cell_size: f32,
    /// The cells, in the order of the section's cell table.
    pub cells: Vec<LightCell>,
    /// The records of all cells, one for each vertex index of the section.
    pub records: Vec<VertexRecord>,
}

/// Writes the integer form of a light's position into `out`, for the update's
/// distances.
///
/// The position is converted from the light's float form by truncation, one
/// component after the other.
///
/// # Panics
///
/// Where the console stops the game: a component out of the `i32` range
/// ([`truncate_to_i32`]).
#[doc(alias = "func_80800544_rtlight")]
pub fn fixed_light_position(lights: &LightList, light: LightId, out: &mut [i32; 3]) {
    let mut position = Vec3::ZERO;
    lights.position(light, &mut position);
    out[0] = truncate_to_i32(position.x);
    out[1] = truncate_to_i32(position.y);
    out[2] = truncate_to_i32(position.z);
}

/// Writes the radii of a light into `out` in the fixed point of the update: the
/// inner radius times 256, the outer radius squared, and the inverse range
/// times 16384 (all truncated, one after the other: a light whose inverse
/// range is too large for the third stops the original after the first two
/// are written, and so it does the port).
///
/// # Panics
///
/// Where the console stops the game: a value out of the `i32` range
/// ([`truncate_to_i32`]).
#[doc(alias = "func_808005AC_rtlight")]
pub fn fixed_light_radii(lights: &LightList, light: LightId, out: &mut [i32; 3]) {
    let mut radii = [0.0f32; 3];
    lights.radii_and_inverse_range(light, &mut radii);
    out[0] = truncate_to_i32(radii[0] * RADIUS_SCALE);
    out[1] = truncate_to_i32(radii[1] * radii[1]);
    out[2] = truncate_to_i32(radii[2] * INVERSE_RANGE_SCALE);
}

impl PointLightGrid {
    /// Builds the grid over the vertices that the section lists.
    ///
    /// `vertices` is the model's vertex list: the baked colour of a record is
    /// the colour of the vertex its index names.
    ///
    /// # Panics
    ///
    /// If an index of the section is negative or beyond `vertices`, or the
    /// section's strides are 0 for a cell with vertices (the original
    /// divides by them).
    #[doc(alias = "rtlight_entrypoint_1")]
    pub fn build(section: &LightSection, vertices: &[N64Vertex]) -> PointLightGrid {
        let bounds = GridBounds::of_section(section);
        let cell_size = section.cell_size();
        let cells = (0..usize::from(section.cell_count()))
            .map(|index| {
                let (first, count) = section.cell(index);
                if count == 0 {
                    return LightCell {
                        dirty: EMPTY_CELL,
                        ..LightCell::default()
                    };
                }
                let at = bounds.cell_coordinates(index as i32);
                let mut cell = LightCell {
                    first,
                    count,
                    ..LightCell::default()
                };
                for (axis, &coordinate) in at.iter().enumerate() {
                    let low = coordinate.wrapping_mul(i32::from(cell_size));
                    let high = coordinate
                        .wrapping_add(1)
                        .wrapping_mul(i32::from(cell_size));
                    cell.min[axis] = low.wrapping_sub(CELL_PADDING) as i16;
                    cell.max[axis] = high.wrapping_add(CELL_PADDING) as i16;
                }
                cell
            })
            .collect();
        let records = section
            .vertex_indices()
            .map(|index| {
                let vertex = &vertices[usize::try_from(index).expect("a vertex index")];
                VertexRecord {
                    sum: [0; 3],
                    vertex_index: index,
                    baked_color: [vertex.color[0], vertex.color[1], vertex.color[2]],
                }
            })
            .collect();
        PointLightGrid {
            bounds,
            cell_size,
            inverse_cell_size: 1.0 / f32::from(cell_size),
            cells,
            records,
        }
    }

    /// Frees the grid.
    #[doc(alias = "rtlight_entrypoint_0")]
    pub fn release(self) {}

    /// Collects the cells that the sphere (`position`, `radius`) overlaps
    /// and that hold vertices, in the order z, y, x, into `scratch`.
    ///
    /// The list is cut at [`CELL_LIST_CAPACITY`] entries: the cells after
    /// that are dropped, as the original does.
    ///
    /// # Panics
    ///
    /// For the float-to-integer conversions of the bounds (see
    /// [`truncate_to_i32`]) and if a cell index falls outside the grid.
    #[doc(alias = "func_8080036C_rtlight")]
    pub fn collect_overlapping_cells(
        &self,
        position: &[f32; 3],
        radius: f32,
        scratch: &mut CellScratch,
    ) {
        let mut low = [0i32; 3];
        let mut high = [0i32; 3];
        for axis in 0..3 {
            let min_f = position[axis] - radius;
            let max_f = position[axis] + radius;
            let mut min_cell = truncate_to_i32(self.inverse_cell_size * min_f);
            let mut max_cell = truncate_to_i32(self.inverse_cell_size * max_f);
            if min_f < 0.0 {
                min_cell = min_cell.wrapping_sub(1);
            }
            if max_f < 0.0 {
                max_cell = max_cell.wrapping_sub(1);
            }
            let origin = i32::from(self.bounds.origin[axis]);
            let last = i32::from(self.bounds.last_cell[axis]);
            if min_cell < origin {
                min_cell = origin;
            }
            if last < min_cell {
                min_cell = last;
            }
            if max_cell < origin {
                max_cell = origin;
            }
            if last < max_cell {
                max_cell = last;
            }
            low[axis] = min_cell - origin;
            high[axis] = max_cell - origin;
        }
        scratch.len = 0;
        scratch.has_run = true;
        let stride_y = i32::from(self.bounds.stride_y);
        let stride_z = i32::from(self.bounds.stride_z);
        for z in low[2]..=high[2] {
            for y in low[1]..=high[1] {
                for x in low[0]..=high[0] {
                    let index = stride_z
                        .wrapping_mul(z)
                        .wrapping_add(x)
                        .wrapping_add(y.wrapping_mul(stride_y));
                    let index = usize::try_from(index).expect("a cell index");
                    if self.cells[index].dirty >= 0 {
                        scratch.push(index);
                    }
                }
            }
        }
    }

    /// The per-frame update: assigns the point lights to the cells they
    /// overlap and recolours the vertices of the visible cells that changed.
    ///
    /// `flag` is the number of frames a changed cell is recoloured.
    /// `is_visible` answers whether the box of a cell is in view: it gets the
    /// cell's index and the two corners of its box.
    ///
    /// # Panics
    ///
    /// If a cell names records or vertices that do not exist, or a slot
    /// names a light that is not in the list; for the float-to-integer
    /// conversions (see [`truncate_to_i32`]).
    #[doc(alias = "rtlight_entrypoint_2")]
    pub fn update(
        &mut self,
        lights: &LightList,
        vertices: &mut [N64Vertex],
        flag: i32,
        scratch: &mut CellScratch,
        is_visible: &mut impl FnMut(usize, &ShortVec3, &ShortVec3) -> bool,
    ) {
        let is_updated = |light: &PointLight, mask: i32| light.changed_flags_match(mask) != 0;
        let mut light = lights.find_first(is_updated, UPDATED_LIGHT_FLAG);
        while light != 0 {
            for cell in &mut self.cells {
                if cell.dirty < 0 {
                    continue;
                }
                if let Some(slot) = cell.slots.iter().position(|&s| i32::from(s) == light) {
                    cell.slots[slot] = 0;
                    cell.dirty = flag as i8;
                }
            }
            let id = LightId(light);
            let mut position = Vec3::ZERO;
            lights.position(id, &mut position);
            let mut radii = [0.0f32; 2];
            lights.radii(id, &mut radii);
            self.collect_overlapping_cells(
                &[position.x, position.y, position.z],
                radii[1],
                scratch,
            );
            for entry in 0..scratch.len() {
                let index = scratch.entry(entry).expect("a live entry");
                let cell = &mut self.cells[index];
                if let Some(slot) = cell.slots.iter().position(|&s| s == 0) {
                    cell.slots[slot] = light as u8;
                    cell.dirty = flag as i8;
                }
            }
            light = lights.find_next(light, is_updated, UPDATED_LIGHT_FLAG);
        }
        for cell_index in 0..self.cells.len() {
            let cell = self.cells[cell_index];
            if cell.dirty <= 0 {
                continue;
            }
            let min = ShortVec3 {
                x: cell.min[0],
                y: cell.min[1],
                z: cell.min[2],
            };
            let max = ShortVec3 {
                x: cell.max[0],
                y: cell.max[1],
                z: cell.max[2],
            };
            if !is_visible(cell_index, &min, &max) {
                continue;
            }
            let first = usize::try_from(cell.first as i16).expect("a record index");
            let count = usize::try_from(cell.count as i16).unwrap_or(0);
            let records = &mut self.records[first..first + count];
            match cell.slots.iter().position(|&s| s != 0) {
                None => {
                    for record in records.iter() {
                        let vertex = &mut vertices[vertex_slot(record.vertex_index)];
                        vertex.color[..3].copy_from_slice(&record.baked_color);
                    }
                }
                Some(first_used) => {
                    for record in records.iter_mut() {
                        record.sum = record.baked_color.map(i16::from);
                    }
                    for &slot in &cell.slots[first_used..] {
                        if slot == 0 {
                            continue;
                        }
                        let id = LightId(i32::from(slot));
                        let mut light_pos = [0; 3];
                        fixed_light_position(lights, id, &mut light_pos);
                        let mut radius = [0; 3];
                        fixed_light_radii(lights, id, &mut radius);
                        let mut rgb = IntRgb::default();
                        lights.color_or_black(id, &mut rgb);
                        let light_col = [rgb.r, rgb.g, rgb.b];
                        for record in records.iter_mut() {
                            let vertex = &vertices[vertex_slot(record.vertex_index)];
                            add_light(record, vertex, &light_pos, &radius, &light_col);
                        }
                    }
                    for record in records.iter() {
                        let vertex = &mut vertices[vertex_slot(record.vertex_index)];
                        for (channel, sum) in vertex.color.iter_mut().zip(record.sum) {
                            let value = i32::from(sum);
                            *channel = if value >= 0x100 { 0xFF } else { value as u8 };
                        }
                    }
                }
            }
            self.cells[cell_index].dirty -= 1;
        }
    }
}

fn vertex_slot(index: i16) -> usize {
    usize::try_from(index).unwrap_or_else(|_| panic!("negative vertex index {index}"))
}

/// Adds one light's share to the colour sum of a record.
fn add_light(
    record: &mut VertexRecord,
    vertex: &N64Vertex,
    light_pos: &[i32; 3],
    radius: &[i32; 3],
    light_col: &[i32; 3],
) {
    let dx = light_pos[0].wrapping_sub(i32::from(vertex.position[0]));
    let dy = light_pos[1].wrapping_sub(i32::from(vertex.position[1]));
    let dz = light_pos[2].wrapping_sub(i32::from(vertex.position[2]));
    let squared = dx
        .wrapping_mul(dx)
        .wrapping_add(dy.wrapping_mul(dy))
        .wrapping_add(dz.wrapping_mul(dz));
    if squared >= radius[1] {
        return;
    }
    let mut dist = squared;
    if squared != 0 {
        dist = truncate_to_i32((squared as f32).sqrt() * RADIUS_SCALE);
    }
    let scale = if radius[0] < dist {
        let falloff =
            FALLOFF_ONE.wrapping_sub(dist.wrapping_sub(radius[0]).wrapping_mul(radius[2]) >> 8);
        falloff.wrapping_shl(2)
    } else {
        FULL_SCALE
    };
    for (sum, &colour) in record.sum.iter_mut().zip(light_col) {
        *sum = i32::from(*sum).wrapping_add(colour.wrapping_mul(scale) >> 16) as i16;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coordinates_split_the_index() {
        let bounds = GridBounds {
            origin: [-2, 5, 10],
            last_cell: [0; 3],
            stride_y: 4,
            stride_z: 12,
        };
        // index 30 = layer 2, remainder 6 = row 1, column 2.
        assert_eq!(bounds.cell_coordinates(30), [0, 6, 12]);
    }

    #[test]
    fn scratch_stops_at_its_capacity() {
        let mut scratch = CellScratch::new();
        for cell in 0..CELL_LIST_CAPACITY + 5 {
            scratch.push(cell);
        }
        assert_eq!(scratch.len(), CELL_LIST_CAPACITY);
        assert_eq!(scratch.entry(CELL_LIST_CAPACITY - 1), Some(149));
    }

    fn empty_grid(cells: usize) -> PointLightGrid {
        PointLightGrid {
            bounds: GridBounds {
                origin: [0; 3],
                last_cell: [(cells - 1) as i16, 0, 0],
                stride_y: cells as u16,
                stride_z: cells as u16,
            },
            cell_size: 10,
            inverse_cell_size: 0.1,
            cells: vec![LightCell::default(); cells],
            records: Vec::new(),
        }
    }

    #[test]
    fn a_sphere_collects_the_cells_it_overlaps() {
        let mut grid = empty_grid(4);
        grid.cells[2].dirty = -1;
        let mut scratch = CellScratch::new();
        grid.collect_overlapping_cells(&[15.0, 0.0, 0.0], 12.0, &mut scratch);
        // x from 3 to 27 is the cells 0 to 2; cell 2 has no vertices.
        assert_eq!(
            (0..scratch.len())
                .map(|i| scratch.entry(i))
                .collect::<Vec<_>>(),
            [Some(0), Some(1)]
        );
    }

    fn section_bytes() -> Vec<u8> {
        let mut bytes = vec![0u8; 0x18];
        // Origin 0, last cell (1, 0, 0), strides 2 and 2, two cells of size 10,
        // three indices.
        bytes[6..8].copy_from_slice(&1i16.to_be_bytes());
        bytes[0xC..0xE].copy_from_slice(&2u16.to_be_bytes());
        bytes[0xE..0x10].copy_from_slice(&2u16.to_be_bytes());
        bytes[0x10..0x12].copy_from_slice(&2u16.to_be_bytes());
        bytes[0x12..0x14].copy_from_slice(&10i16.to_be_bytes());
        bytes[0x14..0x18].copy_from_slice(&3i32.to_be_bytes());
        for value in [0u16, 2, 2, 1, 0, 1, 2] {
            bytes.extend_from_slice(&value.to_be_bytes());
        }
        bytes
    }

    fn vertex(x: i16, color: [u8; 3]) -> N64Vertex {
        N64Vertex {
            position: [x, 0, 0],
            flags: 0,
            texture: [0; 2],
            color: [color[0], color[1], color[2], 99],
        }
    }

    #[test]
    fn a_light_recolours_the_cells_it_touches() {
        let bytes = section_bytes();
        let section = LightSection::new(&bytes).unwrap();
        let mut vertices = [
            vertex(5, [10, 20, 30]),
            vertex(6, [1, 2, 3]),
            vertex(15, [4, 5, 6]),
        ];
        let mut grid = PointLightGrid::build(&section, &vertices);
        assert_eq!(grid.cells[1].min, [-10, -20, -20]);
        assert_eq!(grid.cells[1].max, [40, 30, 30]);
        assert_eq!(grid.records[2].baked_color, [4, 5, 6]);
        let light = PointLight {
            position: ShortVec3 { x: 5, y: 0, z: 0 },
            inner_radius: 0,
            outer_radius: 10,
            color: bt_core::math::color::Rgb8 {
                r: 100,
                g: 0,
                b: 255,
            },
            inverse_range: 0.1,
            claimed: 1,
            flags: 2,
            changed: 1,
            lit: 1,
            switched_off: 0,
            moved: 0,
        };
        let lights = LightList::from_parts(
            vec![light],
            Default::default(),
            Default::default(),
            Default::default(),
            Vec3::ZERO,
        );
        let mut scratch = CellScratch::new();
        let mut asked = Vec::new();
        grid.update(
            &lights,
            &mut vertices,
            2,
            &mut scratch,
            &mut |cell, _, _| {
                asked.push(cell);
                true
            },
        );
        assert_eq!(asked, [0, 1]);
        // On the light: full strength, clamped. One unit away: 14746 of 16384.
        // The third vertex is exactly one outer radius away: not lit.
        assert_eq!(vertices[0].color, [110, 20, 255, 99]);
        assert_eq!(vertices[1].color, [91, 2, 232, 99]);
        assert_eq!(vertices[2].color, [4, 5, 6, 99]);
        assert_eq!((grid.cells[0].slots[0], grid.cells[0].dirty), (1, 1));
        assert_eq!((grid.cells[1].slots[0], grid.cells[1].dirty), (1, 1));
        assert_eq!(scratch.len(), 2);
    }

    #[test]
    fn a_cell_without_lights_gets_its_baked_colours_back() {
        let bytes = section_bytes();
        let section = LightSection::new(&bytes).unwrap();
        let mut vertices = [
            vertex(5, [10, 20, 30]),
            vertex(6, [1, 2, 3]),
            vertex(15, [4, 5, 6]),
        ];
        let mut grid = PointLightGrid::build(&section, &vertices);
        vertices[0].color = [200, 200, 200, 99];
        grid.cells[0].dirty = 1;
        let lights = LightList::new();
        let mut scratch = CellScratch::new();
        grid.update(&lights, &mut vertices, 2, &mut scratch, &mut |_, _, _| true);
        assert_eq!(vertices[0].color, [10, 20, 30, 99]);
        assert_eq!(grid.cells[0].dirty, 0);
        assert!(!scratch.has_run());
    }
}
