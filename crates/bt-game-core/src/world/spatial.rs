//! The cube grid, triangle-mesh queries, the nearest-prop search, the zone
//! bounds and the world bounds.
//!
//! **Wave 4b's step K0-D declares this module's shared items; it ports no
//! original function.** What is declared here: the ids and records of the
//! interface plan's section 4 (T8 [`CubeRef`], T9 [`Cube`], T10 [`CubeGrid`],
//! T11 [`SurfaceFlags`], T12 [`CollisionTriangle`], T13 [`TriangleHit`], T14
//! [`ZoneList`], T15 [`ZoneVolume`], T16 [`ZoneGroup`], T17 [`ZoneCursor`] and
//! [`PlacedModel`]), the state [`Spatial`] (S3) with the state trait
//! [`SpatialState`] (F1), and the three service traits that split stage F's
//! `SpatialWorld` (Q-4b-4): [`GridWorld`], [`GeometryWorld`] and [`ZoneWorld`];
//! [`SpatialWorld`] is the three together. The submodules are the files the four
//! plans of this module name in their section 6 (`g1/spatial_grid.md`: [`grid`],
//! [`nearest_prop`]; `g1/spatial_collision_list.md`: [`collision_list`],
//! [`segment_query`], [`sphere_query`], [`floor_query`]; `g1/spatial_map.md`:
//! [`map_query`], [`world_bounds`]; `g1/spatial_zones.md`: [`zones`]); each
//! declares the records its plan puts there and is filled by that plan's
//! functions.
//!
//! Original globals: `D_80128410` is [`Spatial::grid`], `D_8012AE80` and
//! `D_8012AF60` are [`Spatial::zones`], `D_80127938` and `D_8012795C` are
//! [`Spatial::last_hit`], `D_80132EA0` is [`Spatial::search`].

use crate::actors::framework::messages::Message;
use crate::actors::framework::props::{CubePropRef, NodePropRef, PropRange};
use crate::actors::framework::world::{AssetRef, ModelSectionRef, PropChange, VertexBufferRef};
use crate::actors::player::PlayerSlot;
use bt_assets::level::stream::Reader;
use bt_core::collections::RunHandle;
use bt_core::math::vec3::{IntVec3, Vec3};
use bt_render::gfx::display_list::DisplayList;
use collision_list::LastHit;
use floor_query::FloorTriangle;
use grid::GridLayout;
use nearest_prop::{FoundProp, NearestPropSearch, PropFilter, SearchKind};
use world_bounds::{WorldBoundsCheck, WorldBoundsMargins};
use zones::ZoneBounds;

pub mod collision_list;
pub mod cube_grid;
pub mod floor_query;
pub mod grid;
pub mod map_query;
pub mod map_sections;
pub mod nearest_prop;
pub mod prop_search;
pub mod segment_query;
pub mod sphere_query;
pub mod water;
pub mod world_bounds;
pub mod zone_bounds;
pub mod zones;

/// A cube of the grid by its id (T8; O4: one "outside"): the index in the
/// grid's array, or [`CubeRef::OUTSIDE`] (id -1). The original passes a
/// pointer to the cube; the marker's halfword +0x1C holds the id.
///
/// The field is the id as the original's `int`. Only [`CubeRef::from_id`]
/// maps every negative id to the outside cube, as `func_800BDB9C` does; the
/// adapters of the oracle build a `CubeRef` straight from a pointer token.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CubeRef(pub i32);

impl CubeRef {
    /// The cube that holds what lies outside the grid (id -1).
    #[doc(alias = "func_800BDC44")]
    pub const OUTSIDE: CubeRef = CubeRef(-1);

    /// The cube of an id: every negative id is the outside cube
    /// (`func_800BDB9C`).
    #[doc(alias = "func_800BDB9C")]
    pub fn from_id(id: i32) -> CubeRef {
        if id < 0 {
            CubeRef::OUTSIDE
        } else {
            CubeRef(id)
        }
    }

    /// The id of the cube: -1 for the outside cube, else the index
    /// (`func_800BD948`).
    #[doc(alias = "func_800BD948")]
    pub fn id(self) -> i32 {
        if self == CubeRef::OUTSIDE { -1 } else { self.0 }
    }
}

/// T2 \[fixed, 4b T9\]. A cube (8 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cube {
    /// +0x00.
    pub nodes: RunHandle,
    /// +0x04.
    pub props: RunHandle,
}

