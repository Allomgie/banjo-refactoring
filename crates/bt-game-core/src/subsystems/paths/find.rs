//! `subsystems::paths::find` (TU `gl/spline/find.c`, overlay `glsplinefind`): which path runs
//! through a point.
//!
//! The framework (4b's `find_path_through` and `find_path_at`) and the kinds of wave 5 ask the
//! registry which path has a control point exactly at a position, which path has two points in a
//! row at two positions, or which path runs through the position of a node prop. Paths are tried
//! in id order, points in order, and positions are equal by float equality (so `-0.0` equals
//! `0.0` and a NaN equals nothing).
//!
//! | Original | Rust |
//! |---|---|
//! | `_glsplinefind_entrypoint_0`, `_glsplinefind_entrypoint_1` | [`find_path_at_node_prop`] (one body: `_1` is `_0` without the position) |
//! | `_glsplinefind_entrypoint_2` | [`find_path_at`] |
//! | `_glsplinefind_entrypoint_3` | [`find_path_at_point`] |
//! | `_glsplinefind_entrypoint_4` | [`find_path_through`] |
//!
//! # Equivalence decisions
//!
//! - **The node prop's position** the original writes through its second argument before the
//!   search (and the search cannot stop) is returned with the path.
//! - **The integer positions** the framework passes (the original types them as floats and
//!   converts them with `func_800EE84C`) are [`IntVec3`]s.
//!
//! # Glitch candidates (DEVIATIONS rows, reachability unknown)
//!
//! - **G5** `from` matches the last point of a path: the original compares `to` with the 12 bytes
//!   behind the path's block; the port stops with `paths: from is the last point of a path, the
//!   next point lies behind its block`.

use super::PathId;
use super::PathState;
use bt_core::math::vec3::{IntVec3, Vec3, equal, int_to_float};

/// What the finders ask of the world besides the registry (R-up; a narrow trait of the leaf).
pub trait PathFindServices {
    /// `_gccubesearch_entrypoint_2`: the position of the first node prop with an id, `None` when
    /// no prop has it.
    fn prop_position_by_id(&mut self, id: i32) -> Option<IntVec3>;
}

/// What the finders need of a world.
pub trait PathFindWorld: PathState + PathFindServices {}

impl<W> PathFindWorld for W where W: PathState + PathFindServices {}

/// F11. The path through the position of the first node prop with an id, with that position as
/// floats; [`PathId`] -1 and no position when no prop has the id.
#[doc(alias = "glsplinefind_entrypoint_0")]
#[doc(alias = "_glsplinefind_entrypoint_0")]
#[doc(alias = "glsplinefind_entrypoint_1")]
#[doc(alias = "_glsplinefind_entrypoint_1")]
pub fn find_path_at_node_prop<W: PathFindWorld>(world: &mut W, id: i32) -> (PathId, Option<Vec3>) {
    let Some(position) = world.prop_position_by_id(id) else {
        return (PathId(-1), None);
    };
    let mut point = Vec3::default();
    int_to_float(&mut point, &position);
    (find_path_at(world, &position), Some(point))
}

/// F12. The path with a control point exactly at an integer position ([`find_path_at_point`] on its
/// conversion to floats).
#[doc(alias = "glsplinefind_entrypoint_2")]
#[doc(alias = "_glsplinefind_entrypoint_2")]
pub fn find_path_at<W: PathState>(world: &mut W, position: &IntVec3) -> PathId {
    let mut point = Vec3::default();
    int_to_float(&mut point, position);
    find_path_at_point(world, &point)
}

/// F13. The path with a control point exactly at a position, the first one in id order; -1 for
/// none.
#[doc(alias = "glsplinefind_entrypoint_3")]
#[doc(alias = "_glsplinefind_entrypoint_3")]
pub fn find_path_at_point<W: PathState>(world: &mut W, position: &Vec3) -> PathId {
    let registry = &world.paths().registry;
    for (index, registered) in registry.paths.iter().enumerate() {
        if registered
            .path
            .points
            .iter()
            .any(|point| equal(position, point))
        {
            return PathId(index as i32);
        }
    }
    PathId(-1)
}

/// F14. The path with two points in a row at two integer positions, `from` then `to`; -1 for none.
/// `to` is compared only where `from` matched.
///
/// # Panics
///
/// When `from` matches the last point of a path before the path that matches (G5).
#[doc(alias = "glsplinefind_entrypoint_4")]
#[doc(alias = "_glsplinefind_entrypoint_4")]
pub fn find_path_through<W: PathState>(world: &mut W, from: &IntVec3, to: &IntVec3) -> PathId {
    let (mut from_point, mut to_point) = (Vec3::default(), Vec3::default());
    int_to_float(&mut from_point, from);
    int_to_float(&mut to_point, to);
    let registry = &world.paths().registry;
    for (index, registered) in registry.paths.iter().enumerate() {
        let points = &registered.path.points;
        for (at, point) in points.iter().enumerate() {
            if equal(&from_point, point) {
                let next = points.get(at + 1).unwrap_or_else(|| {
                    panic!("paths: from is the last point of a path, the next point lies behind its block")
                });
                if equal(&to_point, next) {
                    return PathId(index as i32);
                }
            }
        }
    }
    PathId(-1)
}

#[cfg(test)]
mod tests;
