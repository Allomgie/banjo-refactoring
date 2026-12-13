//! `world::spatial::prop_search` (TUs `overlays/gc/cubesearch.c` and the search
//! part of `overlays/gs/propmarker.c`; plan `l7/prop_search.md`): the search of
//! the map's node props by marker id.
//!
//! A "marker" is a node prop of kind 6 that is live: its pass-on bit is set,
//! or it is clear and the node's end bit (the second enable bit, bit 8 of the
//! links word) is set. The searches find the first marker with an id in a
//! cube, collect the markers with an id or an id list over all cubes or the
//! cubes around a position, give the nearest marker to a position, count by
//! value, find the first node prop with a value, and hand out every node prop
//! with a value.
//!
//! | Original | Rust |
//! |---|---|
//! | `gspropmarker_entrypoint_0` | [`first_marker_in_cube`] |
//! | `gspropmarker_entrypoint_1` | [`markers_in_cube`] |
//! | `gspropmarker_entrypoint_2` | [`marker_positions_in_cube`] |
//! | `gccubesearch_entrypoint_14` | [`first_prop_with_id`] |
//! | `gccubesearch_entrypoint_15` | [`prop_with_id_and_value_nearby`] |
//! | `gccubesearch_entrypoint_0` | [`first_prop_with_id_near_actor`] |
//! | `gccubesearch_entrypoint_1` | [`first_prop_with_id_near`] |
//! | `gccubesearch_entrypoint_2` | [`prop_position_by_id`] |
//! | `gccubesearch_entrypoint_3` | [`prop_position_by_id_float`] |
//! | `gccubesearch_entrypoint_4` | [`search_nearest_prop_with_ids`] |
//! | `func_80800160_gccubesearch` | [`squared_length`] |
//! | `gccubesearch_entrypoint_5`, `_6` | [`nearest_prop_with_ids`], [`nearest_prop_with_ids_nearby`] |
//! | `gccubesearch_entrypoint_7`, `_8`, `_9` | [`props_with_ids`], [`props_with_ids_nearby`], [`props_with_id`] |
//! | `gccubesearch_entrypoint_10` | [`count_props_with_id_below`] |
//! | `gccubesearch_entrypoint_11` | [`prop_positions_with_id`] |
//! | `func_80800590_gccubesearch` | [`nearest_prop_position`] |
//! | `gccubesearch_entrypoint_12`, `_13` | [`nearest_prop_position_by_id`], [`nearest_prop_position_by_id_flat`] |
//! | `gccubesearch_entrypoint_16` | [`nearest_prop`] |
//! | `gccubesearch_entrypoint_17` | [`prop_with_value`] |
//! | `gccubesearch_entrypoint_18` | [`all_node_props`] |
//!
//! The functions are free functions over the grid (`world.spatial().grid`) and
//! the node props (`world.framework().props`), like `nearest_prop`; the
//! world's `GridWorld` methods of the same names are the up-calls that reach
//! them. The module has no state: the static buffer of `_10` is a local list
//! (O8).
//!
//! Equivalence decisions:
//!
//! * **The out-parameters are results or lists.** The original's `found`
//!   pointers are `&mut Vec`s the caller owns; the functions append, and the
//!   returned count is what they appended. The caller's `max` is the room
//!   (`max - count` passed on), kept as `i32`.
//! * **Id lists are slices.** The original's lists end at -1; a slice ends at
//!   its length or at the first -1, whichever is first.
//! * **The null test of a cube never fires** (the grid's `cube_at_coordinates`
//!   answers the outside cube beyond the grid), so it is not ported.
//! * **A cube with a node count of 0 reads nothing**: the node array is not
//!   asked for (the original reads nothing either).
//! * **The static scan order of `_18`** (x outer, y, z inner, each cube's nodes
//!   in order) is the original's find-next; the port collects what the
//!   original's caller loop would get until the walk's -1 (the nodes with a
//!   value of 0 are passed over).

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::props::NodePropRef;
use crate::actors::framework::props::node::NodeProp;
use crate::actors::framework::props::storage::node_count;
use crate::actors::framework::world::ActorWorld;
use crate::world::spatial::nearest_prop::{FoundProp, SearchKind, consider_cube_for_search};
use crate::world::spatial::{CubeRef, SpatialState};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{
    IntVec3, Vec3, distance_squared, distance_squared_xz, float_to_int, int_to_float, short_to_int,
};

