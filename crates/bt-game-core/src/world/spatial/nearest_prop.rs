//! The nearest-prop search: look for the closest cube prop or node prop to a
//! point, with an optional filter of the game (`D_80132EA0`, `core2/1EC4CC0.c`).
//!
//! Skeleton of wave 4b's step K0-D: the records `g1/spatial_grid.md` T6 to T9,
//! which [`Spatial::search`](super::Spatial::search) holds. The functions (F34
//! to F38) are ported by the rest of that plan.

use crate::actors::framework::props::{CubePropRef, NodePropRef};
use crate::world::spatial::CubeRef;
use bt_core::math::vec3::IntVec3;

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
