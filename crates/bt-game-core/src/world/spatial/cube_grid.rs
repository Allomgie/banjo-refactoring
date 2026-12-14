//! `world::spatial::cube_grid` (TU `gc/cubeDll.c`, overlay `gccubeDll`; plan `plans/4d/l7/cube_grid.md`): the cube
//! grid's set-up for a map and what runs over its cubes after the load.
//!
//! | Original | Rust |
//! |---|---|
//! | `gccubeDll_entrypoint_0` | [`spawn_actors_in_cubes`] (F1) |
//! | `gccubeDll_entrypoint_1` | [`build_cube_grid`] (F2) |
//! | `gccubeDll_entrypoint_2` | [`free_cube_grid_storage`] (F3) |
//! | `gccubeDll_entrypoint_3`, `func_80800868_gccubeDll` | [`read_cube_section`] (F4, F12) |
//! | `gccubeDll_entrypoint_4` | [`read_cube_extra_section`] (F5) |
//! | `gccubeDll_entrypoint_5` | [`finish_cubes`] (F6) |
//! | `gccubeDll_entrypoint_6` | [`collect_zones_in_cubes`] (F7) |
//! | `gccubeDll_entrypoint_7` | [`highest_prop_value`] (F8) |
//! | `func_808000B8_gccubeDll` | [`read_cube_props`] (F9) |
//! | `func_80800230_gccubeDll` | [`read_extra_props`] (F10) |
//! | `func_808003A0_gccubeDll` | [`read_cube`] (F11) |
//!
//! The functions are free functions generic over [`CubeGridWorld`] (a narrow trait with one method per original
//! callee, so that the oracle's stubs map one to one; the concrete world binds each method to the owner's function)
//! and over [`SetupStream`] (the map's set-up file, one method per reader function of `gsmaker`; the real
//! [`Reader`] implements it). The state is 4b-1's [`CubeGrid`](super::CubeGrid) ([`Spatial::grid`](super::Spatial::grid),
//! `D_80128410`); the module has none of its own.
//!
//! Decisions and equivalences:
//!
//! * **The heap becomes ownership** (D-20): the grid's cube array is a `Vec<Cube>` of `cube_count` default cubes (the
//!   original's `heap_alloc(total << 3)`, each cube made empty by [`CubeGridWorld::reset_cube`]) and the auxiliary
//!   byte array is [`CubeGrid::plain_nodes`](super::CubeGrid::plain_nodes); the buffers of the prop reads are local `Vec<u8>`s.
//! * **A cube is its id** (4b-1): the cell of coordinates `x, y, z` is the cube `x + y * stride1 + z * stride2`
//!   relative to the minimum; the outside cube is [`CubeRef::OUTSIDE`].
//! * **Wrapping arithmetic**: the sizes, strides and the count are 32-bit words and wrap as the original's.
//! * **The untested answers** of the reader's tag tests in [`read_cube_section`] and [`read_cube_extra_section`] are kept
//!   as calls whose result is dropped, in the original's order.
//! * `skip` of [`read_cube_props`], [`read_extra_props`] and [`read_cube`] is always false in the game; it is kept as
//!   the parameter of the original.
//! * `func_80800868_gccubeDll` only calls the trigger kinds' collection (its two arguments are not read), so it is
//!   merged into the two readers.

use super::{Cube, CubeRef, SpatialState};
use crate::actors::framework::props::NodeProp;
use crate::world::manager::MapId;
use bt_assets::level::stream::Reader;
use bt_core::math::vec3::{IntVec3, subtract_int};

/// The number of words of the spawn table of [`spawn_actors_in_cubes`] (the decomp declares 499 words and a pad; the
/// loop zeroes 500; 4a's gather panics when the table is full).
pub const SPAWN_TABLE_CAPACITY: usize = 500;

/// The map whose collision cells are large (the header value of the map in the original: 0xD7).
pub const LARGE_CELL_MAP: MapId = MapId(0xD7);

/// The collision's cell size on the map with the large cells (`func_800CD230`).
pub const LARGE_COLLISION_CELLS: f32 = 1000.0;