/// The room of the nearest and the counting searches (the code's 40) \[fixed; R-4.11\].
pub const SEARCH_ROOM: usize = 40;
/// The node kind the searches look for \[fixed; a code literal\].
pub const MARKER_KIND: u8 = 6;

/// The distance of [`nearest_prop_position`] \[fixed\]: `distance_squared` or
/// `distance_squared_xz`.
pub type PropDistance = fn(&Vec3, &Vec3) -> f32;

/// Whether a node is a live marker: kind 6 and enabled, or not enabled and
/// the second enable bit set (the shared test of the three cube searches).
fn is_live_marker(node: &NodeProp) -> bool {
    (node.shape.passes_on() || node.links.is_end()) && node.shape.kind().0 == MARKER_KIND
}

/// The node props of a cube's run, in order (nothing for a count of 0).
fn node_run<W: SpatialState + ActorWorld>(world: &W, cube: CubeRef) -> Vec<NodePropRef> {
    let range = world.spatial().grid.cube(cube).nodes;
    if node_count(range) == 0 {
        return Vec::new();
    }
    world.framework().props.nodes_in_range(range).collect()
}

/// The three cube coordinates around a cell, each axis clamped to the grid's box.
fn cell_bounds<W: SpatialState + ActorWorld>(world: &W, cell: &IntVec3) -> ([i32; 3], [i32; 3]) {
    let (min, max) = world.spatial().grid.coordinate_bounds();
    let cell = [cell.x, cell.y, cell.z];
    let min = [min.x, min.y, min.z];
    let max = [max.x, max.y, max.z];
    let mut low = [0; 3];
    let mut high = [0; 3];
    for axis in 0..3 {
        low[axis] = (cell[axis] - 1).max(min[axis]);
        high[axis] = (cell[axis] + 1).min(max[axis]);
    }
    (low, high)
}

/// The first marker with an id in the cubes around a cell (x outer, then y,
/// then z) for which `accept` holds.
fn first_marker_around<W: SpatialState + ActorWorld>(
    world: &W,
    cell: &IntVec3,
    id: i32,
    accept: impl Fn(&NodeProp) -> bool,
) -> Option<NodePropRef> {
    let (low, high) = cell_bounds(world, cell);
    for x in low[0]..=high[0] {
        for y in low[1]..=high[1] {
            for z in low[2]..=high[2] {
                let cube = world
                    .spatial()
                    .grid
                    .cube_at_coordinates(&IntVec3::new(x, y, z));
                if let Some(node) = first_marker_in_cube(world, cube, id)
                    && accept(&world.framework().props.node(node))
                {
                    return Some(node);
                }
            }
        }
    }
    None
}

/// F1 \[fixed\]. The first live marker with the id in a cube.
#[doc(alias = "gspropmarker_entrypoint_0")]
pub fn first_marker_in_cube<W: SpatialState + ActorWorld>(
    world: &W,
    cube: CubeRef,
    id: i32,
) -> Option<NodePropRef> {
    node_run(world, cube).into_iter().find(|&node| {
        let node = world.framework().props.node(node);
        is_live_marker(&node) && i32::from(node.id) == id
    })
}