/// T3 \[fixed, 4b T10\]. The cube grid (`D_80128410`, 0x48 bytes, and its two arrays).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CubeGrid {
    /// +0x00: x fastest, then y, then z.
    pub cubes: Option<Vec<Cube>>,
    /// +0x04, +0x10: the lowest and highest cube coordinates.
    pub min: IntVec3,
    pub max: IntVec3,
    /// +0x1C: the strides of y and of z, in cubes.
    pub strides: [i32; 2],
    /// +0x24.
    pub cube_count: i32,
    /// +0x28.
    pub dimensions: IntVec3,
    /// +0x34.
    pub outside: Cube,
    /// +0x3C.
    pub cube_size: i16,
    /// +0x3E.
    pub outside_plain_nodes: u8,
    /// +0x40.
    pub inverse_cube_size: f32,
    /// +0x44 (`D_80128454`).
    pub plain_nodes: Vec<u8>,
}

/// T1 \[fixed, 4b T11; the constants: R-bit\]. The flags of a triangle, and the mask of flags a query skips.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SurfaceFlags(pub u32);

impl SurfaceFlags {
    /// Bit 16: the triangle is hit from both sides (the queries turn its normal towards the asker). \[fixed: group 1 decides\]
    pub const TWO_SIDED: Self = Self(0x1_0000);
    /// Bits 17 and 5: water (either bit counts). \[fixed: group 1 decides\]
    pub const WATER: Self = Self(0x2_0020);
    /// Bits 12..8, the five material bits together: a mask that skips them all asks the translucent layer only.
    /// \[provisional: 4b group 2 names the bits; group 1 needs the mask\]
    pub const ALL_MATERIALS: Self = Self(0x1F00);
    /// Bit 15 \[P, P2-29: Q-4dL6-13\]: a bouncy floor (L6 `bounce.md` F4).
    pub const BOUNCY: Self = Self(0x8000);
    /// Bit 17 \[P, P2-29: Q-4b3-4\]: WATER's upper bit, which the camera's
    /// water test reads alone (`func_801151C4`).
    pub const WATER_SURFACE: Self = Self(0x2_0000);
    /// Bit 18 \[P, P2-29: Q-4b3-4\]: a triangle the camera does not keep
    /// (`func_80114CF4`; in the masks of `func_80114184`, `func_8011309C`).
    pub const CAMERA_IGNORED: Self = Self(0x4_0000);
    /// Bit 23 \[P, P2-29: Q-4b3-4\]: skipped by the camera's probes
    /// (`func_80114184`, `func_8011309C`).
    pub const CAMERA_SKIPPED: Self = Self(0x80_0000);
    /// Bit 27 \[P, P2-29: Q-4dL6-13\]: a hot floor (L6 `furnace_fire.md` H2).
    /// On a water triangle bits 30..27 are the current's id instead
    /// (`CollisionTriangle::current_id`).
    pub const HOT: Self = Self(0x0800_0000);
    // The other bits have no reader in the plans of waves 4 and 5 (no name).
}

/// T2 \[fixed, 4b T12\]. A triangle of a collision list (0xC bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CollisionTriangle {
    /// +0x00.
    pub vertices: [u16; 3],
    /// +0x06: no reader in group 1's functions (4b: the first reader names it).
    pub unknown_06: i16,
    /// +0x08.
    pub flags: SurfaceFlags,
}

impl CollisionTriangle {
    /// The water current's id: bits 30..27 of the flags (0 for none).
    pub const fn current_id(&self) -> u32 {
        (self.flags.0 & 0x7800_0000) >> 27
    }
}

/// T3 \[fixed, 4b T13; O14\]. What a query hit: the triangle and its place in its list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TriangleHit {
    pub index: u32,
    pub triangle: CollisionTriangle,
}

/// T1 \[fixed, 4b T14\]. The three lists of `D_8012AE80`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ZoneList {
    Territories = 0,
    Regions = 1,
    SoundAreas = 2,
}

/// T2 \[fixed, 4b T15; the views: R-bit\]. A cylinder (0x18 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ZoneVolume {
    /// +0x00.
    pub centre: Vec3,
    /// +0x0C: the radius in whole units.
    pub whole_radius: i16,
    /// +0x0E.
    pub half_height: i16,
    /// +0x10: compared with squared horizontal distances (Q-4b1-11: the name).
    pub radius: f32,
    /// +0x14 \[O3\]: bits 31..21 the prop's value, bit 20 the blocker (L7's,
    /// P4-04: Q-4dL7-59), bits 19..17 the kind, bit 16 the walls
    /// (territories) or the reverb (sound areas).
    pub flags: u32,
}