/// The collision's cell size on every other map (`func_800CD230`).
pub const COLLISION_CELLS: f32 = 200.0;

/// The map's set-up file as the cube readers see it (the reader functions of `gsmaker`; the tags are the file's).
pub trait SetupStream {
    /// `gsmaker_entrypoint_16`: whether the next tag is `tag` (consumes it if so).
    fn next_tag_is(&mut self, tag: u8) -> bool;
    /// `gsmaker_entrypoint_17`: the byte count that follows the tag, if the next tag is `tag`.
    fn expect_u8(&mut self, tag: u8) -> Option<u8>;
    /// `gsmaker_entrypoint_18`: the bytes that follow the tag, if the next tag is `tag`.
    fn expect_bytes(&mut self, tag: u8, out: &mut [u8]) -> bool;
    /// `gsmaker_entrypoint_21`: the word that follows the tag, if the next tag is `tag`.
    fn expect_u32(&mut self, tag: u8) -> Option<u32>;
    /// `gsmaker_entrypoint_22`: the words that follow the tag, if the next tag is `tag`.
    fn expect_u32s(&mut self, tag: u8, out: &mut [u32]) -> bool;
    /// `gsmaker_entrypoint_8`: the next bytes.
    fn read_bytes(&mut self, out: &mut [u8]);
    /// `gsmaker_entrypoint_12`: the next words.
    fn read_u32s(&mut self, out: &mut [u32]);
}

impl SetupStream for Reader {
    fn next_tag_is(&mut self, tag: u8) -> bool {
        Reader::next_tag_is(self, tag)
    }
    fn expect_u8(&mut self, tag: u8) -> Option<u8> {
        Reader::expect_u8(self, tag)
    }
    fn expect_bytes(&mut self, tag: u8, out: &mut [u8]) -> bool {
        Reader::expect_bytes(self, tag, out)
    }
    fn expect_u32(&mut self, tag: u8) -> Option<u32> {
        Reader::expect_u32(self, tag)
    }
    fn expect_u32s(&mut self, tag: u8, out: &mut [u32]) -> bool {
        Reader::expect_u32s(self, tag, out)
    }
    fn read_bytes(&mut self, out: &mut [u8]) {
        Reader::read_bytes(self, out);
    }
    fn read_u32s(&mut self, out: &mut [u32]) {
        Reader::read_u32s(self, out);
    }
}

/// What the cube grid's functions call in the rest of the game (a narrow trait, Q-4dL7-47, -48, -63: the prop store
/// of 4a, the collision, the triggers, the collectibles and the zone bounds are other units' functions, most of them
/// in overlays of their own). One method per original callee.
pub trait CubeGridWorld: SpatialState {
    /// `gspropsDll_entrypoint_0`: adds the spawn nodes of a cube to the table and the count (`total`).
    fn gather_spawn_props(&mut self, cube: CubeRef, table: &mut [u32], total: &mut i32);
    /// `gspropsDll_entrypoint_1`: spawns the gathered nodes (the first `total` words of the table).
    fn spawn_gathered(&mut self, table: &[u32], total: i32);
    /// `gcmapDll_entrypoint_5`: the cube size of the current map (the low halfword counts).
    fn map_cube_size(&mut self) -> i32;
    /// `func_800BEC4C`: the lowest and highest cube coordinates of the map for a cube size.
    fn grid_bounds(&mut self, low: &mut IntVec3, high: &mut IntVec3, cube_size: i32);
    /// `func_800E9E4C`: makes a cube's two prop runs empty. The cell is the cube's coordinates (the outside cube has
    /// none; the callee does not read it).
    fn reset_cube(&mut self, cube: CubeRef, cell: Option<IntVec3>);
    /// `func_800EA05C`: the current map.
    fn current_map(&mut self) -> MapId;
    /// `func_800CD230` and `func_800C6A08`: the collision's cell size and its three providers.
    fn register_collision_providers(&mut self, cell_size: f32);
    /// `func_800CE2DC`: initialises the trigger kinds.
    fn init_trigger_kinds(&mut self);
    /// `func_800E9708`: forgets who carries whom.
    fn forget_carried_players(&mut self);
    /// `func_800E9C44`: releases a cube's props and nodes.
    fn free_cube_props(&mut self, cube: CubeRef);
    /// `gspropsDll_entrypoint_3`: hands a loaded node prop (0x14 bytes) to the prop store.
    fn add_node_prop(&mut self, bytes: &[u8]);
    /// `gspropsDll_entrypoint_4`: hands a loaded prop (0xC bytes) to the prop store.
    fn add_actor_prop(&mut self, bytes: &[u8]);
    /// `func_800CE308`: collects the trigger kinds of the map's node props.
    fn collect_trigger_kinds(&mut self);
    /// `gccollectDll_entrypoint_8`: sets up the collectibles of a cube.
    fn set_up_cube_collectibles(&mut self, cube: CubeRef);
    /// `gspropsDll_entrypoint_2`: registers a cube's zone volumes (pass 0 or 1).
    fn register_cube_zones(&mut self, cube: CubeRef, pass: i32);
    /// `func_800CBA20`: merges overlapping zone groups.
    fn merge_zone_groups(&mut self);
    /// `func_800CB9FC`: sorts the volumes of every zone group.
    fn sort_zone_volumes(&mut self);
    /// `func_800CBA44`: closes the zone groups.
    fn finish_zone_bounds(&mut self);
    /// `func_800E9D68`, `func_800E9D90`: the node props of a cube's node run, in order (none for an empty run).
    fn cube_node_props(&mut self, cube: CubeRef) -> Vec<NodeProp>;
}

