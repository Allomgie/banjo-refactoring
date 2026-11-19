//! The two prop arrays (`D_80132DB0`, `D_80132DB4`): wave 4a, group 2
//! (`props.md` T30). **Step K0-D declares [`CubeProps`]**; `init`, `free`,
//! the typed readers and writers, the range iterators and the pushes are the
//! unit's.

use super::tables::PropTables;
use bt_core::collections::{RunHandle, RunPool};

/// The size of a node prop in the original's arrays.
pub const NODE_PROP_SIZE: i32 = 0x14;

/// The size of a cube prop in the original's arrays.
pub const CUBE_PROP_SIZE: i32 = 0xC;

/// The room both pools start with; they grow ([`RunPool`]).
pub const PROP_POOL_INITIAL: i32 = 10;

/// The range of a cube's props in one of the two arrays (T7; the cube
/// holds it, `world::spatial`'s `node_range` and `prop_range`).
pub type PropRange = RunHandle;

/// The two prop arrays and the tables of the prop overlays: a field of
/// `Framework` (`props`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CubeProps {
    /// The array of node props (`D_80132DB0`); `None` before the set-up and
    /// after the tear-down (the original's NULL pointer).
    pub nodes: Option<RunPool>,
    /// The array of cube props (`D_80132DB4`); `None` as `nodes`.
    pub props: Option<RunPool>,
    /// The overlays' tables (ROM content).
    pub tables: PropTables,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arrays_start_absent() {
        let props = CubeProps::default();
        assert!(props.nodes.is_none() && props.props.is_none());
        assert_eq!(
            (NODE_PROP_SIZE, CUBE_PROP_SIZE, PROP_POOL_INITIAL),
            (0x14, 0xC, 10)
        );
    }
}