/// F2 \[fixed\]. The cube's live markers whose id is in `ids`, at most `max`,
/// appended to `found`; the count.
#[doc(alias = "gspropmarker_entrypoint_1")]
pub fn markers_in_cube<W: SpatialState + ActorWorld>(
    world: &W,
    cube: CubeRef,
    ids: &[i32],
    found: &mut Vec<NodePropRef>,
    max: i32,
) -> i32 {
    let mut count = 0;
    if max == 0 {
        return 0;
    }
    for node_ref in node_run(world, cube) {
        if count >= max {
            break;
        }
        let node = world.framework().props.node(node_ref);
        if !is_live_marker(&node) {
            continue;
        }
        if ids
            .iter()
            .take_while(|&&id| id != -1)
            .any(|&id| i32::from(node.id) == id)
        {
            found.push(node_ref);
            count += 1;
        }
    }
    count
}

/// F3 \[fixed\]. The positions of the cube's live markers with the id, as
/// floats, at most `max`, appended to `found`; the count.
#[doc(alias = "gspropmarker_entrypoint_2")]
pub fn marker_positions_in_cube<W: SpatialState + ActorWorld>(
    world: &W,
    cube: CubeRef,
    id: i32,
    found: &mut Vec<Vec3>,
    max: i32,
) -> i32 {
    let mut count = 0;
    for node_ref in node_run(world, cube) {
        if count >= max {
            break;
        }
        let node = world.framework().props.node(node_ref);
        if is_live_marker(&node) && i32::from(node.id) == id {
            found.push(Vec3::new(
                f32::from(node.position.x),
                f32::from(node.position.y),
                f32::from(node.position.z),
            ));
            count += 1;
        }
    }
    count
}

/// F4 \[fixed\]. The first marker with the id: in the cubes around `near`
/// first, then in every layer with nodes (y outer, then x, then z).
///
/// # Panics
///
/// As the grid's functions: a node count whose node array does not exist, a
/// layer the counts do not hold.
#[doc(alias = "gccubesearch_entrypoint_14")]
pub fn first_prop_with_id<W: SpatialState + ActorWorld>(
    world: &mut W,
    id: i32,
    near: Option<&IntVec3>,
) -> Option<NodePropRef> {
    let (min, max) = world.spatial().grid.coordinate_bounds();
    if let Some(near) = near {
        let mut position = Vec3::default();
        int_to_float(&mut position, near);
        let mut cell = IntVec3::default();
        world
            .spatial()
            .grid
            .clamped_coordinates(&mut cell, &position);
        if let Some(node) = first_marker_around(world, &cell, id, |_| true) {
            return Some(node);
        }
    }
    for y in min.y..=max.y {
        if !world.spatial().layer_has_nodes(y - min.y) {
            continue;
        }
        for x in min.x..=max.x {
            for z in min.z..=max.z {
                let cube = world
                    .spatial()
                    .grid
                    .cube_at_coordinates(&IntVec3::new(x, y, z));
                if let Some(node) = first_marker_in_cube(world, cube, id) {
                    return Some(node);
                }
            }
        }
    }
    None
}

/// F5 \[fixed\]. A marker with the id in the cubes around `position`; with
/// `value` other than 0 its value (the placement bits) must match.
///
/// # Panics
///
/// As the grid's clamped coordinates (a position the float conversion stops
/// on) and F4.
#[doc(alias = "gccubesearch_entrypoint_15")]
pub fn prop_with_id_and_value_nearby<W: SpatialState + ActorWorld>(
    world: &mut W,
    id: i32,
    value: u32,
    position: &Vec3,
) -> Option<NodePropRef> {
    let mut cell = IntVec3::default();
    world
        .spatial()
        .grid
        .clamped_coordinates(&mut cell, position);
    first_marker_around(world, &cell, id, |node| {
        value == 0 || value == node.links.placement()
    })
}