/// F1 \[fixed\]. Gathers the spawn nodes of every cube, in the cubes' order, into a table of
/// [`SPAWN_TABLE_CAPACITY`] words and spawns them (`gccubeDll_entrypoint_0`).
#[doc(alias = "gccubeDll_entrypoint_0")]
#[doc(alias = "_gccubeDll_entrypoint_0")]
pub fn spawn_actors_in_cubes<W: CubeGridWorld>(world: &mut W) {
    let mut table = [0u32; SPAWN_TABLE_CAPACITY];
    let mut total = 0;
    for cube in 0..world.spatial().grid.cube_count {
        world.gather_spawn_props(CubeRef(cube), &mut table, &mut total);
    }
    world.spawn_gathered(&table, total);
}

/// F2 \[fixed\]. Sizes the grid from the map's bounds and cube size, makes its cubes empty, and registers the
/// collision's cells and providers, the trigger kinds and the carry state (`gccubeDll_entrypoint_1`).
///
/// The cells are visited x outermost and z innermost; the cube of a cell is its offset from the minimum by the
/// strides.
///
/// # Panics
///
/// If the grid has a negative or absurd number of cubes (the original's allocation would fail).
#[doc(alias = "gccubeDll_entrypoint_1")]
#[doc(alias = "_gccubeDll_entrypoint_1")]
pub fn build_cube_grid<W: CubeGridWorld>(world: &mut W) {
    let cube_size = world.map_cube_size() as i16;
    let mut min = IntVec3::default();
    let mut max = IntVec3::default();
    world.grid_bounds(&mut min, &mut max, i32::from(cube_size));
    let dimensions = IntVec3 {
        x: max.x.wrapping_sub(min.x).wrapping_add(1),
        y: max.y.wrapping_sub(min.y).wrapping_add(1),
        z: max.z.wrapping_sub(min.z).wrapping_add(1),
    };
    let stride1 = dimensions.x;
    let stride2 = dimensions.y.wrapping_mul(stride1);
    let count = dimensions.z.wrapping_mul(stride2);
    {
        let grid = &mut world.spatial_mut().grid;
        grid.cube_size = cube_size;
        grid.inverse_cube_size = 1.0 / f32::from(cube_size);
        grid.min = min;
        grid.max = max;
        grid.dimensions = dimensions;
        grid.strides = [stride1, stride2];
        grid.cube_count = count;
        let cubes = usize::try_from(count).expect("a grid has a non-negative number of cubes");
        grid.cubes = Some(vec![Cube::default(); cubes]);
        grid.plain_nodes = vec![0; cubes];
    }
    for x in min.x..=max.x {
        for y in min.y..=max.y {
            for z in min.z..=max.z {
                let cell = IntVec3 { x, y, z };
                let mut relative = IntVec3::default();
                subtract_int(&mut relative, &cell, &min);
                let index = relative
                    .x
                    .wrapping_add(relative.y.wrapping_mul(stride1))
                    .wrapping_add(relative.z.wrapping_mul(stride2));
                world.reset_cube(CubeRef(index), Some(cell));
            }
        }
    }
    world.reset_cube(CubeRef::OUTSIDE, None);
    let cell_size = if world.current_map() == LARGE_CELL_MAP {
        LARGE_COLLISION_CELLS
    } else {
        COLLISION_CELLS
    };
    world.register_collision_providers(cell_size);
    world.init_trigger_kinds();
    world.forget_carried_players();
}

