//! Unit tests of the finders: the float equality, the order of the paths and the points, and
//! the case the oracle cannot reach (G5).

use super::*;
use crate::subsystems::paths::Paths;
use crate::subsystems::paths::registry::{RegisteredPath, SplinePath};

struct TestWorld {
    paths: Paths,
    positions: Vec<(i32, IntVec3)>,
    asked: Vec<i32>,
}

impl PathState for TestWorld {
    fn paths(&self) -> &Paths {
        &self.paths
    }
    fn paths_mut(&mut self) -> &mut Paths {
        &mut self.paths
    }
}

impl PathFindServices for TestWorld {
    fn prop_position_by_id(&mut self, id: i32) -> Option<IntVec3> {
        self.asked.push(id);
        self.positions
            .iter()
            .find(|(prop, _)| *prop == id)
            .map(|(_, position)| *position)
    }
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3 { x, y, z }
}

fn iv(x: i32, y: i32, z: i32) -> IntVec3 {
    IntVec3 { x, y, z }
}

fn world(paths: &[Vec<Vec3>]) -> TestWorld {
    let mut world = TestWorld {
        paths: Paths::default(),
        positions: vec![(7, iv(10, 20, 30))],
        asked: Vec::new(),
    };
    world.paths.registry.paths = paths
        .iter()
        .map(|points| RegisteredPath {
            path: SplinePath {
                points: points.clone(),
                ..SplinePath::default()
            },
            nodes: Vec::new(),
        })
        .collect();
    world
}

#[test]
fn the_first_path_with_the_point_wins() {
    let mut world = world(&[
        vec![v(0.0, 0.0, 0.0), v(1.0, 1.0, 1.0)],
        vec![v(5.0, 5.0, 5.0), v(1.0, 1.0, 1.0)],
        vec![v(1.0, 1.0, 1.0)],
    ]);
    assert_eq!(find_path_at_point(&mut world, &v(1.0, 1.0, 1.0)), PathId(0));
    assert_eq!(find_path_at_point(&mut world, &v(5.0, 5.0, 5.0)), PathId(1));
}

#[test]
fn a_position_no_path_has_is_minus_one() {
    let mut world = world(&[vec![v(0.0, 0.0, 0.0), v(1.0, 1.0, 1.0)]]);
    assert_eq!(
        find_path_at_point(&mut world, &v(2.0, 1.0, 1.0)),
        PathId(-1)
    );
    assert_eq!(
        find_path_at_point(&mut world, &v(1.0, 2.0, 1.0)),
        PathId(-1)
    );
    assert_eq!(
        find_path_at_point(&mut world, &v(1.0, 1.0, 2.0)),
        PathId(-1)
    );
}

#[test]
fn every_component_has_to_match() {
    let mut world = world(&[vec![v(1.0, 2.0, 3.0)]]);
    for wrong in [v(0.0, 2.0, 3.0), v(1.0, 0.0, 3.0), v(1.0, 2.0, 0.0)] {
        assert_eq!(find_path_at_point(&mut world, &wrong), PathId(-1));
    }
    assert_eq!(find_path_at_point(&mut world, &v(1.0, 2.0, 3.0)), PathId(0));
}

#[test]
fn negative_zero_equals_zero_and_nan_equals_nothing() {
    let mut world = world(&[vec![v(0.0, 0.0, 0.0)], vec![v(f32::NAN, 0.0, 0.0)]]);
    assert_eq!(
        find_path_at_point(&mut world, &v(-0.0, -0.0, -0.0)),
        PathId(0)
    );
    assert_eq!(
        find_path_at_point(&mut world, &v(f32::NAN, 0.0, 0.0)),
        PathId(-1)
    );
}

#[test]
fn a_registry_without_paths_finds_none() {
    let mut world = world(&[]);
    assert_eq!(
        find_path_at_point(&mut world, &v(0.0, 0.0, 0.0)),
        PathId(-1)
    );
    assert_eq!(find_path_at(&mut world, &iv(0, 0, 0)), PathId(-1));
    assert_eq!(
        find_path_through(&mut world, &iv(0, 0, 0), &iv(0, 0, 0)),
        PathId(-1)
    );
}

