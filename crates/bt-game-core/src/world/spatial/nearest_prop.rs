//! The nearest-prop search: look for the closest cube prop or node prop to a
//! point, with an optional filter of the game (`D_80132EA0`, `core2/1EC4CC0.c`).
//!
//! Wave 4b's step K0-D declared the records `g1/spatial_grid.md` T6 to T9,
//! which [`Spatial::search`](super::Spatial::search) holds; the plan's rest
//! `rest_spatial_grid_b` ports the functions F34 to F38 of the same plan:
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800EB860` | [`NearestPropSearch::set_filter`] (F34) |
//! | `func_800EB874` | [`NearestPropSearch::clear_filter`] (F35) |
//! | `func_800EB880` | [`NearestPropSearch::begin`] (F36) |
//! | `func_800EB8C0` | [`consider_cube_for_search`] (F37) |
//! | `func_800EBB30` | [`NearestPropSearch::found`] (F38) |
//!
//! The search is a small state machine: the leaf `prop_search` starts it
//! (`begin`), feeds it cube by cube (`consider_cube_for_search`) and reads
//! the result (`found`). The original's `D_80132EA0` (0x28 bytes) is
//! [`NearestPropSearch`], a field of [`Spatial`](super::Spatial).
//!
//! Equivalence decisions:
//!
//! * **The nearest prop is one value.** The original keeps the cube, the
//!   prop and the kind it was found for in three words that are written
//!   together and cleared together; the port keeps an `Option<FoundProp>`
//!   whose variant is the kind (1 and 2 name a cube prop, 3 a node prop).
//!   [`NearestPropSearch::found`] hands out that one value in place of the
//!   original's result and its two outputs.
//! * **The distances are 32-bit words.** The squared radius is an unsigned
//!   product (it wraps) stored into a word that the cube step compares as a
//!   signed number, so a radius from 46,341 to 65,535 starts the search with a
//!   negative best distance and finds nothing, and 65,536 squares to 0 (a
//!   larger radius gives the low 32 bits of its square); a squared distance is
//!   a sum of three squares in wrapping 32-bit arithmetic.
//! * **The filter is copied out of the state before it is called, and the
//!   state is read again after it.** The original reads the filter and its
//!   argument from the search block, calls through the pointer and then
//!   computes the node's distance a second time from the block's origin; the
//!   port takes the filter and the argument out of the state for the call
//!   and recomputes the distance from the state after it. (The game's filter
//!   never changes the search, so the two distances are the same value.)
//! * **The world reaches the props through `ActorWorld`.** The plan names
//!   `PropsAccess` for what stands for `world.framework().props`; the trait
//!   does not exist on main, the framework's own accessor is the same thing.
//! * **A cube range with elements and no start** (a count other than 0
//!   behind the empty handle) panics: the original then walks from the
//!   address 0, a read beside a block. The pool's own functions never leave
//!   such a range.

use crate::actors::framework::props::storage::{node_count, prop_count};
use crate::actors::framework::props::{CubePropRef, NodePropRef};
use crate::actors::framework::world::ActorWorld;
use crate::world::spatial::{CubeRef, SpatialState};
use bt_core::math::vec3::{IntVec3, ShortVec3};

/// T6 \[fixed\]. What a nearest-prop search looks for (`D_80132EA0` +0x10):
/// the starter stores what it gets, the cube step compares. \[O2\]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SearchKind(pub i32);

impl SearchKind {
    /// A cube prop that is neither a marker's nor a model: a sprite.
    pub const SPRITE: Self = Self(1);
    /// A cube prop that is a model.
    pub const MODEL: Self = Self(2);
    /// A node prop, which the filter may refuse.
    pub const NODE: Self = Self(3);
}

/// T7 \[fixed, R-hook\]. The filter of a node search: the node and the argument the setter got.
pub type PropFilter<W> = fn(&mut W, NodePropRef, i32) -> bool;

/// T8 \[fixed; O14\]. The nearest prop so far (`D_80132EA0` +0x14, +0x18,
/// +0x1C: the cube, the prop and its kind are written together and
/// cleared together).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FoundProp {
    Sprite { cube: CubeRef, prop: CubePropRef },
    Model { cube: CubeRef, prop: CubePropRef },
    Node { cube: CubeRef, node: NodePropRef },
}

/// T9 \[fixed\]. The nearest-prop search (`D_80132EA0`, 0x28 bytes).
pub struct NearestPropSearch<W> {
    /// +0x00.
    pub origin: IntVec3,
    /// +0x0C: starts as the radius squared (wrapped to 32 bits); compared as a signed word.
    pub best_distance_squared: i32,
    /// +0x10.
    pub kind: SearchKind,
    /// +0x14..+0x1F.
    pub best: Option<FoundProp>,
    /// +0x20.
    pub filter: Option<PropFilter<W>>,
    /// +0x24: stays when the filter is cleared \[O3\].
    pub filter_argument: i32,
}

impl<W> Default for NearestPropSearch<W> {
    fn default() -> Self {
        NearestPropSearch {
            origin: IntVec3::default(),
            best_distance_squared: 0,
            kind: SearchKind::default(),
            best: None,
            filter: None,
            filter_argument: 0,
        }
    }
}

impl<W> NearestPropSearch<W> {
    /// F34 \[fixed\]. Stores the filter and its argument, as they come.
    #[doc(alias = "func_800EB860")]
    pub fn set_filter(&mut self, filter: Option<PropFilter<W>>, argument: i32) {
        self.filter = filter;
        self.filter_argument = argument;
    }

    /// F35 \[fixed\]. Clears the filter; the argument stays.
    #[doc(alias = "func_800EB874")]
    pub fn clear_filter(&mut self) {
        self.filter = None;
    }

    /// F36 \[fixed\]. Starts a search: the origin, the squared radius, the
    /// kind (whatever comes); nothing found. \[D\]: `int` without a result.
    #[doc(alias = "func_800EB880")]
    pub fn begin(&mut self, origin: &IntVec3, kind: SearchKind, radius: u32) {
        self.origin = *origin;
        self.best_distance_squared = radius.wrapping_mul(radius) as i32;
        self.kind = kind;
        self.best = None;
    }

    /// F38 \[fixed; O6: one value for the original's result and two
    /// outputs\]. The nearest prop found.
    #[doc(alias = "func_800EBB30")]
    pub fn found(&self) -> Option<FoundProp> {
        self.best
    }
}

/// H3 \[preferred\]. The squared distance of a prop's position to the
/// search's origin, in wrapping 32-bit arithmetic.
fn distance_squared_to(origin: &IntVec3, position: &ShortVec3) -> i32 {
    let square = |difference: i32| difference.wrapping_mul(difference);
    square(i32::from(position.x).wrapping_sub(origin.x))
        .wrapping_add(square(i32::from(position.y).wrapping_sub(origin.y)))
        .wrapping_add(square(i32::from(position.z).wrapping_sub(origin.z)))
}

/// F37 \[fixed\]. Lets a cube's props take part in the search: for the
/// sprite and model kinds the cube's props that are no markers' and of the
/// kind; for the node kind its node props, each nearer one offered to the
/// filter. A prop is taken when it is strictly nearer than the best so far.
/// Any other kind finds nothing.
///
/// # Panics
///
/// For a cube range with elements and no start, and where the prop arrays
/// do not exist or lack an element the range names (see the module's
/// equivalence decisions).
#[doc(alias = "func_800EB8C0")]
pub fn consider_cube_for_search<W: SpatialState + ActorWorld>(world: &mut W, cube: CubeRef) {
    let kind = world.spatial().search.kind;
    let record = *world.spatial().grid.cube(cube);
    if prop_count(record.props) != 0 && (kind == SearchKind::SPRITE || kind == SearchKind::MODEL) {
        assert!(
            record.props.start != 0 || record.props.count <= 0,
            "consider_cube_for_search: a prop range with elements and no start"
        );
        for prop_ref in world.framework().props.in_range(record.props) {
            let prop = world.framework().props.prop(prop_ref);
            if prop.flags.is_marker() {
                continue;
            }
            let search = &world.spatial().search;
            let distance = distance_squared_to(&search.origin, &prop.position);
            let prop_kind = if prop.flags.is_model() {
                SearchKind::MODEL
            } else {
                SearchKind::SPRITE
            };
            if distance < search.best_distance_squared && prop_kind == search.kind {
                let search = &mut world.spatial_mut().search;
                search.best_distance_squared = distance;
                search.best = Some(if prop_kind == SearchKind::MODEL {
                    FoundProp::Model {
                        cube,
                        prop: prop_ref,
                    }
                } else {
                    FoundProp::Sprite {
                        cube,
                        prop: prop_ref,
                    }
                });
            }
        }
    }
    if node_count(record.nodes) != 0 && kind == SearchKind::NODE {
        assert!(
            record.nodes.start != 0 || record.nodes.count <= 0,
            "consider_cube_for_search: a node range with elements and no start"
        );
        for node_ref in world.framework().props.nodes_in_range(record.nodes) {
            let node = world.framework().props.node(node_ref);
            let search = &world.spatial().search;
            if distance_squared_to(&search.origin, &node.position) >= search.best_distance_squared {
                continue;
            }
            let (filter, argument) = (search.filter, search.filter_argument);
            if let Some(filter) = filter
                && !filter(world, node_ref, argument)
            {
                continue;
            }
            // The original computes the distance a second time, from the
            // search's origin as it is after the filter.
            let search = &mut world.spatial_mut().search;
            search.best_distance_squared = distance_squared_to(&search.origin, &node.position);
            search.best = Some(FoundProp::Node {
                cube,
                node: node_ref,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
    use crate::actors::framework::markers::Markers;
    use crate::actors::framework::world::Framework;
    use crate::world::spatial::{Cube, Spatial};
    use bt_core::collections::RunHandle;

    /// A world with the search's state, the props and a log of the filter's calls.
    struct Searching {
        spatial: Spatial<Searching>,
        framework: Framework,
        asked: Vec<(NodePropRef, i32)>,
        accept: bool,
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

    /// The filter of the tests: logs what it is asked and answers as the world says.
    fn log_and_answer(world: &mut Searching, node: NodePropRef, argument: i32) -> bool {
        world.asked.push((node, argument));
        world.accept
    }

    /// A world whose only cube (id 0) has the given props and nodes (their
    /// positions; a prop's flags are bit 0 marker, bit 1 model).
    fn world_with(props: &[(i16, i16, i16, u16)], nodes: &[(i16, i16, i16)]) -> Searching {
        let mut framework = Framework::default();
        framework.props.init();
        let mut markers = Markers::default();
        let mut cube = Cube::default();
        for &(x, y, z, flags) in props {
            let prop = framework.props.push_prop(&mut markers, &mut cube.props);
            framework.props.update_prop(prop, |p| {
                p.position = ShortVec3 { x, y, z };
                p.flags.0 = flags;
            });
        }
        for &(x, y, z) in nodes {
            let node = framework.props.push_node(&mut cube.nodes);
            framework
                .props
                .update_node(node, |n| n.position = ShortVec3 { x, y, z });
        }
        let mut spatial = Spatial::default();
        spatial.grid.cubes = Some(vec![cube]);
        Searching {
            spatial,
            framework,
            asked: Vec::new(),
            accept: true,
        }
    }

    fn begin(world: &mut Searching, origin: IntVec3, kind: SearchKind, radius: u32) {
        world.spatial.search.begin(&origin, kind, radius);
    }

    #[test]
    fn a_search_starts_with_the_squared_radius_and_nothing_found() {
        let mut search = NearestPropSearch::<()> {
            best: Some(FoundProp::Node {
                cube: CubeRef(1),
                node: NodePropRef(2),
            }),
            ..NearestPropSearch::default()
        };
        search.begin(&IntVec3::new(1, -2, 3), SearchKind(7), 46_340);
        assert_eq!(
            (search.origin, search.best_distance_squared, search.kind),
            (IntVec3::new(1, -2, 3), 2_147_395_600, SearchKind(7))
        );
        assert_eq!(search.found(), None);
        // The square wraps as an unsigned word and is then a signed one.
        search.begin(&IntVec3::default(), SearchKind::NODE, 46_341);
        assert_eq!(search.best_distance_squared, -2_147_479_015);
        search.begin(&IntVec3::default(), SearchKind::NODE, 65_536);
        assert_eq!(search.best_distance_squared, 0);
        search.begin(&IntVec3::default(), SearchKind::NODE, u32::MAX);
        assert_eq!(search.best_distance_squared, 1);
    }

    #[test]
    fn the_filter_is_stored_as_it_comes_and_clearing_it_keeps_the_argument() {
        let mut search = NearestPropSearch::<Searching>::default();
        search.set_filter(Some(log_and_answer), -5);
        assert!(search.filter.is_some());
        assert_eq!(search.filter_argument, -5);
        search.clear_filter();
        assert!(search.filter.is_none());
        assert_eq!(search.filter_argument, -5);
        search.set_filter(None, 9);
        assert_eq!((search.filter.is_none(), search.filter_argument), (true, 9));
    }

    #[test]
    fn a_cube_prop_is_taken_when_strictly_nearer_and_of_the_kind() {
        // Sprite at distance 4, model at 1, a marker's sprite at 0, a sprite at 4 again.
        let mut world = world_with(
            &[(2, 0, 0, 0), (1, 0, 0, 2), (0, 0, 0, 1), (0, 2, 0, 0)],
            &[],
        );
        begin(&mut world, IntVec3::default(), SearchKind::SPRITE, 10);
        consider_cube_for_search(&mut world, CubeRef(0));
        assert_eq!(
            world.spatial.search.found(),
            Some(FoundProp::Sprite {
                cube: CubeRef(0),
                prop: CubePropRef(1)
            })
        );
        assert_eq!(world.spatial.search.best_distance_squared, 4);
        begin(&mut world, IntVec3::default(), SearchKind::MODEL, 10);
        consider_cube_for_search(&mut world, CubeRef(0));
        assert_eq!(
            world.spatial.search.found(),
            Some(FoundProp::Model {
                cube: CubeRef(0),
                prop: CubePropRef(2)
            })
        );
        assert_eq!(world.spatial.search.best_distance_squared, 1);
        // Props at the best distance are not taken: radius 2 means 4.
        begin(&mut world, IntVec3::default(), SearchKind::SPRITE, 2);
        consider_cube_for_search(&mut world, CubeRef(0));
        assert_eq!(world.spatial.search.found(), None);
        begin(&mut world, IntVec3::default(), SearchKind::SPRITE, 3);
        consider_cube_for_search(&mut world, CubeRef(0));
        assert_eq!(world.spatial.search.best_distance_squared, 4);
        // Any other kind finds nothing.
        for kind in [SearchKind(0), SearchKind(4), SearchKind(-1)] {
            begin(&mut world, IntVec3::default(), kind, 100);
            consider_cube_for_search(&mut world, CubeRef(0));
            assert_eq!(world.spatial.search.found(), None);
        }
    }

    #[test]
    fn a_node_is_offered_to_the_filter_only_when_nearer() {
        let mut world = world_with(&[], &[(3, 0, 0), (1, 0, 0), (0, 4, 0), (0, 0, 1)]);
        world.spatial.search.set_filter(Some(log_and_answer), 77);
        begin(&mut world, IntVec3::default(), SearchKind::NODE, 3);
        // Distances 9 (not below 9), 1 (taken), 16 (not below 1), 1 (not below 1).
        consider_cube_for_search(&mut world, CubeRef(0));
        assert_eq!(world.asked, [(NodePropRef(2), 77)]);
        assert_eq!(
            world.spatial.search.found(),
            Some(FoundProp::Node {
                cube: CubeRef(0),
                node: NodePropRef(2)
            })
        );
        assert_eq!(world.spatial.search.best_distance_squared, 1);
    }

    #[test]
    fn a_refused_node_leaves_the_search_and_a_search_without_a_filter_takes_every_nearer_one() {
        let mut world = world_with(&[], &[(1, 0, 0), (2, 0, 0)]);
        world.accept = false;
        world.spatial.search.set_filter(Some(log_and_answer), 0);
        begin(&mut world, IntVec3::default(), SearchKind::NODE, 5);
        consider_cube_for_search(&mut world, CubeRef(0));
        assert_eq!(world.asked.len(), 2, "both are nearer than 25");
        assert_eq!(world.spatial.search.found(), None);
        assert_eq!(world.spatial.search.best_distance_squared, 25);
        world.spatial.search.clear_filter();
        begin(&mut world, IntVec3::new(2, 0, 0), SearchKind::NODE, 5);
        consider_cube_for_search(&mut world, CubeRef(0));
        assert_eq!(world.asked.len(), 2, "no call without a filter");
        assert_eq!(
            world.spatial.search.found(),
            Some(FoundProp::Node {
                cube: CubeRef(0),
                node: NodePropRef(2)
            })
        );
    }

    #[test]
    fn the_distance_wraps_in_32_bits() {
        // 30,000 units on each axis from the origin: 3 * 9e8 wraps.
        let mut world = world_with(&[(30_000, 30_000, 30_000, 0)], &[]);
        begin(&mut world, IntVec3::default(), SearchKind::SPRITE, 40_000);
        consider_cube_for_search(&mut world, CubeRef(0));
        assert_eq!(
            world.spatial.search.best_distance_squared,
            2_700_000_000u32 as i32
        );
        // The radius' square (1.6e9) is above the wrapped, negative sum.
        assert!(world.spatial.search.found().is_some());
    }

    #[test]
    #[should_panic(expected = "a node range with elements and no start")]
    fn a_node_range_with_elements_and_no_start_is_refused() {
        let mut world = world_with(&[], &[]);
        world.spatial.grid.cubes.as_mut().unwrap()[0].nodes = RunHandle { start: 0, count: 2 };
        begin(&mut world, IntVec3::default(), SearchKind::NODE, 5);
        consider_cube_for_search(&mut world, CubeRef(0));
    }

    #[test]
    #[should_panic(expected = "a prop range with elements and no start")]
    fn a_range_with_elements_and_no_start_is_refused() {
        let mut world = world_with(&[], &[]);
        world.spatial.grid.cubes.as_mut().unwrap()[0].props = RunHandle { start: 0, count: 2 };
        begin(&mut world, IntVec3::default(), SearchKind::SPRITE, 5);
        consider_cube_for_search(&mut world, CubeRef(0));
    }
}