/// T3 \[fixed, 4b T16; the views: R-bit\]. A group (0x1C bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ZoneGroup {
    /// +0x00 \[O3\].
    pub packed: u32,
    /// +0x04.
    pub centre: Vec3,
    /// +0x10: compared with squared horizontal distances (Q-4b1-11).
    pub radius: f32,
    /// +0x14: the set of a region; the reverb kind of a sound area.
    pub set: i32,
    /// +0x18: the volumes, then the blockers, in the volume pool.
    pub volumes: RunHandle,
}

/// T4 \[fixed, 4b T17\]. The group and volume a caller was last found in, -1 for none.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ZoneCursor {
    pub group: i32,
    pub volume: i32,
}

/// A model with collision geometry where it stands: what the model queries
/// of `world::spatial` test against (T6b, 4b §4.3; owner: group 1). The
/// handles are 4a group 1's provisional ones.
#[derive(Clone, Copy, Debug)]
pub struct PlacedModel<'a> {
    /// The model's collision list (`func_800B2720` of the model).
    pub collision: ModelSectionRef,
    /// The vertices the triangles index: the model's own list
    /// (`func_800B2840`) or an actor's buffer (`func_80103CDC`).
    pub vertices: VertexBufferRef,
    /// Where the model stands.
    pub position: &'a Vec3,
    /// The rotation it is turned by.
    pub rotation: &'a Vec3,
    /// Its scale.
    pub scale: f32,
}

/// S3. The state of `world::spatial`: the cube grid, the zone bounds and the
/// triangle the last query hit. Generic over the world because the nearest-prop
/// search holds a filter of the game (4b §3.4).
pub struct Spatial<W> {
    /// `D_80128410`, `D_80128454`.
    pub grid: CubeGrid,
    /// `D_80128458`: the cubes the last node-neighbourhood query found
    /// (at most 27). State, not scratch: the trigger walk reads it while a
    /// handler may ask again \[O8; Q-4b1-8\].
    pub nearby_node_cubes: Vec<CubeRef>,
    /// `D_8012B360`: per grid layer (y), the number of node props; `None` outside a map.
    pub layer_node_counts: Option<Vec<i16>>,
    /// `D_8012B364`: the number of layers the counts were made for (kept apart from the vector: the free clears both, the test reads this).
    pub layer_count: i32,
    /// `D_80132EA0`.
    pub search: NearestPropSearch<W>,
    /// `D_8012AE80`, `D_8012AF60`.
    pub zones: ZoneBounds,
    /// `D_80127938`, `D_8012795C`.
    pub last_hit: LastHit,
    /// `D_80117EC0` (ROM content, loaded at start-up by `bt_game`): how far a
    /// map's world-bounds check reaches beyond the map's box
    /// (`g1/spatial_map.md` T3).
    pub bounds_margins: WorldBoundsMargins,
}

impl<W> Default for Spatial<W> {
    fn default() -> Self {
        Spatial {
            grid: CubeGrid::default(),
            nearby_node_cubes: Vec::new(),
            layer_node_counts: None,
            layer_count: 0,
            search: NearestPropSearch::default(),
            zones: ZoneBounds::default(),
            last_hit: LastHit::default(),
            bounds_margins: WorldBoundsMargins::default(),
        }
    }
}

/// F1. The state trait: `Sized` since the state holds a hook of the world.
#[allow(clippy::too_many_arguments)]
pub trait SpatialState: Sized {
    /// The state of `world::spatial`, to read.
    fn spatial(&self) -> &Spatial<Self>;
    /// The state of `world::spatial`, to change.
    fn spatial_mut(&mut self) -> &mut Spatial<Self>;
}