#[test]
fn a_path_without_points_has_nothing_to_find() {
    let mut world = world(&[vec![], vec![v(0.0, 0.0, 0.0)]]);
    assert_eq!(find_path_at_point(&mut world, &v(0.0, 0.0, 0.0)), PathId(1));
}

#[test]
fn an_integer_position_is_converted_to_floats() {
    let mut world = world(&[vec![v(0.0, 0.0, 0.0), v(100.0, -200.0, 300.0)]]);
    assert_eq!(find_path_at(&mut world, &iv(100, -200, 300)), PathId(0));
    assert_eq!(find_path_at(&mut world, &iv(100, -200, 301)), PathId(-1));
}

#[test]
fn two_points_in_a_row_in_order() {
    let mut world = world(&[
        vec![
            v(1.0, 0.0, 0.0),
            v(2.0, 0.0, 0.0),
            v(3.0, 0.0, 0.0),
            v(5.0, 0.0, 0.0),
        ],
        vec![v(3.0, 0.0, 0.0), v(2.0, 0.0, 0.0), v(9.0, 0.0, 0.0)],
    ]);
    assert_eq!(
        find_path_through(&mut world, &iv(1, 0, 0), &iv(2, 0, 0)),
        PathId(0)
    );
    assert_eq!(
        find_path_through(&mut world, &iv(2, 0, 0), &iv(3, 0, 0)),
        PathId(0)
    );
    assert_eq!(
        find_path_through(&mut world, &iv(3, 0, 0), &iv(2, 0, 0)),
        PathId(1)
    );
    assert_eq!(
        find_path_through(&mut world, &iv(2, 0, 0), &iv(9, 0, 0)),
        PathId(1)
    );
    assert_eq!(
        find_path_through(&mut world, &iv(2, 0, 0), &iv(1, 0, 0)),
        PathId(-1)
    );
    assert_eq!(
        find_path_through(&mut world, &iv(1, 0, 0), &iv(3, 0, 0)),
        PathId(-1)
    );
}

#[test]
fn a_repeated_point_is_tried_at_each_place() {
    // The closed chain's head is its last point: from the first place `to` does not follow.
    let mut world = world(&[vec![
        v(1.0, 0.0, 0.0),
        v(2.0, 0.0, 0.0),
        v(1.0, 0.0, 0.0),
        v(3.0, 0.0, 0.0),
    ]]);
    assert_eq!(
        find_path_through(&mut world, &iv(1, 0, 0), &iv(3, 0, 0)),
        PathId(0)
    );
}

#[test]
#[should_panic(
    expected = "paths: from is the last point of a path, the next point lies behind its block"
)]
fn from_at_the_last_point_reads_behind_the_block() {
    let mut world = world(&[
        vec![v(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0)],
        vec![v(1.0, 0.0, 0.0), v(2.0, 0.0, 0.0)],
    ]);
    find_path_through(&mut world, &iv(1, 0, 0), &iv(2, 0, 0));
}

#[test]
fn from_at_the_last_point_of_a_later_path_is_never_reached() {
    let mut world = world(&[
        vec![v(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0)],
        vec![v(1.0, 0.0, 0.0)],
    ]);
    assert_eq!(
        find_path_through(&mut world, &iv(0, 0, 0), &iv(1, 0, 0)),
        PathId(0)
    );
}

#[test]
fn a_node_prop_gives_its_position_with_the_path() {
    let mut world = world(&[vec![v(0.0, 0.0, 0.0)], vec![v(10.0, 20.0, 30.0)]]);
    let (path, position) = find_path_at_node_prop(&mut world, 7);
    assert_eq!(path, PathId(1));
    assert_eq!(position, Some(v(10.0, 20.0, 30.0)));
    assert_eq!(world.asked, vec![7]);
}

#[test]
fn a_node_prop_no_map_has_is_minus_one_without_a_position() {
    let mut world = world(&[vec![v(10.0, 20.0, 30.0)]]);
    assert_eq!(find_path_at_node_prop(&mut world, 8), (PathId(-1), None));
}

#[test]
fn a_node_prop_off_every_path_still_gives_its_position() {
    let mut world = world(&[vec![v(0.0, 0.0, 0.0)]]);
    assert_eq!(
        find_path_at_node_prop(&mut world, 7),
        (PathId(-1), Some(v(10.0, 20.0, 30.0)))
    );
}