/// F6 \[fixed\]. F4 around an actor's position (each axis truncated), or
/// anywhere for no actor.
///
/// # Panics
///
/// The truncation's stop point (`truncate_to_i32`).
#[doc(alias = "gccubesearch_entrypoint_0")]
pub fn first_prop_with_id_near_actor<W: SpatialState + ActorWorld>(
    world: &mut W,
    id: i32,
    actor: Option<ActorIndex>,
) -> Option<NodePropRef> {
    match actor {
        None => first_prop_with_id(world, id, None),
        Some(actor) => {
            let position = world.framework().actors.get(actor).position;
            first_prop_with_id_near(world, id, &position)
        }
    }
}

/// F7 \[fixed\]. F4 around a position (each axis truncated).
///
/// # Panics
///
/// As F6.
#[doc(alias = "gccubesearch_entrypoint_1")]
pub fn first_prop_with_id_near<W: SpatialState + ActorWorld>(
    world: &mut W,
    id: i32,
    position: &Vec3,
) -> Option<NodePropRef> {
    let mut cell = IntVec3::default();
    float_to_int(&mut cell, position);
    first_prop_with_id(world, id, Some(&cell))
}

/// F8 \[fixed\]. The position of the first marker with the id anywhere.
#[doc(alias = "gccubesearch_entrypoint_2")]
pub fn prop_position_by_id<W: SpatialState + ActorWorld>(
    world: &mut W,
    id: i32,
) -> Option<IntVec3> {
    let node = first_prop_with_id(world, id, None)?;
    let mut position = IntVec3::default();
    short_to_int(&mut position, &world.framework().props.node(node).position);
    Some(position)
}

/// F9 \[fixed\]. The same as floats.
#[doc(alias = "gccubesearch_entrypoint_3")]
pub fn prop_position_by_id_float<W: SpatialState + ActorWorld>(
    world: &mut W,
    id: i32,
) -> Option<Vec3> {
    let position = prop_position_by_id(world, id)?;
    let mut out = Vec3::default();
    int_to_float(&mut out, &position);
    Some(out)
}

/// F10 \[fixed\]. The marker with an id of `ids` nearest to `position` (whole
/// units, squared, wrapping), over all cubes or the cubes around. Of the
/// first 40 found; the first of equal distances wins.
///
/// The position is truncated per axis and stored as halfwords (a position
/// beyond the `i16` range wraps, G-L7-17).
///
/// # Panics
///
/// As F6.
#[doc(alias = "gccubesearch_entrypoint_4")]
pub fn search_nearest_prop_with_ids<W: SpatialState + ActorWorld>(
    world: &mut W,
    ids: &[i32],
    position: &Vec3,
    nearby: bool,
) -> Option<NodePropRef> {
    let whole = [
        truncate_to_i32(position.x),
        truncate_to_i32(position.y),
        truncate_to_i32(position.z),
    ];
    let whole = whole.map(|value| value as i16);
    let mut found = Vec::new();
    let count = if nearby {
        props_with_ids_nearby(world, ids, &mut found, SEARCH_ROOM as i32, position)
    } else {
        props_with_ids(world, ids, &mut found, SEARCH_ROOM as i32)
    };
    if count == 0 {
        return None;
    }
    let mut best_distance = i32::MAX;
    let mut best = None;
    for node_ref in found {
        let node = world.framework().props.node(node_ref);
        let distance = squared_length(
            i32::from(whole[0]) - i32::from(node.position.x),
            i32::from(whole[1]) - i32::from(node.position.y),
            i32::from(whole[2]) - i32::from(node.position.z),
        );
        if distance < best_distance {
            best_distance = distance;
            best = Some(node_ref);
        }
    }
    best
}

/// F11 \[fixed\]. The squared length in `i32` (wrapping).
#[doc(alias = "func_80800160_gccubesearch")]
pub fn squared_length(dx: i32, dy: i32, dz: i32) -> i32 {
    dx.wrapping_mul(dx)
        .wrapping_add(dy.wrapping_mul(dy))
        .wrapping_add(dz.wrapping_mul(dz))
}