/// Up-calls into `world::spatial`'s cube grid and the prop search
/// (`cube_grid`, `prop_search`; 4b's F22 first and second bullet with the
/// methods the plans add by R-up and R-leaf). One of the three traits that
/// split stage F's `SpatialWorld` (Q-4b-4); [`SpatialWorld`] is the three
/// together.
///
/// The cube's halfwords (`node_range`, `prop_range` and their `_mut` twins)
/// and `grid_layout`, `nearby_node_cube` are **state, not calls**. For the
/// methods named in both stage F and 4d's `prop_search` plan the committed
/// signatures hold (INTERFACE 5.2.3 row 14).
#[allow(clippy::too_many_arguments)]
pub trait GridWorld: Sized {
    /// The id of a cube. The original's `func_800BD948`.
    fn cube_id(&mut self, cube: CubeRef) -> i32;
    /// The cube of an id. The original's `func_800BDB9C`.
    fn cube_by_id(&mut self, id: i32) -> CubeRef;
    /// The cube a position lies in. The original's `func_800BDBC4`.
    fn cube_at(&mut self, position: &IntVec3) -> CubeRef;
    /// The id of the cube a position lies in. The original's
    /// `func_800BD97C`.
    fn cube_id_at(&mut self, position: &IntVec3) -> i32;
    /// The cube that holds the markers kept out of the grid. The
    /// original's `func_800BDC44`.
    fn outside_cube(&mut self) -> CubeRef;
    /// The cubes with props among the 27 around a position (`func_800BE3F8`).
    fn cubes_around(&mut self, position: &Vec3) -> Vec<CubeRef>;
    /// As [`cubes_around`](Self::cubes_around), then the outside cube if it
    /// has props (`func_800BE444`).
    fn cubes_around_and_outside(&mut self, position: &Vec3) -> Vec<CubeRef>;
    /// The range of a cube's node props (the cube's first two halfwords).
    fn node_range(&self, cube: CubeRef) -> PropRange;
    /// The range of a cube's node props, to change.
    fn node_range_mut(&mut self, cube: CubeRef) -> &mut PropRange;
    /// The range of a cube's props (the cube's last two halfwords).
    fn prop_range(&self, cube: CubeRef) -> PropRange;
    /// The range of a cube's props, to change.
    fn prop_range_mut(&mut self, cube: CubeRef) -> &mut PropRange;
    /// Tells the world that a pool function of the props is about to change a
    /// cube's range of props (D-4a-12). A required method like every other; it
    /// is a test seam of the oracle adapters, whose removal is planned for the
    /// polishing phase. The game's world does nothing for it.
    fn prop_range_change(&mut self, cube: CubeRef, change: PropChange);
    /// The count of a cube's plain node props (`func_800BE5C4`; the grid's
    /// own byte for the outside cube).
    fn plain_node_count_mut(&mut self, cube: CubeRef) -> &mut u8;
    /// The node prop with a placement number (`_gccubesearch_entrypoint_17`
    /// without a cube output).
    fn node_by_placement(&mut self, placement: u32) -> Option<NodePropRef>;
    /// The node prop with a placement number and its cube
    /// (`_gccubesearch_entrypoint_17` with the output).
    fn node_and_cube_by_placement(&mut self, placement: u32) -> Option<(NodePropRef, CubeRef)>;
    /// The node props with an id over all cubes, at most `limit`
    /// (`_gccubesearch_entrypoint_9`; 4b interface plan row 14, §15: the
    /// search hands out places in the node array, the caller reads the node
    /// through `CubeProps::node`). Step R-D, `g2/spawn_respawn.md` §5.4,
    /// `g3/search_links.md`.
    fn props_with_id(&mut self, id: i32, limit: usize) -> Vec<NodePropRef>;
    /// As [`props_with_id`](Self::props_with_id), for a list of ids
    /// (`_gccubesearch_entrypoint_7`). Step R-D, `g3/search_links.md`.
    fn props_with_ids(&mut self, ids: &[i32], limit: usize) -> Vec<NodePropRef>;
    /// The first node prop with an id, near a point first if one is given
    /// (`_gccubesearch_entrypoint_14`). Step R-D, `g3/search_links.md`.
    fn first_prop_with_id(&mut self, id: i32, near: Option<&IntVec3>) -> Option<NodePropRef>;
    /// The nearest prop of a kind within a radius of a position, with its
    /// cube (`_gccubesearch_entrypoint_16`; §15: entry 16 is the
    /// nearest-prop query, which `g2/props.md` called `props_near`; 4b's
    /// group plan gives it a richer search type that 4b's porter adapts).
    /// Step R-D, `g2/props.md`, `g2/spawn_respawn.md` §5.4.
    fn nearest_prop(
        &mut self,
        position: &IntVec3,
        kind: i32,
        radius: i32,
    ) -> Option<(CubeRef, CubePropRef)>;
    /// Registers the zones of the cubes (`func_800BDD00`). Step R-D,
    /// `g2/spawn_respawn.md` §5.4.
    fn register_cube_zones(&mut self);
    /// Spawns the actors the map's nodes place (`func_800BDCB8`). Step R-D,
    /// `g2/spawn_respawn.md` §5.4.
    fn spawn_placed_actors(&mut self);
    /// Finishes the cubes' set-up (`func_800BDCDC`). Step R-D,
    /// `g2/spawn_respawn.md` §5.4.
    fn finish_cube_setup(&mut self);
    // NEW [P4-04: Q-4dL7-8, Q-4dL7-56; R-up, names (P) until P4-16's list]:
    // L7 `prop_search`'s functions that 4c, 4d and wave 5 call.
    /// `_gccubesearch_entrypoint_15` (L7 F5).
    fn prop_with_id_and_value_nearby(
        &mut self,
        id: i32,
        value: u32,
        position: &Vec3,
    ) -> Option<NodePropRef>;
    /// `_gccubesearch_entrypoint_10` (L7 F17).
    fn count_props_with_id_below(&mut self, id: i32, limit: u32) -> i32;
    /// `_gccubesearch_entrypoint_12`, `_13` (L7 F20, F21).
    fn nearest_prop_position_by_id(&mut self, id: i32, reference: &Vec3) -> Option<Vec3>;
    fn nearest_prop_position_by_id_flat(&mut self, id: i32, reference: &Vec3) -> Option<Vec3>;
    fn prop_with_value(&mut self, value: u32) -> Option<(NodePropRef, CubeRef)>;
    /// NEW \[P2-36: Q-4dT1-7, Q-4dT3-6; R-up\]: `func_801013A8` (deferred by
    /// stage F to `world::spatial`): sends a message to the props near a
    /// point; T3's name and signature, used by T1, S5 and the clockwork.
    fn send_message_around(&mut self, position: &Vec3, message: Message, argument: i32) -> i32;
    /// `func_800BDC5C`.
    fn cube_size(&mut self) -> i32;
    /// `func_800BDAD4`.
    fn cube_at_coordinates(&mut self, coordinates: &IntVec3) -> CubeRef;
    /// `func_800BD708` (Q-4b1-5).
    fn cube_range(&mut self, from: &Vec3, to: &Vec3, margin: f32) -> (IntVec3, IntVec3);
    /// `_gccubesearch_entrypoint_3`.
    fn prop_position_by_id_float(&mut self, id: i32) -> Option<Vec3>;
    // the root's functions that other modules call (R-up)
    /// `func_800BD570`, `func_800BD5DC`.
    fn init_cube_grid(&mut self);
    fn free_cube_grid(&mut self);
    /// `func_800BD594`.
    fn fill_draw_lists(&mut self, list: &mut DisplayList);
    /// `func_800BDC68`, `func_800BDC90`.
    fn read_cubes(&mut self, setup: &mut Reader);
    fn read_cube_extras(&mut self, setup: &mut Reader);
    /// `func_800BD64C`.
    fn clamped_cube_coordinates(&mut self, coordinates: &mut IntVec3, position: &Vec3);
    /// `func_800BDD24`: fills the state's list; the number of cubes found.
    fn find_cubes_with_nodes_around(&mut self, position: &IntVec3) -> usize;
    /// `func_800BE52C`, `func_800BE554`, `func_800BE58C`: state, not calls.
    fn grid_layout(&self) -> GridLayout;
    /// `D_80128458`: state, not a call.
    fn nearby_node_cube(&self, index: usize) -> Option<CubeRef>;
    /// `func_800D2CD0`, `func_800D2E4C`, `func_800D2E90`.
    fn count_layer_nodes(&mut self);
    fn free_layer_counts(&mut self);
    fn layer_has_nodes(&mut self, layer: i32) -> bool;
    /// `func_800EB860`, `func_800EB874`.
    fn set_prop_filter(&mut self, filter: Option<PropFilter<Self>>, argument: i32);
    fn clear_prop_filter(&mut self);
    /// `func_800EB880`, `func_800EB8C0`, `func_800EBB30`.
    fn begin_nearest_prop_search(&mut self, origin: &IntVec3, kind: SearchKind, radius: u32);
    fn consider_cube_for_search(&mut self, cube: CubeRef);
    fn nearest_prop_found(&mut self) -> Option<FoundProp>;
    // the leaf `cube_grid`'s functions the root calls (R-leaf; named here by R-up; Q-4b1-9)
    /// `_gccubeDll_entrypoint_1`, `_2`.
    fn build_cube_grid(&mut self);
    fn free_cube_grid_storage(&mut self);
    /// `_gccubeDll_entrypoint_3`, `_4`.
    fn read_cube_section(&mut self, setup: &mut Reader);
    fn read_cube_extra_section(&mut self, setup: &mut Reader);
    /// `_gccubeDll_entrypoint_0`, `_5`, `_6`.
    fn spawn_actors_in_cubes(&mut self);
    fn finish_cubes(&mut self);
    fn collect_zones_in_cubes(&mut self);