/// F3 \[fixed\]. Releases every cube's props and the outside cube's, then the cube array and the auxiliary array
/// (`gccubeDll_entrypoint_2`).
#[doc(alias = "gccubeDll_entrypoint_2")]
#[doc(alias = "_gccubeDll_entrypoint_2")]
pub fn free_cube_grid_storage<W: CubeGridWorld>(world: &mut W) {
    for cube in 0..world.spatial().grid.cube_count {
        world.free_cube_props(CubeRef(cube));
    }
    world.free_cube_props(CubeRef::OUTSIDE);
    let grid = &mut world.spatial_mut().grid;
    grid.cubes = None;
    grid.plain_nodes = Vec::new();
}

/// F4 \[fixed\]. Reads the cube section of the set-up file: the box of cells the file holds, each cell's records,
/// then the trigger kinds are collected (`gccubeDll_entrypoint_3` and `func_80800868_gccubeDll`).
#[doc(alias = "gccubeDll_entrypoint_3")]
#[doc(alias = "_gccubeDll_entrypoint_3")]
#[doc(alias = "func_80800868_gccubeDll")]
pub fn read_cube_section<W: CubeGridWorld, S: SetupStream>(world: &mut W, stream: &mut S) {
    let mut low = [0u32; 3];
    let mut high = [0u32; 3];
    let _ = stream.expect_u32s(1, &mut low);
    stream.read_u32s(&mut high);
    let (low, high) = (low.map(|word| word as i32), high.map(|word| word as i32));
    for _x in low[0]..=high[0] {
        for _y in low[1]..=high[1] {
            for _z in low[2]..=high[2] {
                read_cube(world, stream, false);
            }
        }
    }
    let _ = stream.next_tag_is(0);
    world.collect_trigger_kinds();
}

/// F5 \[fixed\]. Reads the extra props' section of the set-up file, then the trigger kinds are collected
/// (`gccubeDll_entrypoint_4`).
#[doc(alias = "gccubeDll_entrypoint_4")]
#[doc(alias = "_gccubeDll_entrypoint_4")]
pub fn read_cube_extra_section<W: CubeGridWorld, S: SetupStream>(world: &mut W, stream: &mut S) {
    read_extra_props(world, stream, false);
    let _ = stream.next_tag_is(1);
    world.collect_trigger_kinds();
}

/// F6 \[fixed\]. Sets up the collectibles of every cube, in order (`gccubeDll_entrypoint_5`).
#[doc(alias = "gccubeDll_entrypoint_5")]
#[doc(alias = "_gccubeDll_entrypoint_5")]
pub fn finish_cubes<W: CubeGridWorld>(world: &mut W) {
    for cube in 0..world.spatial().grid.cube_count {
        world.set_up_cube_collectibles(CubeRef(cube));
    }
}

/// F7 \[fixed\]. Registers every cube's zones in two passes with the merge of the groups between them, then sorts the
/// volumes and closes the groups (`gccubeDll_entrypoint_6`).
#[doc(alias = "gccubeDll_entrypoint_6")]
#[doc(alias = "_gccubeDll_entrypoint_6")]
pub fn collect_zones_in_cubes<W: CubeGridWorld>(world: &mut W) {
    for cube in 0..world.spatial().grid.cube_count {
        world.register_cube_zones(CubeRef(cube), 0);
    }
    world.merge_zone_groups();
    for cube in 0..world.spatial().grid.cube_count {
        world.register_cube_zones(CubeRef(cube), 1);
    }
    world.sort_zone_volumes();
    world.finish_zone_bounds();
}