/// F12 \[fixed\]. F10 over all cubes.
///
/// # Panics
///
/// As F6.
#[doc(alias = "gccubesearch_entrypoint_5")]
pub fn nearest_prop_with_ids<W: SpatialState + ActorWorld>(
    world: &mut W,
    ids: &[i32],
    position: &Vec3,
) -> Option<NodePropRef> {
    search_nearest_prop_with_ids(world, ids, position, false)
}

/// F13 \[fixed\]. F10 over the cubes around the position.
///
/// # Panics
///
/// As F6.
#[doc(alias = "gccubesearch_entrypoint_6")]
pub fn nearest_prop_with_ids_nearby<W: SpatialState + ActorWorld>(
    world: &mut W,
    ids: &[i32],
    position: &Vec3,
) -> Option<NodePropRef> {
    search_nearest_prop_with_ids(world, ids, position, true)
}

/// F14 \[fixed\]. The markers with an id of `ids` over all cubes (by index),
/// at most `max`, appended to `found`; the count.
#[doc(alias = "gccubesearch_entrypoint_7")]
pub fn props_with_ids<W: SpatialState + ActorWorld>(
    world: &mut W,
    ids: &[i32],
    found: &mut Vec<NodePropRef>,
    max: i32,
) -> i32 {
    let mut count = 0;
    let cubes: Vec<CubeRef> = world.spatial().grid.all_cubes().collect();
    for cube in cubes {
        count += markers_in_cube(world, cube, ids, found, max - count);
    }
    count
}

/// F15 \[fixed\]. The same over the cubes with nodes around `position`
/// (the state's list of nearby cubes is replaced).
///
/// # Panics
///
/// The position's float conversion (`float_to_int`) and the grid's search.
#[doc(alias = "gccubesearch_entrypoint_8")]
pub fn props_with_ids_nearby<W: SpatialState + ActorWorld>(
    world: &mut W,
    ids: &[i32],
    found: &mut Vec<NodePropRef>,
    max: i32,
    position: &Vec3,
) -> i32 {
    let mut cell = IntVec3::default();
    float_to_int(&mut cell, position);
    world.spatial_mut().find_cubes_with_nodes_around(&cell);
    let cubes = world.spatial().nearby_node_cubes.clone();
    let mut count = 0;
    for cube in cubes {
        count += markers_in_cube(world, cube, ids, found, max - count);
    }
    count
}

/// F16 \[fixed\]. F14 for one id (the original is K&R and passes `found` and
/// `max` on).
#[doc(alias = "gccubesearch_entrypoint_9")]
pub fn props_with_id<W: SpatialState + ActorWorld>(
    world: &mut W,
    id: i32,
    found: &mut Vec<NodePropRef>,
    max: i32,
) -> i32 {
    props_with_ids(world, &[id], found, max)
}

/// F17 \[fixed\]. How many of the first 40 markers with the id have a value
/// (the placement bits) below `limit`. The list is a local (the original's
/// static buffer, O8).
#[doc(alias = "gccubesearch_entrypoint_10")]
#[doc(alias = "B_80800EB0_gccubesearch")]
pub fn count_props_with_id_below<W: SpatialState + ActorWorld>(
    world: &mut W,
    id: i32,
    limit: u32,
) -> i32 {
    let mut found = Vec::new();
    props_with_id(world, id, &mut found, SEARCH_ROOM as i32);
    let mut matches = 0;
    for node_ref in found {
        if world.framework().props.node(node_ref).links.placement() < limit {
            matches += 1;
        }
    }
    matches
}

/// F18 \[fixed\]. The positions of the markers with the id over all cubes, at
/// most `max`, appended to `found`; the count.
#[doc(alias = "gccubesearch_entrypoint_11")]
pub fn prop_positions_with_id<W: SpatialState + ActorWorld>(
    world: &mut W,
    id: i32,
    found: &mut Vec<Vec3>,
    max: i32,
) -> i32 {
    let mut count = 0;
    let cubes: Vec<CubeRef> = world.spatial().grid.all_cubes().collect();
    for cube in cubes {
        count += marker_positions_in_cube(world, cube, id, found, max - count);
    }
    count
}