    // -- Wave 4d's step 4d-0 (INTERFACE 5.2.1): the methods 4d adds, each required; the owner's plan names the rest (R-up).
    /// `_gccubesearch_entrypoint_1`. The first node prop with an id, in the cubes around a position first, then anywhere.
    fn first_prop_with_id_near(
        &mut self,
        id: i32,
        position: &bt_core::math::vec3::Vec3,
    ) -> Option<crate::actors::framework::props::node::NodePropRef>;
    /// `_gccubesearch_entrypoint_0`. As `first_prop_with_id_near` with an actor's position, or anywhere for no actor \[D\].
    fn first_prop_with_id_near_actor(
        &mut self,
        id: i32,
        actor: Option<crate::actors::framework::array::ActorIndex>,
    ) -> Option<crate::actors::framework::props::node::NodePropRef>;
    /// `_gccubesearch_entrypoint_2`. The position of the first node prop with an id.
    fn prop_position_by_id(&mut self, id: i32) -> Option<bt_core::math::vec3::IntVec3>;
    /// `_gccubesearch_entrypoint_5`. The node prop with one of the ids (a list ending at -1) that is nearest to a position, over all cubes (at most 40 are compared) (P2-112).
    fn nearest_prop_with_ids(
        &mut self,
        ids: &[i32],
        position: &bt_core::math::vec3::Vec3,
    ) -> Option<crate::actors::framework::props::node::NodePropRef>;
    /// `_gccubesearch_entrypoint_6`. The same over the cubes around the position only (P2-112).
    fn nearest_prop_with_ids_nearby(
        &mut self,
        ids: &[i32],
        position: &bt_core::math::vec3::Vec3,
    ) -> Option<crate::actors::framework::props::node::NodePropRef>;
    /// `_gccubesearch_entrypoint_18`. Every node prop of the map with its value, in the cubes' order (the original is a find-next over a cursor the caller keeps).
    fn all_node_props(&mut self) -> Vec<(crate::actors::framework::props::node::NodePropRef, i32)>;
    /// `_gccubeDll_entrypoint_7`. The highest value (the top 11 bits of the word +0x10) of any prop of the map.
    fn highest_prop_value(&mut self) -> u32;
}