/// F8 \[fixed\]. The highest placement number (the top 11 bits of the word +0x10) of any node prop of any cube; 0 for
/// none (`gccubeDll_entrypoint_7`).
#[doc(alias = "gccubeDll_entrypoint_7")]
#[doc(alias = "_gccubeDll_entrypoint_7")]
pub fn highest_prop_value<W: CubeGridWorld>(world: &mut W) -> u32 {
    let mut highest = 0;
    for cube in world.spatial().grid.all_cubes().collect::<Vec<_>>() {
        for node in world.cube_node_props(cube) {
            highest = highest.max(node.links.placement());
        }
    }
    highest
}

/// F9 \[fixed\]. Reads the node props (0x14 bytes each) and the actor props (0xC bytes each) of a cube from the
/// stream, as tags 0xA and 0xB (count and bytes) and 8 and 9; each is handed to the prop store unless `skip`
/// (`func_808000B8_gccubeDll`).
#[doc(alias = "func_808000B8_gccubeDll")]
pub fn read_cube_props<W: CubeGridWorld, S: SetupStream>(
    world: &mut W,
    stream: &mut S,
    skip: bool,
) {
    if let Some(count) = stream.expect_u8(0xA) {
        let mut bytes = vec![0; usize::from(count) * 0x14];
        let _ = stream.expect_bytes(0xB, &mut bytes);
        if !skip {
            for node in bytes.chunks_exact(0x14) {
                world.add_node_prop(node);
            }
        }
    }
    if let Some(count) = stream.expect_u8(8) {
        let mut bytes = vec![0; usize::from(count) * 0xC];
        let _ = stream.expect_bytes(9, &mut bytes);
        if !skip {
            for prop in bytes.chunks_exact(0xC) {
                world.add_actor_prop(prop);
            }
        }
    }
}

/// F10 \[fixed\]. Reads the extra props' section: the node props and the actor props with a word count each
/// (`func_80800230_gccubeDll`).
///
/// # Panics
///
/// If a count is above `i32::MAX` (the original's allocation would fail).
#[doc(alias = "func_80800230_gccubeDll")]
pub fn read_extra_props<W: CubeGridWorld, S: SetupStream>(
    world: &mut W,
    stream: &mut S,
    skip: bool,
) {
    if let Some(count) = stream.expect_u32(0xA) {
        let mut bytes = vec![0; extra_count(count) * 0x14];
        stream.read_bytes(&mut bytes);
        if !skip {
            for node in bytes.chunks_exact(0x14) {
                world.add_node_prop(node);
            }
        }
    }
    if let Some(count) = stream.expect_u32(8) {
        let mut bytes = vec![0; extra_count(count) * 0xC];
        stream.read_bytes(&mut bytes);
        if !skip {
            for prop in bytes.chunks_exact(0xC) {
                world.add_actor_prop(prop);
            }
        }
    }
}

/// The count of props of the extra section as a length (the original's is a signed word).
fn extra_count(count: u32) -> usize {
    usize::try_from(count as i32).expect("a prop count within i32")
}

/// F11 \[fixed\]. Reads one cell's records until the end tag: a record of three words is read and dropped, a second
/// kind's three words are tested and dropped, and the props record goes to [`read_cube_props`]
/// (`func_808003A0_gccubeDll`).
#[doc(alias = "func_808003A0_gccubeDll")]
pub fn read_cube<W: CubeGridWorld, S: SetupStream>(world: &mut W, stream: &mut S, skip: bool) {
    let mut scratch = [0u32; 3];
    if stream.next_tag_is(1) {
        return;
    }
    loop {
        if stream.expect_u32s(0, &mut scratch) {
            stream.read_u32s(&mut scratch);
        } else if !stream.expect_u32s(2, &mut scratch) && stream.next_tag_is(3) {
            read_cube_props(world, stream, skip);
        }
        if stream.next_tag_is(1) {
            break;
        }
    }
}

#[cfg(test)]
mod tests;