/// F19 \[fixed\]. The position of the marker with the id nearest to
/// `reference` by `distance` (of the first 40); the first of equal distances.
/// None for no marker and when no distance is below `f32::MAX`.
#[doc(alias = "func_80800590_gccubesearch")]
pub fn nearest_prop_position<W: SpatialState + ActorWorld>(
    world: &mut W,
    id: i32,
    reference: &Vec3,
    distance: PropDistance,
) -> Option<Vec3> {
    let mut positions = Vec::new();
    let count = prop_positions_with_id(world, id, &mut positions, SEARCH_ROOM as i32);
    if count == 0 {
        return None;
    }
    let mut best_distance = f32::MAX;
    let mut best = Vec3::default();
    for position in positions {
        let candidate = distance(reference, &position);
        if candidate < best_distance {
            best_distance = candidate;
            best = position;
        }
    }
    if best_distance == f32::MAX {
        return None;
    }
    Some(best)
}

/// F20 \[fixed\]. F19 by the squared distance.
#[doc(alias = "gccubesearch_entrypoint_12")]
pub fn nearest_prop_position_by_id<W: SpatialState + ActorWorld>(
    world: &mut W,
    id: i32,
    reference: &Vec3,
) -> Option<Vec3> {
    nearest_prop_position(world, id, reference, distance_squared)
}

/// F21 \[fixed\]. F19 by the squared horizontal distance.
#[doc(alias = "gccubesearch_entrypoint_13")]
pub fn nearest_prop_position_by_id_flat<W: SpatialState + ActorWorld>(
    world: &mut W,
    id: i32,
    reference: &Vec3,
) -> Option<Vec3> {
    nearest_prop_position(world, id, reference, distance_squared_xz)
}

/// F22 \[fixed\]. The root's nearest-prop search over every cube.
///
/// # Panics
///
/// As the root's `consider_cube_for_search`.
#[doc(alias = "gccubesearch_entrypoint_16")]
pub fn nearest_prop<W: SpatialState + ActorWorld>(
    world: &mut W,
    origin: &IntVec3,
    kind: SearchKind,
    radius: u32,
) -> Option<FoundProp> {
    world.spatial_mut().search.begin(origin, kind, radius);
    let cubes: Vec<CubeRef> = world.spatial().grid.all_cubes().collect();
    for cube in cubes {
        consider_cube_for_search(world, cube);
    }
    world.spatial().search.found()
}

/// F23 \[fixed\]. The first node prop whose value (the placement bits) is
/// `value`, in the layers with nodes (y outer, then x, then z), and its cube.
#[doc(alias = "gccubesearch_entrypoint_17")]
pub fn prop_with_value<W: SpatialState + ActorWorld>(
    world: &mut W,
    value: u32,
) -> Option<(NodePropRef, CubeRef)> {
    let (min, max) = world.spatial().grid.coordinate_bounds();
    for y in min.y..=max.y {
        if !world.spatial().layer_has_nodes(y - min.y) {
            continue;
        }
        for x in min.x..=max.x {
            for z in min.z..=max.z {
                let cube = world
                    .spatial()
                    .grid
                    .cube_at_coordinates(&IntVec3::new(x, y, z));
                for node_ref in node_run(world, cube) {
                    if world.framework().props.node(node_ref).links.placement() == value {
                        return Some((node_ref, cube));
                    }
                }
            }
        }
    }
    None
}