/// Up-calls into `world::spatial`'s geometry: the map's and a model's
/// collision queries and the map sections (`map_query`, `world_bounds`,
/// `collision_list`, `map_sections`; 4b's F22 third bullet with the methods
/// the plans add by R-up and R-leaf). One of the three traits that split
/// stage F's `SpatialWorld` (Q-4b-4).
#[allow(clippy::too_many_arguments)]
pub trait GeometryWorld {
    /// The segment against the map's sections and layers; on a hit `to` is
    /// the hit point and `normal` the unit normal (`func_800BEF00`; 4b's
    /// name and types, `skip` is the mask of triangle flags the query
    /// ignores: the actors pass their collision filter).
    fn map_segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    /// The three vertices of the triangle the last query hit
    /// (`func_800AAD28`).
    fn last_hit_vertices(&mut self) -> [Vec3; 3];
    /// The three vertex colours of that triangle, each float converted to a
    /// byte (`func_800AAAE0`).
    fn last_hit_colours(&mut self) -> [[u8; 4]; 3];
    /// Whether a map section holds this frame's point; -1 always does
    /// (`_gcmapsects_entrypoint_5`; 4b's `section_holds_point`, P2-34, which
    /// replaced `section_loaded`). Step R-D, `g3/search_links.md` (`kit::
    /// section`).
    fn section_holds_point(&mut self, section: i32) -> bool;
    /// The map section whose box holds a point; -1 for none
    /// (`_gcmapsects_entrypoint_4`). Step R-D, `g3/search_links.md`.
    fn section_at(&mut self, position: &Vec3) -> i32;
    /// The cast against one section's models (`func_800BF704` and
    /// `_gcmapsects_entrypoint_25`; 4b's `section_segment_hit`, row 15: the
    /// first call only fetches the object the second works on). On a hit
    /// `to` is the hit point and `normal` the normal. Step R-D,
    /// `g3/search_links.md`.
    fn section_segment_hit(
        &mut self,
        section: i32,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    /// `func_800BF0E0`.
    fn map_sweep_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        radius: f32,
        normal: &mut Vec3,
        steps: i32,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    /// `func_800BF340`.
    fn map_ray_hit(
        &mut self,
        from: &Vec3,
        towards: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
        length: f32,
    ) -> Option<TriangleHit>;
    /// `func_800BED50`.
    fn ground_height_below(&mut self, position: &Vec3) -> f32;
    /// `func_800AB868`, `func_800AC848`, `func_800AD1AC`.
    fn model_segment_hit(
        &mut self,
        model: &PlacedModel<'_>,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    fn model_sweep_hit(
        &mut self,
        model: &PlacedModel<'_>,
        from: &Vec3,
        to: &mut Vec3,
        radius: f32,
        normal: &mut Vec3,
        steps: i32,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    fn model_sphere_hit(
        &mut self,
        model: &PlacedModel<'_>,
        centre: &mut Vec3,
        radius: f32,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    // 4d F13
    /// `_gcmapsects_entrypoint_6`.
    /// The highest water level of the holding sections; `None` for none
    /// (P2-113: Q-4dL7-32; was `section_value_at_point -> (i32, f32)`).
    fn section_water_level_at(&mut self, point: &Vec3) -> Option<f32>;
    // the root's functions that other modules call (R-up)
    /// `func_800BF228` (the map provider's sphere query).
    fn map_sphere_hit(
        &mut self,
        centre: &mut Vec3,
        radius: f32,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    /// `func_800BEB4C`, `func_800BEB58`.
    fn map_hit_model(&mut self) -> Option<AssetRef>;
    fn set_map_hit_model(&mut self, model: Option<AssetRef>);
    /// `func_800BED70`, `func_800BEE40`.
    fn gather_map_floor_triangles(
        &mut self,
        from: &Vec3,
        to: &Vec3,
        found: &mut Vec<FloorTriangle>,
        limit: i32,
        min_normal_y: f32,
    ) -> i32;
    fn map_path_is_clear(
        &mut self,
        from: &Vec3,
        to: &Vec3,
        direction: &Vec3,
        normal_y_limit: f32,
    ) -> bool;
    /// `func_800BF444`.
    fn register_map_collision(&mut self);
    /// `func_800BFA1C`.
    fn in_map_bounds(&mut self, position: &Vec3) -> bool;
    /// `func_80098898`, `func_800989E4` (R-component: the player's block beside the world).
    fn init_world_bounds(&mut self, check: &mut WorldBoundsCheck);
    fn check_world_bounds(&mut self, player: PlayerSlot, check: &mut WorldBoundsCheck);
    // the leaf `map_sections`' functions the root calls (R-leaf; named here by R-up)
    /// `_gcmapsects_entrypoint_22`, `_23`, `_26`.
    fn sections_segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    fn sections_sweep_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        radius: f32,
        normal: &mut Vec3,
        steps: i32,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    fn sections_sphere_hit(
        &mut self,
        centre: &mut Vec3,
        radius: f32,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    /// `_gcmapsects_entrypoint_20`, `_21`.
    /// NEW \[P4-04: Q-4dL7-8; R-leaf\]: L7 `cube_grid::mark_water_map` (`gc/water.c`).
    fn mark_water_map(&mut self);
    fn gather_section_floor_triangles(
        &mut self,
        from: &Vec3,
        to: &Vec3,
        found: &mut Vec<FloorTriangle>,
        limit: i32,
        min_normal_y: f32,
    ) -> i32;
    fn sections_path_is_clear(
        &mut self,
        from: &Vec3,
        to: &Vec3,
        direction: &Vec3,
        normal_y_limit: f32,
    ) -> bool;
}

/// Up-calls into `world::spatial`'s zone bounds (`zone_bounds`; 4b's F22
/// fourth bullet with the methods the plans add by R-up and R-leaf). One of
/// the three traits that split stage F's `SpatialWorld` (Q-4b-4): the
/// territories, the regions and the sound areas.
#[allow(clippy::too_many_arguments)]
pub trait ZoneWorld {
    /// Makes the zone bounds (`func_800CB9B4`). Step R-D,
    /// `g2/spawn_respawn.md` §5.4.
    fn init_zone_bounds(&mut self);
    /// Frees the zone bounds (`func_800CB9D8`). Step R-D,
    /// `g2/spawn_respawn.md` §5.4.
    fn free_zone_bounds(&mut self);
    /// The volume of a territory group that holds a point, trying one volume
    /// first; -1 for none (`func_800CC338`; 4b's name).
    fn territory_volume_at(&mut self, position: &Vec3, group: i32, first_try: i32) -> i32;
    /// The first territory group with a volume that holds a point; -1 for
    /// none (`func_800CBC3C`).
    fn territory_group_at(&mut self, position: &Vec3) -> i32;
    /// The number of territory groups (`func_800CC5E8`). Step R-D,
    /// `g3/navigation.md`.
    fn territory_group_count(&mut self) -> i32;
    /// The number of volumes of a territory group (`func_800CC5F4`). Step
    /// R-D, `g3/navigation.md`.
    fn territory_volume_count(&mut self, group: i32) -> u32;
    /// The number of blockers of a territory group (`func_800CC61C`). Step
    /// R-D, `g3/navigation.md`.
    fn territory_blocker_count(&mut self, group: i32) -> u8;
    /// A volume of a territory group (`func_800CC63C`; the planners'
    /// `TerritoryVolume` is 4b's [`ZoneVolume`], row 13). Step R-D,
    /// `g3/navigation.md`.
    fn territory_volume(&mut self, group: i32, volume: i32) -> ZoneVolume;
    /// A blocker of a territory group (`func_800CC684`). Step R-D,
    /// `g3/navigation.md`.
    fn territory_blocker(&mut self, group: i32, blocker: i32) -> ZoneVolume;
    /// Whether a volume asks for the wall probe (`func_800CC6CC`). Step R-D,
    /// `g3/navigation.md`.
    fn territory_volume_has_walls(&mut self, group: i32, volume: i32) -> bool;
    /// `func_800CCDF4`.
    fn in_region(
        &mut self,
        position: &Vec3,
        cursor: &mut ZoneCursor,
        height: i32,
        kinds: i32,
    ) -> bool;
    /// `func_800CBBC0`.
    fn region_set(&mut self, group: i32) -> i32;
    /// `func_800CBB70`.
    fn set_region_set_enabled(&mut self, set: i32, enabled: i32);
    // the root's functions that other modules call (R-up)
    /// `func_800CB988`, `func_800CB9AC`.
    fn reset_zone_bounds(&mut self);
    fn end_zone_bounds(&mut self);
    /// `func_800CB9FC`, `func_800CBA20`, `func_800CBA44`.
    fn sort_zone_volumes(&mut self);
    fn merge_zone_groups(&mut self);
    fn finish_zone_bounds(&mut self);
    /// `func_800CBB80`.
    fn set_region_group_enabled(&mut self, group: i32, enabled: bool);
    /// `func_800CBBE0`, `func_800CBC00`, `func_800CCEF4` (`bt_audio`'s zone lookups).
    fn sound_area_set(&mut self, group: i32) -> i32;
    fn sound_area_has_reverb(&mut self, group: i32) -> bool;
    fn in_sound_area(&mut self, position: &Vec3, cursor: &mut ZoneCursor) -> bool;
    /// `func_800CBD84`.
    fn open_territory_group_at(&mut self, position: &Vec3) -> i32;
    /// `func_800CD1E0`.
    fn random_point_in_territory_above(&mut self, group: i32, min_y: f32) -> Vec3;
    // the leaf `zone_bounds`' functions the root calls (R-leaf; named here by R-up)
    /// `_gcboundDll_entrypoint_0`, `_1`, `_2`.
    fn clear_zone_lists(&mut self);
    fn allocate_zone_bounds(&mut self);
    fn release_zone_bounds(&mut self);
    /// `_gcboundDll_entrypoint_6`, `_7`, `_8`.
    fn sort_volumes_in_groups(&mut self);
    fn merge_overlapping_groups(&mut self);
    fn close_zone_groups(&mut self);
}

/// All of `world::spatial`'s up-calls: [`GridWorld`], [`GeometryWorld`] and
/// [`ZoneWorld`] together. Stage F's units bound their worlds by this name
/// (the trait they declared before Q-4b-4 split it); a unit that needs a
/// part names the part.
#[allow(clippy::too_many_arguments)]
pub trait SpatialWorld: GridWorld + GeometryWorld + ZoneWorld {}

impl<W: GridWorld + GeometryWorld + ZoneWorld> SpatialWorld for W {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cube_is_its_id_and_every_negative_id_is_the_outside_cube() {
        assert_eq!(CubeRef::OUTSIDE, CubeRef(-1));
        assert_eq!(CubeRef::OUTSIDE.id(), -1);
        assert_eq!(CubeRef::from_id(0), CubeRef(0));
        assert_eq!(CubeRef::from_id(17).id(), 17);
        assert_eq!(CubeRef::from_id(-1), CubeRef::OUTSIDE);
        assert_eq!(CubeRef::from_id(-2), CubeRef::OUTSIDE);
        assert_eq!(CubeRef::from_id(i32::MIN), CubeRef::OUTSIDE);
        assert_eq!(CubeRef::from_id(i32::MAX).id(), i32::MAX);
    }

    #[test]
    fn the_surface_flags_are_the_bits_the_plans_name() {
        assert_eq!(SurfaceFlags::TWO_SIDED.0, 1 << 16);
        assert_eq!(SurfaceFlags::WATER.0, 1 << 17 | 1 << 5);
        assert_eq!(SurfaceFlags::ALL_MATERIALS.0, 0x1F << 8);
        assert_eq!(SurfaceFlags::BOUNCY.0, 1 << 15);
        assert_eq!(SurfaceFlags::WATER_SURFACE.0, 1 << 17);
        assert_eq!(SurfaceFlags::CAMERA_IGNORED.0, 1 << 18);
        assert_eq!(SurfaceFlags::CAMERA_SKIPPED.0, 1 << 23);
        assert_eq!(SurfaceFlags::HOT.0, 1 << 27);
    }
}