/// F24 \[fixed; the interface's collected form\]. Every node prop with a
/// value other than 0 and its value, in the find-next's order: x outer, then
/// y, then z, each cube's nodes in order.
#[doc(alias = "gccubesearch_entrypoint_18")]
pub fn all_node_props<W: SpatialState + ActorWorld>(world: &mut W) -> Vec<(NodePropRef, i32)> {
    let (min, max) = world.spatial().grid.coordinate_bounds();
    let mut found = Vec::new();
    for x in min.x..=max.x {
        for y in min.y..=max.y {
            for z in min.z..=max.z {
                let cube = world
                    .spatial()
                    .grid
                    .cube_at_coordinates(&IntVec3::new(x, y, z));
                for node_ref in node_run(world, cube) {
                    let value = world.framework().props.node(node_ref).links.placement();
                    if value != 0 {
                        found.push((node_ref, value as i32));
                    }
                }
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
    use crate::actors::framework::props::node::NodeKind;
    use crate::actors::framework::world::Framework;
    use crate::world::spatial::{Cube, Spatial};
    use bt_core::math::vec3::ShortVec3;

    struct Searching {
        spatial: Spatial<Searching>,
        framework: Framework,
    }

    impl SpatialState for Searching {
        fn spatial(&self) -> &Spatial<Self> {
            &self.spatial
        }
        fn spatial_mut(&mut self) -> &mut Spatial<Self> {
            &mut self.spatial
        }
    }

    impl ActorWorld for Searching {
        fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
            None
        }
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            unreachable!("no kind is asked")
        }
    }

    /// A node of the test: kind, pass-on bit, end bit, id, x position.
    type Node = (u8, bool, bool, u16, i16);

    /// A world whose only cube has the given nodes.
    fn world_with(nodes: &[Node]) -> Searching {
        let mut framework = Framework::default();
        framework.props.init();
        let mut cube = Cube::default();
        for &(kind, passes_on, is_end, id, x) in nodes {
            let node = framework.props.push_node(&mut cube.nodes);
            framework.props.update_node(node, |n| {
                n.shape.set_kind(NodeKind(kind));
                n.shape.set_passes_on(passes_on);
                n.links.set_is_end(is_end);
                n.id = id;
                n.position = ShortVec3 { x, y: 2, z: 3 };
            });
        }
        let mut spatial = Spatial::default();
        spatial.grid.cubes = Some(vec![cube]);
        Searching { spatial, framework }
    }

    fn first_cube(_: &Searching) -> CubeRef {
        CubeRef(0)
    }

    #[test]
    fn a_marker_is_live_with_either_enable_bit() {
        let world = world_with(&[
            (6, false, false, 1, 10),
            (6, true, false, 1, 20),
            (6, false, true, 1, 30),
            (5, true, true, 1, 40),
        ]);
        let cube = first_cube(&world);
        let mut found = Vec::new();
        assert_eq!(markers_in_cube(&world, cube, &[1, -1], &mut found, 10), 2);
        let first = first_marker_in_cube(&world, cube, 1).expect("a marker");
        assert_eq!(world.framework.props.node(first).position.x, 20);
    }

    #[test]
    fn the_collection_stops_at_the_room_and_at_the_list_end() {
        let world = world_with(&[
            (6, true, false, 1, 10),
            (6, true, false, 2, 20),
            (6, true, false, 1, 30),
        ]);
        let cube = first_cube(&world);
        let mut found = Vec::new();
        assert_eq!(markers_in_cube(&world, cube, &[1, 2], &mut found, 2), 2);
        assert_eq!(found.len(), 2);
        let mut found = Vec::new();
        assert_eq!(markers_in_cube(&world, cube, &[2, -1, 1], &mut found, 5), 1);
        let mut found = Vec::new();
        assert_eq!(markers_in_cube(&world, cube, &[1], &mut found, 0), 0);
    }

    #[test]
    fn the_positions_of_the_markers_are_floats() {
        let world = world_with(&[(6, true, false, 7, 10), (6, true, false, 8, 20)]);
        let cube = first_cube(&world);
        let mut found = Vec::new();
        assert_eq!(marker_positions_in_cube(&world, cube, 7, &mut found, 4), 1);
        assert_eq!(found, vec![Vec3::new(10.0, 2.0, 3.0)]);
    }
}
